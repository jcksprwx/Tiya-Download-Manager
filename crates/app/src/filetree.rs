//! A torrent's files as a folder tree (#2601): on a phone, the add sheet's file choice
//! (torrentphone.rs) and the Torrent files page (torrentfiles.rs) both draw this one list; on
//! the desktop, Add torrent and Torrent → Files... draw the same model (filetreeview.rs).
//!
//! - [`FileTree`], the model (no egui): the torrent's paths as folders and files, each node
//!   with its files and bytes and how many of them are chosen, kept up to date as they change
//!   (a folder of 2,000 files taken or left updates that folder and the folders above it, never
//!   the whole torrent); a folder is all, some or none chosen ([`Tri`]). The open tree is
//!   flattened into the rows shown, kept until a folder opens or closes or the filter changes.
//!   A search (text, patterns such as `*.srt`, a `/regex/`: filematch.rs, compiled once per
//!   change) and a kind of file (audio, video, pictures, archives, other) filter it: the files
//!   it shows stay in their folders, which open, and each folder counts, ticks and sizes only
//!   what it shows; "Select these" and "Leave these out" act on what the filter shows. With
//!   the filter gone, the folders are open or closed as they were. Padding files are left out.
//! - [`list`], the page's part: the search box, the kind chips, Select all / Select none /
//!   Invert, then the rows; only the rows on screen are laid out and drawn, so 10,000 files
//!   scroll as 10 do. A folder's check takes or leaves it whole (while filtering, what it shows), a tap on the
//!   row opens it.
//! - [`bar`], the page's footer: "312 files · 4.2 GB of 38 GB chosen".
//!
//! Where the torrent needs one file at least (one already added: Torrent files), an action
//! that would leave none keeps the first file it would have left out and says which.
//!
//! Each chosen file has a priority (#2738): Normal, High or Maximum; Skip is a file left out,
//! the same as its check off, and a file chosen again is Normal. A folder's is its files' when
//! they all have the same one (while filtering, the files it shows), else it is mixed; setting
//! a folder's sets every file in it ([`FileTree::set_priority`]).

use std::collections::HashMap;


pub use tdm_torrent::FilePriority;

/// What a file holds, by its extension, for the quick filters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Audio,
    Video,
    Pictures,
    Archives,
    Other,
}

impl Kind {
    pub const ALL: [Kind; 5] = [
        Kind::Audio,
        Kind::Video,
        Kind::Pictures,
        Kind::Archives,
        Kind::Other,
    ];

    /// The kind of `name`, from the types the file icons sort (fileicons.rs): disc images go
    /// with archives, as the Compressed category has them.
    pub fn of(name: &str) -> Kind {
        match crate::fileicons::kind_name(name) {
            "audio-x-generic" => Kind::Audio,
            "video-x-generic" => Kind::Video,
            "image-x-generic" => Kind::Pictures,
            "package-x-generic" | "media-optical" => Kind::Archives,
            _ => Kind::Other,
        }
    }

    fn label(self) -> &'static str {
        match self {
            // i18n: the phone's torrent files: a filter chip that shows only sound files (songs)
            Kind::Audio => crate::i18n::t("Audio"),
            // i18n: the phone's torrent files: a filter chip that shows only video files
            Kind::Video => crate::i18n::t("Video"),
            // i18n: the phone's torrent files: a filter chip that shows only picture files (photos, covers)
            Kind::Pictures => crate::i18n::t("Pictures"),
            // i18n: the phone's torrent files: a filter chip that shows only archives (zip, rar, disc images)
            Kind::Archives => crate::i18n::t("Archives"),
            // i18n: the phone's torrent files: a filter chip that shows the files of no other kind
            Kind::Other => crate::i18n::t("Other"),
        }
    }
}

/// How much of a folder is chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tri {
    None,
    Some,
    All,
}

/// One of the torrent's files, as the tree is built from it.
pub struct Entry {
    /// Its index in the torrent.
    pub index: usize,
    /// Its path inside the torrent, folders parted by `/` (or `\`).
    pub path: String,
    pub size: u64,
    pub chosen: bool,
    /// Its priority level when chosen ([`FilePriority::level`]: 0 Normal, 1 High, 2 Maximum).
    pub level: u8,
    /// A padding file (BEP 47): never shown.
    pub padding: bool,
}

