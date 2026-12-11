//! File list for any torrent, including ones no longer held in the torrent session.
use std::path::PathBuf;

use crate::{
    dialogs::{self, Outcome},
    model::{Item, Status},
    winui::{self, ButtonKind, LIGHT_BG, r},
};

type FileRow = (usize, tdm_torrent::FileEntry, bool, u64);

/// What Torrent → Files... changed, applied once a change: the files chosen (files, all of
/// them, bytes), and the files' priorities (#2738; `TorrentSpec::priorities`).
#[derive(Debug, Default, PartialEq)]
pub struct FilesChange {
    pub chosen: Option<(Vec<usize>, bool, u64)>,
    pub priorities: Option<Vec<u8>>,
}

pub struct TorrentFiles {
    pub id: u64,
    rows: Vec<FileRow>,
    base: PathBuf,
    complete: bool,
    pending: Option<FilesChange>,
    /// The files' priorities as saved (`TorrentSpec::priorities`), for the tree when it is made.
    levels: Vec<u8>,
    /// The torrent's name, and how many files and bytes it holds (the window's first line).
    heading: String,
    /// The files as a folder tree with search (filetreeview.rs), made once they are drawn.
    view: Option<crate::filetreeview::FileTreeView>,
}

impl TorrentFiles {
    pub fn new(item: &Item, host: &crate::torrents::Host) -> Option<Self> {
        let spec = item.torrent.as_ref()?;
        // As last read: the window's thread never waits on librqbit (#693).
        let session = host.get().and_then(|t| {
            let (files, chosen, _) = t.seen_files(&spec.hash)?;
            let file_done = t
                .seen(&spec.hash)
                .map(|stats| stats.file_done)
                .unwrap_or_default();
            Some((files, chosen, file_done))
        });
        let (files, chosen, known_done) = if let Some((files, chosen, file_done)) = session {
            (files, chosen, Some(file_done))
        } else {
            let bytes = std::fs::read(crate::torrents::torrent_file(&spec.hash)?).ok()?;
            // Out of the session, what its pieces say: a file ticked later is made at its full
            // length at once, so its length on disk says nothing of what came.
            let map = crate::torrents::state_dir()
                .map(|d| tdm_torrent::piece_map_file(&d.join("session"), &spec.hash));
            (
                tdm_torrent::files_from_bytes(&bytes).ok()?,
                spec.files.clone(),
                map_done(&bytes, map.as_deref()),
            )
        };
        // `folder` already holds a torrent of several files' own folder (Meta::folder_in).
        let root = spec.folder.clone();
        let complete = item.status == Status::Complete;
        let rows: Vec<_> = files
            .into_iter()
            .enumerate()
            .filter(|(_, f)| !f.padding)
            .map(|(i, f)| {
                let chosen = chosen.as_ref().is_none_or(|v| v.contains(&i));
                // A finished torrent has its ticked files whole (#2800: not the unticked ones).
                let done = if complete && chosen {
                    f.size
                } else if let Some(file_done) = &known_done {
                    file_done.get(i).copied().unwrap_or(0).min(f.size)
                } else {
                    // No piece map: the session never checked it, or it left the session
                    // finished (librqbit removes its map with it), when its files were whole.
                    std::fs::metadata(root.join(&f.path))
                        .map(|m| m.len().min(f.size))
                        .unwrap_or(0)
                };
                (i, f, chosen, done)
            })
            .collect();
        let total: u64 = rows
            .iter()
            .map(|r: &(usize, tdm_torrent::FileEntry, bool, u64)| r.1.size)
            .sum();
        let heading = format!(
            "{}  ({}, {})",
            item.file_name,
            crate::i18n::tn(rows.len() as u64, "{n} file", "{n} files"),
            crate::model::size(total)
        );
        Some(Self {
            id: item.id,
            heading,
            rows,
            base: root,
            complete,
            pending: None,
            levels: spec.priorities.clone(),
            view: None,
        })
    }

    pub fn take_selection(&mut self) -> Option<FilesChange> {
        self.pending.take()
    }