/// The files a filter shows under a node, and how many of them are chosen.
#[derive(Clone, Copy, Default)]
struct Shown {
    files: u32,
    bytes: u64,
    on_files: u32,
    on_bytes: u64,
    high: u32,
    max: u32,
}

/// No parent: a node at the top.
const TOP: u32 = u32::MAX;

struct Node {
    name: String,
    /// A file's path in the torrent, `/` between its parts, for the search (empty: a folder).
    path: String,
    depth: u16,
    parent: u32,
    /// The end of its subtree in [`FileTree::nodes`]: its descendants are `id + 1..end`.
    end: u32,
    /// The file's index in the torrent; None for a folder.
    file: Option<usize>,
    kind: Kind,
    /// Its files and their bytes (a file: 1 and its size), and how many of them are chosen.
    files: u32,
    bytes: u64,
    on_files: u32,
    on_bytes: u64,
    /// How many of its chosen files are High, and how many Maximum (a file: 0 or 1; the rest
    /// of its chosen files are Normal). A file left out has neither.
    high: u32,
    max: u32,
    /// How many of its files the excluded file names leave out (a file: 0 or 1), chosen or not.
    excluded: u32,
    open: bool,
}

/// The torrent's files as folders, what is chosen, the filter and the rows shown.
pub struct FileTree {
    /// Depth first: a folder, then what is in it (folders first, then files, by name).
    nodes: Vec<Node>,
    /// Where each torrent file index is in `nodes`.
    by_file: HashMap<usize, u32>,
    /// One file stays chosen (a torrent already added).
    keep_one: bool,
    /// The search box's text, and the search and kind the filter was worked out for, the
    /// search compiled (filematch.rs).
    pub query: String,
    applied: String,
    matcher: crate::filematch::Matcher,
    kind: Option<Kind>,
    /// While filtering: the matching files under each node, their bytes and how many of them
    /// are chosen (no files: not shown). Empty: not filtering.
    shown: Vec<Shown>,
    /// While filtering: which folders are open (all, at first).
    filter_open: Vec<bool>,
    rows: Vec<u32>,
    rows_stale: bool,
    changed: bool,
    /// The files' priorities changed since [`FileTree::take_priorities_changed`].
    priorities_changed: bool,
    note: Option<String>,
    /// The kinds of file the torrent has.
    kinds: Vec<Kind>,
    /// On a phone: the node whose priority sheet is open ([`list`]).
    sheet: Option<u32>,
    /// How often the rows were flattened, and how many were drawn last frame (tests).
    pub(crate) flattened: u64,
    pub(crate) drawn: usize,
}

/// A path's parts: parted by `/` or `\`, empty parts and `.` dropped.
fn parts(path: &str) -> Vec<&str> {
    path.split(['/', '\\'])
        .filter(|p| !p.is_empty() && *p != ".")
        .collect()
}

/// Names in the order people count: "Track 2" before "Track 10", case aside.
fn natural(a: &str, b: &str) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    let (mut x, mut y) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (x.peek().copied(), y.peek().copied()) {
            (None, None) => return a.cmp(b),
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(c), Some(d)) if c.is_ascii_digit() && d.is_ascii_digit() => {
                let take = |it: &mut std::iter::Peekable<std::str::Chars>| {
                    let mut s = String::new();
                    while let Some(c) = it.peek().copied().filter(char::is_ascii_digit) {
                        s.push(c);
                        it.next();
                    }
                    s
                };
                let (m, n) = (take(&mut x), take(&mut y));
                let (mt, nt) = (m.trim_start_matches('0'), n.trim_start_matches('0'));
                let o = mt.len().cmp(&nt.len()).then_with(|| mt.cmp(nt));
                if o != Ordering::Equal {
                    return o;
                }
            }
            (Some(c), Some(d)) => {
                let o = c.to_lowercase().cmp(d.to_lowercase());
                if o != Ordering::Equal {
                    return o;
                }
                x.next();
                y.next();
            }
        }
    }
}