    pub fn show(&mut self, ctx: &egui::Context) -> Outcome<Option<FilesChange>> {
        let mut changed = None;
        let outcome = dialogs::window(
            ctx,
            &format!("torrent-files-{}", self.id),
            // i18n: title of the separate window listing a torrent's files
            "Torrent files",
            [
                548.0,
                430.0 + crate::app::phone::phone_buttons_extra(ctx, 2),
            ],
            false,
            LIGHT_BG(),
            |ui, o| {
                let p = ui.painter().clone();
                let (head_rect, head_cut) = winui::text_fit(
                    &p,
                    o.x + 18.0,
                    o.y + 24.0,
                    &self.heading,
                    winui::TEXT(),
                    o.x + 528.0,
                );
                winui::copyable(
                    ui,
                    head_rect,
                    "torrent-files-heading",
                    &self.heading,
                    head_cut,
                );
                // The files as a tree (filetreeview.rs): the search over it, the tree with each
                // file's progress, Select all / none (or these, while searching).
                let id = self.id;
                let view = self.view.get_or_insert_with(|| {
                    let mut view = crate::filetreeview::FileTreeView::new(
                        build_tree(&self.rows, &self.levels),
                        format!("torrent-files-{id}"),
                    );
                    view.tree.open_to(2);
                    view.priorities = true;
                    view
                });
                view.double_click_opens = self.complete;
                view.search(ui, o, 18.0, 40.0, 510.0, self.rows.len() > 1);
                let rows = &self.rows;
                let cell = |i: usize, on: bool| file_state(rows, i, on);
                let done = crate::filetreeview::Column {
                    // i18n: column title in a torrent's files: how much of each file is downloaded
                    title: crate::i18n::t("Done"),
                    width: 80.0,
                    cell: &cell,
                };
                let list = r(o, 18.0, 67.0, 510.0, 293.0);
                let body = crate::filetreeview::FileTreeView::frame(ui, list, Some(&done), true);
                let opened = view.list(ui, body, Some(&done));
                let end = view.buttons(ui, o, 18.0, 368.0, true);
                // What an action had to keep (one file stays chosen).
                if let Some(note) = view.tree.note() {
                    let (rect, cut) = winui::text_fit(
                        &p,
                        o.x + end + 12.0,
                        o.y + 382.0,
                        note,
                        winui::MUTED(),
                        o.x + 528.0,
                    );
                    if cut {
                        winui::full_on_hover(ui, rect, "torrent-files-note", note);
                    }
                }
                if let Some(i) = opened
                    && let Ok(k) = rows.binary_search_by_key(&i, |r| r.0)
                {
                    dialogs::open_file(&self.base.join(&rows[k].1.path));
                }
                changed = update_from_tree(&mut view.tree, &mut self.rows);
                // A phone: big buttons across the page (drawn to fit, as the table is).
                let (open_r, folder_r, close_r) = if crate::app::phone::active(ui.ctx()) {
                    let (b, _) = crate::app::phone::button_rects(o, 407.0, 548.0, 3, false);
                    (b[0], b[1], b[2])
                } else {
                    let (open_at, folder_at, close_at) = (18.0, 380.0, 458.0);
                    (
                        r(o, open_at, 407.0, 75.0, 22.0),
                        r(o, folder_at, 407.0, 75.0, 22.0),
                        r(o, close_at, 407.0, 72.0, 22.0),
                    )
                };
                let open = winui::button(
                    ui,
                    open_r,
                    "Open",
                    // Nothing says which of several files: those open by a double click.
                    if self.complete && self.rows.len() == 1 {
                        ButtonKind::Normal
                    } else {
                        ButtonKind::Disabled
                    },
                    false,
                    None,
                )
                .clicked();
                if open
                    && self.complete
                    && self.rows.len() == 1
                    && let Some((_, f, _, _)) = self.rows.first()
                {
                    dialogs::open_file(&self.base.join(&f.path));
                }
                if winui::button(
                    ui,
                    folder_r,
                    // i18n: button that opens the torrent's containing folder in the file manager
                    "Open folder",
                    ButtonKind::Normal,
                    false,
                    None,
                )
                .clicked()
                {
                    dialogs::show_in_folder(&self.base);
                }
                let close = winui::button(
                    ui,
                    close_r,
                    // i18n: button that closes the torrent file list window
                    "Close",
                    ButtonKind::Normal,
                    false,
                    None,
                )
                .clicked();
                if winui::escape_pressed(ui) || close {
                    Outcome::Closed
                } else {
                    Outcome::Open
                }
            },
        );
        match outcome {
            Outcome::Open => {
                self.pending = changed;
                Outcome::Open
            }
            Outcome::Closed => Outcome::Closed,
            Outcome::Done(()) => Outcome::Done(None),
        }
    }
}

/// The tree of `rows` (padding files are left out when the rows are read), each chosen file
/// with its priority level from `levels`; one file always stays chosen.
fn build_tree(rows: &[FileRow], levels: &[u8]) -> crate::filetree::FileTree {
    crate::filetree::FileTree::new(
        rows.iter().map(|(i, f, on, _)| crate::filetree::Entry {
            index: *i,
            path: f.path.to_string_lossy().into_owned(),
            size: f.size,
            chosen: *on,
            level: levels.get(*i).copied().unwrap_or(0),
            padding: f.padding,
        }),
        true,
    )
}