impl FileTree {
    /// The tree of `files` (padding files left out). `keep_one`: one file always stays chosen.
    /// Folders start closed, but for a torrent whose files are all in one folder: that one is
    /// open.
    pub fn new(files: impl IntoIterator<Item = Entry>, keep_one: bool) -> Self {
        // A trie first, then laid out depth first.
        struct T {
            name: String,
            file: Option<(usize, u64, bool, u8)>,
            path: String,
            kids: Vec<usize>,
            dirs: HashMap<String, usize>,
        }
        let mut trie = vec![T {
            name: String::new(),
            file: None,
            path: String::new(),
            kids: Vec::new(),
            dirs: HashMap::new(),
        }];
        for e in files.into_iter().filter(|e| !e.padding) {
            let ps = parts(&e.path);
            let (dirs, name) = match ps.split_last() {
                Some((name, dirs)) => (dirs.to_vec(), (*name).to_owned()),
                None => (Vec::new(), e.path.clone()),
            };
            let mut at = 0;
            for d in dirs {
                at = match trie[at].dirs.get(d) {
                    Some(&c) => c,
                    None => {
                        trie.push(T {
                            name: d.to_owned(),
                            file: None,
                            path: String::new(),
                            kids: Vec::new(),
                            dirs: HashMap::new(),
                        });
                        let c = trie.len() - 1;
                        trie[at].kids.push(c);
                        trie[at].dirs.insert(d.to_owned(), c);
                        c
                    }
                };
            }
            let path = if ps.is_empty() {
                name.clone()
            } else {
                ps.join("/")
            };
            trie.push(T {
                name,
                file: Some((e.index, e.size, e.chosen, e.level)),
                path,
                kids: Vec::new(),
                dirs: HashMap::new(),
            });
            let c = trie.len() - 1;
            trie[at].kids.push(c);
        }
        // Folders first, then files, each in counting order.
        for n in 0..trie.len() {
            let mut kids = std::mem::take(&mut trie[n].kids);
            kids.sort_by(|a, b| {
                let (x, y) = (&trie[*a], &trie[*b]);
                x.file
                    .is_some()
                    .cmp(&y.file.is_some())
                    .then_with(|| natural(&x.name, &y.name))
                    .then_with(|| x.file.map(|f| f.0).cmp(&y.file.map(|f| f.0)))
            });
            trie[n].kids = kids;
        }
        let mut nodes: Vec<Node> = Vec::with_capacity(trie.len());
        // (trie node, parent in `nodes`, depth), depth first.
        let mut stack: Vec<(usize, u32, u16)> =
            trie[0].kids.iter().rev().map(|&k| (k, TOP, 0)).collect();
        while let Some((t, parent, depth)) = stack.pop() {
            let id = nodes.len() as u32;
            let n = &trie[t];
            let (file, files, bytes, on, level) = match n.file {
                Some((i, size, on, level)) => (Some(i), 1, size, on, level),
                None => (None, 0, 0, false, 0),
            };
            nodes.push(Node {
                path: n.path.clone(),
                kind: if file.is_some() {
                    Kind::of(&n.name)
                } else {
                    Kind::Other
                },
                name: n.name.clone(),
                depth,
                parent,
                end: id + 1,
                file,
                files,
                bytes,
                on_files: if on { 1 } else { 0 },
                on_bytes: if on { bytes } else { 0 },
                high: u32::from(on && level == FilePriority::High.level()),
                max: u32::from(on && level >= FilePriority::Maximum.level()),
                excluded: 0,
                open: false,
            });
            stack.extend(n.kids.iter().rev().map(|&k| (k, id, depth + 1)));
        }
        // Subtrees' ends and totals, from the leaves up (a parent comes before its children).
        for m in (0..nodes.len()).rev() {
            let p = nodes[m].parent;
            if p != TOP {
                let (end, files, bytes, on_files, on_bytes, high, max) = {
                    let n = &nodes[m];
                    (
                        n.end, n.files, n.bytes, n.on_files, n.on_bytes, n.high, n.max,
                    )
                };
                let pn = &mut nodes[p as usize];
                pn.end = pn.end.max(end);
                pn.files += files;
                pn.bytes += bytes;
                pn.on_files += on_files;
                pn.on_bytes += on_bytes;
                pn.high += high;
                pn.max += max;
            }
        }
        let tops: Vec<u32> = top_level(&nodes).collect();
        if let [only] = tops[..]
            && nodes[only as usize].file.is_none()
        {
            nodes[only as usize].open = true;
        }
        let by_file = nodes
            .iter()
            .enumerate()
            .filter_map(|(m, n)| n.file.map(|f| (f, m as u32)))
            .collect();
        let kinds = Kind::ALL
            .into_iter()
            .filter(|k| nodes.iter().any(|n| n.file.is_some() && n.kind == *k))
            .collect();
        let mut tree = FileTree {
            nodes,
            by_file,
            keep_one,
            query: String::new(),
            applied: String::new(),
            matcher: Default::default(),
            kind: None,
            shown: Vec::new(),
            filter_open: Vec::new(),
            rows: Vec::new(),
            rows_stale: true,
            changed: false,
            priorities_changed: false,
            note: None,
            kinds,
            sheet: None,
            flattened: 0,
            drawn: 0,
        };
        // Off-screen test copies (screenshots, nothing typed): a search typed in already.
        if crate::offscreen()
            && let Ok(q) = std::env::var("MDM_TEST_FILE_SEARCH")
        {
            tree.query = q;
            tree.apply_query();
        }
        tree
    }