/// How far a file is (its Done column on the desktop), or Skipped.
fn file_state(rows: &[FileRow], index: usize, on: bool) -> String {
    let Ok(k) = rows.binary_search_by_key(&index, |r| r.0) else {
        return String::new();
    };
    let (_, f, _, done) = &rows[k];
    if !on {
        // i18n: status of a torrent file the user chose not to download
        crate::i18n::t("Skipped").to_owned()
    } else {
        crate::i18n::percent(
            if f.size == 0 {
                1.0
            } else {
                *done as f64 / f.size as f64
            },
            1,
        )
    }
}

/// What the tree's last action changed, as the one update it sends: what is chosen (files,
/// all of them, bytes), with `rows` following it, and the priorities; None when nothing
/// changed.
fn update_from_tree(
    tree: &mut crate::filetree::FileTree,
    rows: &mut [FileRow],
) -> Option<FilesChange> {
    let chosen = tree.take_changed().then(|| {
        for row in rows.iter_mut() {
            row.2 = tree.is_chosen(row.0);
        }
        let files = tree.chosen_files();
        let all = files.len() == rows.len();
        let size = tree.chosen().1;
        (files, all, size)
    });
    let priorities = tree.take_priorities_changed().then(|| tree.priorities());
    (chosen.is_some() || priorities.is_some()).then_some(FilesChange { chosen, priorities })
}

/// What each file has, from the torrent's saved piece map at `map` (`tdm_torrent::piece_map_file`):
/// None without a map, or with one that isn't this torrent's.
fn map_done(torrent: &[u8], map: Option<&std::path::Path>) -> Option<Vec<u64>> {
    tdm_torrent::file_done_from_map(torrent, &std::fs::read(map?).ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A .torrent of `files` (name, length) in pieces of `piece` bytes, bencoded by hand.
    fn torrent_of(files: &[(&str, u64)], piece: u64) -> Vec<u8> {
        let total: u64 = files.iter().map(|f| f.1).sum();
        let mut list = Vec::new();
        for (name, len) in files {
            list.extend(format!("d6:lengthi{len}e4:pathl{}:{name}ee", name.len()).bytes());
        }
        let mut out = b"d4:infod5:filesl".to_vec();
        out.extend(list);
        out.extend(format!("e4:name3:set12:piece lengthi{piece}e6:pieces").bytes());
        let hashes = total.div_ceil(piece) * 20;
        out.extend(format!("{hashes}:").bytes());
        out.extend(std::iter::repeat_n(0u8, hashes as usize));
        out.extend(b"ee");
        out
    }

    /// #1624: a file ticked later is made at its full length at once; out of the session, its
    /// pieces say what came, not its length.
    #[test]
    fn a_torrent_file_made_at_full_length_shows_only_its_pieces() {
        let piece = 16 * 1024;
        let torrent = torrent_of(&[("a.bin", 64 * 1024), ("b.bin", 1024 * 1024)], piece);
        let tmp = tempfile::tempdir().unwrap();
        // The sparse b.bin at its full length, as the engine makes it.
        let b = std::fs::File::create(tmp.path().join("b.bin")).unwrap();
        b.set_len(1024 * 1024).unwrap();
        assert_eq!(
            std::fs::metadata(tmp.path().join("b.bin")).unwrap().len(),
            1024 * 1024
        );
        // 68 pieces: a's four (0-3) and one of b's (34).
        let mut bits = vec![0u8; 9];
        bits[0] = 0xf0;
        bits[4] = 0x20;
        let map = tmp.path().join("hash.bitv");
        std::fs::write(&map, &bits).unwrap();
        assert_eq!(map_done(&torrent, Some(&map)), Some(vec![64 * 1024, piece]));
    }

    /// No map (or one not of this torrent): nothing from it; the window falls back to what is on
    /// the disk.
    #[test]
    fn a_torrent_without_its_piece_map_says_nothing() {
        let torrent = torrent_of(&[("a.bin", 64 * 1024)], 16 * 1024);
        let tmp = tempfile::tempdir().unwrap();
        let map = tmp.path().join("hash.bitv");
        assert_eq!(map_done(&torrent, Some(&map)), None);
        assert_eq!(map_done(&torrent, None), None);
        std::fs::write(&map, []).unwrap();
        assert_eq!(map_done(&torrent, Some(&map)), None);
    }
}