    fn tops(&self) -> impl Iterator<Item = u32> + '_ {
        top_level(&self.nodes)
    }

    /// Files and bytes in the torrent, and how many of them are chosen.
    pub fn total(&self) -> (u64, u64) {
        self.tops().fold((0, 0), |(f, b), t| {
            let n = &self.nodes[t as usize];
            (f + u64::from(n.files), b + n.bytes)
        })
    }

    pub fn chosen(&self) -> (u64, u64) {
        self.tops().fold((0, 0), |(f, b), t| {
            let n = &self.nodes[t as usize];
            (f + u64::from(n.on_files), b + n.on_bytes)
        })
    }

    /// Whether the torrent's file `index` is chosen.
    pub fn is_chosen(&self, index: usize) -> bool {
        self.by_file
            .get(&index)
            .is_some_and(|&m| self.nodes[m as usize].on_files > 0)
    }

    /// The chosen files' indexes in the torrent, in order.
    pub fn chosen_files(&self) -> Vec<usize> {
        let mut v: Vec<usize> = self
            .nodes
            .iter()
            .filter(|n| n.on_files > 0)
            .filter_map(|n| n.file)
            .collect();
        v.sort_unstable();
        v
    }

    /// How much of node `m` is chosen.
    /// While filtering, of the files it shows.
    pub fn tri(&self, m: u32) -> Tri {
        let (files, _, on, _) = self.counts(m);
        match on {
            0 => Tri::None,
            k if k == files => Tri::All,
            _ => Tri::Some,
        }
    }

    /// Node `m`'s files, their bytes, and how many of them (and their bytes) are chosen; while
    /// filtering, of the files it shows.
    pub fn counts(&self, m: u32) -> (u32, u64, u32, u64) {
        if let Some(s) = self.shown.get(m as usize) {
            return (s.files, s.bytes, s.on_files, s.on_bytes);
        }
        let n = &self.nodes[m as usize];
        (n.files, n.bytes, n.on_files, n.on_bytes)
    }

    /// Node `m`'s name.
    pub fn name(&self, m: u32) -> &str {
        &self.nodes[m as usize].name
    }

    /// How deep node `m` is (0: at the top).
    pub fn depth(&self, m: u32) -> u16 {
        self.nodes[m as usize].depth
    }

    /// Node `m`'s file index in the torrent; None for a folder.
    pub fn file(&self, m: u32) -> Option<usize> {
        self.nodes[m as usize].file
    }

    /// Opens every folder less than `depth` deep, closes the others (as the tree starts).
    pub fn open_to(&mut self, depth: u16) {
        for n in &mut self.nodes {
            n.open = n.file.is_none() && n.depth < depth;
        }
        self.rows_stale = true;
    }

    /// Whether what is chosen changed since the last call: the caller applies it once, however
    /// many files one action changed.
    pub fn take_changed(&mut self) -> bool {
        std::mem::take(&mut self.changed)
    }

    /// Whether the files' priorities changed since the last call ([`FileTree::priorities`]).
    pub fn take_priorities_changed(&mut self) -> bool {
        std::mem::take(&mut self.priorities_changed)
    }

    /// Node `m`'s priority: a file's, or a folder's when all its files (while filtering, those
    /// it shows) have the same one; None when they differ (mixed).
    pub fn priority(&self, m: u32) -> Option<FilePriority> {
        let (files, _, on, _) = self.counts(m);
        let (high, max) = match self.shown.get(m as usize) {
            Some(s) => (s.high, s.max),
            None => {
                let n = &self.nodes[m as usize];
                (n.high, n.max)
            }
        };
        let normal = on - high - max;
        match (on, normal, high, max) {
            (0, ..) => Some(FilePriority::Skip),
            _ if on < files => None,
            (_, _, 0, 0) => Some(FilePriority::Normal),
            (_, 0, _, 0) => Some(FilePriority::High),
            (_, 0, 0, _) => Some(FilePriority::Maximum),
            _ => None,
        }
    }

    /// The excluded file names (#2738) leave out these files, by their index in the torrent:
    /// while they are unticked, their rows say Excluded ([`Self::left_out_by_name`]).
    pub fn mark_excluded(&mut self, files: impl IntoIterator<Item = usize>) {
        for n in &mut self.nodes {
            n.excluded = 0;
        }
        for f in files {
            if let Some(&m) = self.by_file.get(&f) {
                self.nodes[m as usize].excluded = 1;
            }
        }
        for m in (0..self.nodes.len()).rev() {
            let (p, k) = (self.nodes[m].parent, self.nodes[m].excluded);
            if p != TOP {
                self.nodes[p as usize].excluded += k;
            }
        }
    }

    /// Whether node `m` is left out by its name: a file the excluded names leave out that isn't
    /// ticked, or a folder with only such files in it.
    pub fn left_out_by_name(&self, m: u32) -> bool {
        let n = &self.nodes[m as usize];
        n.files > 0 && n.excluded == n.files && n.on_files == 0
    }

    /// Node `m`'s priority as its row says it: Excluded for one left out by its name.
    pub fn priority_text(&self, m: u32) -> &'static str {
        if self.left_out_by_name(m) {
            excluded_label()
        } else {
            priority_label(self.priority(m))
        }
    }

    /// The priority the picked rows `nodes` share (a folder counting as its files), None when
    /// they differ: what a menu over them marks.
    pub fn priority_of(&self, nodes: &[u32]) -> Option<FilePriority> {
        let mut all = nodes.iter().map(|&m| self.priority(m));
        let first = all.next()??;
        all.all(|p| p == Some(first)).then_some(first)
    }

    /// Gives the picked rows `nodes` priority `p`: a file, or every file in a folder (while
    /// filtering, every file it shows). Skip leaves them out (as their checks would; where one
    /// file must stay, the first of them stays and the note says so); any other chooses them.
    pub fn set_priority(&mut self, nodes: &[u32], p: FilePriority) {
        let files = self.picked_files(nodes);
        let on = p != FilePriority::Skip;
        let keep = (!on)
            .then(|| self.first_on(files.iter().copied()))
            .flatten();
        let (high, max) = (
            u32::from(p == FilePriority::High),
            u32::from(p == FilePriority::Maximum),
        );
        let mut changed = false;
        for m in files {
            let n = &mut self.nodes[m as usize];
            if (n.on_files > 0) != on {
                (n.on_files, n.on_bytes) = if on { (1, n.bytes) } else { (0, 0) };
                changed = true;
            }
            let want = if on { (high, max) } else { (0, 0) };
            if (n.high, n.max) != want {
                (n.high, n.max) = want;
                self.priorities_changed = true;
            }
        }
        self.recount();
        self.after(changed, keep);
    }

    /// The files of the picked rows `nodes`: a file, or every file in a folder (while
    /// filtering, every file it shows); each once, in the tree's order.
    fn picked_files(&self, nodes: &[u32]) -> Vec<u32> {
        let filtering = self.filtering();
        let mut files: Vec<u32> = Vec::new();
        for &m in nodes {
            let n = &self.nodes[m as usize];
            if n.file.is_some() {
                files.push(m);
            } else {
                files.extend((m + 1..n.end).filter(|&x| {
                    self.nodes[x as usize].file.is_some()
                        && (!filtering || self.shown[x as usize].files > 0)
                }));
            }
        }
        files.sort_unstable();
        files.dedup();
        files
    }

    /// Space on several picked rows: all of them chosen, unless they all are, then none (where
    /// one file must stay, the first stays). The files chosen already keep their priorities.
    pub fn toggle_picked(&mut self, nodes: &[u32]) {
        let on = nodes.iter().any(|&m| self.tri(m) != Tri::All);
        let files = self.picked_files(nodes);
        let keep = (!on)
            .then(|| self.first_on(files.iter().copied()))
            .flatten();
        let mut changed = false;
        for m in files {
            let n = &mut self.nodes[m as usize];
            if (n.on_files > 0) != on {
                (n.on_files, n.on_bytes) = if on { (1, n.bytes) } else { (0, 0) };
                changed = true;
            }
        }
        self.recount();
        self.after(changed, keep);
    }

    /// Each file's priority level by its index in the torrent ([`FilePriority::level`]; a file
    /// left out, and one past the end, is Normal), what the engine takes; trailing Normal ones
    /// dropped (empty: all Normal).
    pub fn priorities(&self) -> Vec<u8> {
        let mut levels = Vec::new();
        for n in &self.nodes {
            let Some(i) = n.file else { continue };
            let level = if n.max > 0 {
                FilePriority::Maximum.level()
            } else if n.high > 0 {
                FilePriority::High.level()
            } else {
                continue;
            };
            if levels.len() <= i {
                levels.resize(i + 1, 0);
            }
            levels[i] = level;
        }
        levels
    }

    /// What the last action had to keep, to say (one file stays chosen).
    pub fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }

    /// Choose or leave node `m` and everything under it; its folders above follow. Returns
    /// whether anything changed. Only its subtree and the folders above it are touched.
    fn set_subtree(&mut self, m: u32, on: bool) -> bool {
        let n = &self.nodes[m as usize];
        let (df, db) = if on {
            (n.files - n.on_files, n.bytes - n.on_bytes)
        } else {
            (n.on_files, n.on_bytes)
        };
        if df == 0 {
            return false;
        }
        let end = n.end as usize;
        // Left out, its files lose their priorities (chosen again, they are Normal).
        let (dh, dm) = if on { (0, 0) } else { (n.high, n.max) };
        self.priorities_changed |= dh + dm > 0;
        for x in &mut self.nodes[m as usize..end] {
            (x.on_files, x.on_bytes) = if on { (x.files, x.bytes) } else { (0, 0) };
            if !on {
                (x.high, x.max) = (0, 0);
            }
        }
        let mut p = self.nodes[m as usize].parent;
        while p != TOP {
            let x = &mut self.nodes[p as usize];
            if on {
                x.on_files += df;
                x.on_bytes += db;
            } else {
                x.on_files -= df;
                x.on_bytes -= db;
                x.high -= dh;
                x.max -= dm;
            }
            p = x.parent;
        }
        true
    }

    /// Counts every folder again from its files (after an action over the whole torrent); a
    /// file left out loses its priority.
    fn recount(&mut self) {
        for n in self.nodes.iter_mut() {
            if n.file.is_none() {
                (n.on_files, n.on_bytes, n.high, n.max) = (0, 0, 0, 0);
            } else if n.on_files == 0 && n.high + n.max > 0 {
                (n.high, n.max) = (0, 0);
                self.priorities_changed = true;
            }
        }
        for m in (0..self.nodes.len()).rev() {
            let p = self.nodes[m].parent;
            if p != TOP {
                let n = &self.nodes[m];
                let (f, b, h, x) = (n.on_files, n.on_bytes, n.high, n.max);
                let up = &mut self.nodes[p as usize];
                up.on_files += f;
                up.on_bytes += b;
                up.high += h;
                up.max += x;
            }
        }
    }

    /// The first chosen file among `nodes` (depth first), the one kept if an action would
    /// leave nothing chosen.
    fn first_on(&self, mut nodes: impl Iterator<Item = u32>) -> Option<u32> {
        nodes.find(|&m| {
            let n = &self.nodes[m as usize];
            n.file.is_some() && n.on_files > 0
        })
    }

    /// After an action: with nothing chosen where one file must stay, `keep` comes back and
    /// the note says so.
    fn after(&mut self, changed: bool, keep: Option<u32>) {
        self.note = None;
        if self.keep_one
            && self.chosen().0 == 0
            && let Some(k) = keep
        {
            self.set_subtree(k, true);
            let name = crate::i18n::isolate(&self.nodes[k as usize].name);
            self.note = Some(crate::i18n::fmt(
                // i18n: the phone's torrent files: said when an action would leave no file chosen; a torrent already added downloads one file at least; {file} is the file kept
                crate::i18n::t("One file stays chosen: {file}"),
                &[("file", &name)],
            ));
        }
        if changed {
            self.changed = true;
        }
        if self.filtering() {
            self.count_shown();
        }
    }

    /// A tap on node `m`'s check: all of it chosen, unless it already is, then none. While
    /// filtering, a folder's takes or leaves the files it shows.
    pub fn toggle(&mut self, m: u32) {
        let on = self.tri(m) != Tri::All;
        let end = self.nodes[m as usize].end;
        if self.filtering() && self.nodes[m as usize].file.is_none() {
            self.set_shown(m..end, on);
            return;
        }
        let keep = (!on).then(|| self.first_on(m..end)).flatten();
        let changed = self.set_subtree(m, on);
        self.after(changed, keep);
    }

    pub fn select_all(&mut self) {
        let tops: Vec<u32> = self.tops().collect();
        let mut changed = false;
        for t in tops {
            changed |= self.set_subtree(t, true);
        }
        self.after(changed, None);
    }

    pub fn select_none(&mut self) {
        let keep = self.first_on(0..self.nodes.len() as u32);
        let tops: Vec<u32> = self.tops().collect();
        let mut changed = false;
        for t in tops {
            changed |= self.set_subtree(t, false);
        }
        self.after(changed, keep);
    }

    /// Every file the other way round.
    pub fn invert(&mut self) {
        let keep = self.first_on(0..self.nodes.len() as u32);
        let mut changed = false;
        for n in self.nodes.iter_mut().filter(|n| n.file.is_some()) {
            let on = n.on_files == 0;
            (n.on_files, n.on_bytes) = if on { (1, n.bytes) } else { (0, 0) };
            changed = true;
        }
        self.recount();
        self.after(changed, keep);
    }

    /// Whether a search or a kind filters the list.
    pub fn filtering(&self) -> bool {
        !self.shown.is_empty()
    }

    /// The search is a regular expression that isn't valid: it filters nothing.
    pub fn query_invalid(&self) -> bool {
        self.matcher.invalid()
    }

    /// The files the filter shows.
    pub fn matching(&self) -> u64 {
        self.shown_total().0
    }

    /// The files the filter shows and their bytes.
    pub fn shown_total(&self) -> (u64, u64) {
        if !self.filtering() {
            return (0, 0);
        }
        self.tops().fold((0, 0), |(f, b), t| {
            let s = &self.shown[t as usize];
            (f + u64::from(s.files), b + s.bytes)
        })
    }

    /// "Select these" (`on`) or "Leave these out": every file the filter shows.
    pub fn set_matching(&mut self, on: bool) {
        self.set_shown(0..self.nodes.len() as u32, on);
    }

    /// Chooses (`on`) or leaves the files among `range` that the filter shows.
    fn set_shown(&mut self, range: std::ops::Range<u32>, on: bool) {
        if !self.filtering() {
            return;
        }
        let hits: Vec<u32> = range
            .filter(|&m| self.nodes[m as usize].file.is_some() && self.shown[m as usize].files > 0)
            .collect();
        let keep = (!on).then(|| self.first_on(hits.iter().copied())).flatten();
        let mut changed = false;
        for m in hits {
            let n = &mut self.nodes[m as usize];
            let was = n.on_files > 0;
            if was != on {
                (n.on_files, n.on_bytes) = if on { (1, n.bytes) } else { (0, 0) };
                changed = true;
            }
        }
        if changed {
            self.recount();
        }
        self.after(changed, keep);
    }

    /// The kinds of file the torrent has.
    pub fn kinds(&self) -> &[Kind] {
        &self.kinds
    }

    pub fn kind(&self) -> Option<Kind> {
        self.kind
    }

    /// Shows only files of `kind` (None: every kind).
    pub fn set_kind(&mut self, kind: Option<Kind>) {
        if self.kind != kind {
            self.kind = kind;
            self.refilter();
        }
    }

    /// Takes the search box's text (`query`) as the filter, if it changed (compiled then,
    /// once: filematch.rs).
    pub fn apply_query(&mut self) {
        let q = self.query.trim();
        if q != self.applied {
            self.applied = q.to_owned();
            self.matcher = crate::filematch::Matcher::new(q);
            self.refilter();
        }
    }

    /// The files the search (with the kind chosen) shows: those whose path matches it (so a
    /// folder's name finds what is in it), and the folders above them. Every folder shown
    /// starts open.
    fn refilter(&mut self) {
        self.rows_stale = true;
        if self.matcher.is_empty() && self.kind.is_none() {
            self.shown = Vec::new();
            self.filter_open = Vec::new();
            return;
        }
        let mut shown = vec![Shown::default(); self.nodes.len()];
        for (m, n) in self.nodes.iter().enumerate() {
            if n.file.is_some()
                && self.kind.is_none_or(|k| k == n.kind)
                && self.matcher.matches(&n.path)
            {
                shown[m].files = 1;
            }
        }
        self.shown = shown;
        self.count_shown();
        self.filter_open = vec![true; self.nodes.len()];
    }

    /// The shown files' bytes and what is chosen of them, every folder counted from its files.
    fn count_shown(&mut self) {
        for (s, n) in self.shown.iter_mut().zip(&self.nodes) {
            if n.file.is_some() {
                let hit = s.files > 0;
                s.bytes = if hit { n.bytes } else { 0 };
                s.on_files = if hit { n.on_files } else { 0 };
                s.on_bytes = if hit { n.on_bytes } else { 0 };
                s.high = if hit { n.high } else { 0 };
                s.max = if hit { n.max } else { 0 };
            } else {
                *s = Shown::default();
            }
        }
        for m in (0..self.nodes.len()).rev() {
            let p = self.nodes[m].parent;
            if p != TOP {
                let s = self.shown[m];
                let x = &mut self.shown[p as usize];
                x.files += s.files;
                x.bytes += s.bytes;
                x.on_files += s.on_files;
                x.on_bytes += s.on_bytes;
                x.high += s.high;
                x.max += s.max;
            }
        }
    }

    /// Opens or closes folder `m` (only while it is shown as it is now: filtered or not).
    pub fn toggle_open(&mut self, m: u32) {
        let open = if self.filtering() {
            &mut self.filter_open[m as usize]
        } else {
            &mut self.nodes[m as usize].open
        };
        *open = !*open;
        self.rows_stale = true;
    }

    pub fn is_open(&self, m: u32) -> bool {
        if self.filtering() {
            self.filter_open[m as usize]
        } else {
            self.nodes[m as usize].open
        }
    }

    /// The rows shown (nodes, depth first), flattened again only when a folder opened or
    /// closed or the filter changed.
    pub fn rows(&mut self) -> &[u32] {
        if self.rows_stale {
            self.rows_stale = false;
            self.flattened += 1;
            let filtering = self.filtering();
            let mut rows = Vec::new();
            let mut m = 0usize;
            while m < self.nodes.len() {
                let n = &self.nodes[m];
                if filtering && self.shown[m].files == 0 {
                    m = n.end as usize;
                    continue;
                }
                rows.push(m as u32);
                let open = if filtering {
                    self.filter_open[m]
                } else {
                    n.open
                };
                m = if n.file.is_none() && !open {
                    n.end as usize
                } else {
                    m + 1
                };
            }
            self.rows = rows;
        }
        &self.rows
    }

    /// The rows [`FileTree::rows`] made last (a painter holding the tree while it draws them).
    pub fn last_rows(&self) -> &[u32] {
        &self.rows
    }

    /// Node `m`'s name, depth, file index (None: a folder), files and bytes.
    fn node(&self, m: u32) -> &Node {
        &self.nodes[m as usize]
    }
}

fn top_level(nodes: &[Node]) -> impl Iterator<Item = u32> + '_ {
    let mut m = 0usize;
    std::iter::from_fn(move || {
        let n = nodes.get(m)?;
        let id = m as u32;
        m = n.end as usize;
        Some(id)
    })
}

pub fn priority_label(p: Option<FilePriority>) -> &'static str {
    match p {
        // i18n: a torrent file's download priority: its pieces are downloaded before all others
        Some(FilePriority::Maximum) => crate::i18n::t("Maximum"),
        // i18n: a torrent file's download priority: before the Normal ones
        Some(FilePriority::High) => crate::i18n::t("High"),
        // i18n: a torrent file's download priority: the usual one
        Some(FilePriority::Normal) => crate::i18n::t("Normal"),
        // i18n: a torrent file's download priority: not downloaded at all (as its checkbox unticked)
        Some(FilePriority::Skip) => crate::i18n::t("Skip"),
        // i18n: a torrent folder's download priority when its files have different ones
        None => crate::i18n::t("Mixed"),
    }
}

/// Said in place of Skip for a file left out by its name.
pub fn excluded_label() -> &'static str {
    // i18n: a torrent file in place of its download priority: not downloaded, because its name is in the user's list of excluded file names (Add torrent → Excluded names)
    crate::i18n::t("Excluded")
}
