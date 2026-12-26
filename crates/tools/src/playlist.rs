//! A page's list of videos (#69): a playlist, a channel, an album. Listed by yt-dlp flat (each
//! entry its address, title and length, no video looked up) and lazily (`--lazy-playlist`: each
//! entry printed as yt-dlp reads it, one JSON line, never the whole list as one document), so a
//! list of six and one of six thousand cost the same to start, the window shows them as they
//! come, and the listing can be stopped at any point.
//!
//! Bounded on purpose: at most [`MAX_ENTRIES`] entries are kept, a line longer than
//! [`MAX_LINE`] is skipped, and nothing here recurses.

use std::path::Path;
use std::sync::{Arc, Mutex};

use serde::Deserialize;

use crate::proc::{self, ProcError, Spawned};

/// Entries kept at most (about 200 bytes each: a few MB). YouTube's own playlists stop at
/// 5,000; a channel is listed a page at a time ([`PAGE`]).
pub const MAX_ENTRIES: usize = 20_000;
/// A flat entry is a few hundred bytes; a line far past that is not one.
const MAX_LINE: usize = 256 * 1024;
/// A list whose size isn't known (a channel: its newest first) is listed this many at a time.
pub const PAGE: u64 = 50;

/// One video of the list.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// Its place in the list, from 1.
    pub index: u64,
    /// The video's own page (what a download looks up); the list's page with the video's id
    /// ([`in_list`]) when it has no page of its own.
    pub url: String,
    pub title: String,
    /// Seconds, when the site says.
    pub duration: Option<f64>,
    /// Private, deleted or otherwise not downloadable, by what the site lists.
    pub unavailable: bool,
}

/// Where a listing is.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Progress {
    /// Entries listed so far.
    pub listed: usize,
    /// The list's size, when the site says.
    pub total: Option<u64>,
    /// The list's title, from its entries.
    pub title: Option<String>,
    /// yt-dlp has finished (or was stopped).
    pub done: bool,
    /// More were there than [`MAX_ENTRIES`]: the listing stopped there.
    pub capped: bool,
    pub error: Option<String>,
    /// yt-dlp's last warning, when it ended by itself without an error (#2731): a list that came
    /// short ("Incomplete data received. Giving up after 3 retries", "unavailable videos are
    /// hidden") says why there, and nowhere else.
    pub warning: Option<String>,
}

#[derive(Deserialize)]
struct RawEntry {
    id: Option<String>,
    url: Option<String>,
    webpage_url: Option<String>,
    playlist_webpage_url: Option<String>,
    title: Option<String>,
    thumbnail: Option<String>,
    duration: Option<f64>,
    playlist_index: Option<u64>,
    playlist_count: Option<u64>,
    playlist_title: Option<String>,
    availability: Option<String>,
}

/// Titles YouTube gives the entries it won't show.
const GONE: [&str; 3] = ["[Private video]", "[Deleted video]", "[Unavailable video]"];

/// A length as a clock reads it: `9:18`, `1:02:05`.
pub fn clock(secs: f64) -> String {
    let s = secs.max(0.0).round() as u64;
    let (h, m, s) = (s / 3600, s / 60 % 60, s % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

/// What an address's fragment starts with when it names one video of the page's list, and what
/// comes between that video's id and its mark ([`mark_of`]).
const ITEM: &str = "mdm-item=";
const MARK: &str = "&mdm-mark=";

/// One video of a page's list, as [`in_list`] names it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Item {
    id: String,
    mark: String,
}

/// What tells a video from the others of its page, whatever its place there: `p` and its
/// picture's path (no server or query: they change from one look-up to the next), or `t` and its
/// title when it has no picture. Its id alone isn't enough, nor its title: yt-dlp counts a Steam
/// page's trailers (`105600-2`, "Terraria video 2"), so one added at the top moves them all.
/// Shortened to a checksum.
fn mark_of(picture: Option<&str>, title: Option<&str>) -> String {
    use sha2::{Digest, Sha256};
    let path = picture
        .and_then(|p| url::Url::parse(p).ok())
        .map(|p| p.path().to_owned())
        .filter(|p| p.len() > 1);
    let (kind, of) = match path {
        Some(path) => ('p', path),
        None => ('t', title.unwrap_or_default().to_owned()),
    };
    format!("{kind}{}", hex::encode(&Sha256::digest(of.as_bytes())[..8]))
}

/// The address of the video `id` of a page that is itself its list (#2731: a Steam store page's
/// trailers, a post's several videos): yt-dlp gives each of them the page's own address, so each
/// one's download read the whole list again and saved its first video. Which one goes in the
/// fragment, which no site is sent; [`one_of_list`] reads it.
fn in_list(page: &str, id: &str, mark: &str) -> String {
    let id = percent_encoding::utf8_percent_encode(id, percent_encoding::NON_ALPHANUMERIC);
    let page = page.split('#').next().unwrap_or(page);
    format!("{page}#{ITEM}{id}{MARK}{mark}")
}

/// `url` without the video it names ([`in_list`]), and that video.
pub(crate) fn item_of(url: &str) -> (&str, Option<Item>) {
    let Some((page, named)) = url
        .split_once('#')
        .and_then(|(page, f)| Some((page, f.strip_prefix(ITEM)?)))
    else {
        return (url, None);
    };
    let (id, mark) = named.split_once(MARK).unwrap_or((named, ""));
    let id = percent_encoding::percent_decode_str(id)
        .decode_utf8_lossy()
        .into_owned();
    let mark = mark.to_owned();
    (page, Some(Item { id, mark }))
}

/// The video `item` in yt-dlp's answer `info` for its page: the one entry with its mark, wherever
/// it is now; with its id too where several share the mark, or the mark is only a title. An
/// error, never another video, when none is or when several are.
pub(crate) fn one_of_list(
    mut info: serde_json::Value,
    item: &Item,
) -> Result<serde_json::Value, String> {
    let mut videos = match info.get_mut("entries").map(serde_json::Value::take) {
        Some(serde_json::Value::Array(entries)) => entries,
        _ => vec![info],
    };
    let said = |v: &serde_json::Value, key: &str| {
        let text = v.get(key).and_then(|t| t.as_str());
        text.map(str::to_owned)
    };
    // Listed without a picture: its title counts, even if the page's answer has one now.
    let titled = item.mark.starts_with('t');
    videos.retain(|v| {
        let picture = said(v, "thumbnail").filter(|_| !titled);
        mark_of(picture.as_deref(), said(v, "title").as_deref()) == item.mark
    });
    if videos.len() > 1 || titled {
        videos.retain(|v| said(v, "id").as_deref() == Some(item.id.as_str()));
    }
    match (videos.pop(), videos.is_empty()) {
        (Some(video), true) => Ok(video),
        _ => Err("The page's videos have changed, and this one can't be found among them for certain. Add the page again and choose it there.".into()),
    }
}

/// One line of `--flat-playlist -j`: the entry, and what it says of the list.
fn parse_line(line: &[u8], fallback_index: u64) -> Option<(Entry, Option<u64>, Option<String>)> {
    let raw: RawEntry = serde_json::from_slice(line).ok()?;
    let url = raw
        .webpage_url
        .or(raw.url)
        .filter(|u| u.starts_with("http://") || u.starts_with("https://"))?;
    let id = said(raw.id);
    let url = match &id {
        Some(id) if raw.playlist_webpage_url.as_ref() == Some(&url) => in_list(
            &url,
            id,
            &mark_of(raw.thumbnail.as_deref(), raw.title.as_deref()),
        ),
        _ => url,
    };
    let title = said(raw.title)
        .or_else(|| id.clone())
        .unwrap_or_else(|| url.clone());
    let unavailable = GONE.contains(&title.as_str())
        || matches!(
            raw.availability.as_deref(),
            Some("private" | "premium_only" | "subscriber_only" | "needs_auth")
        );
    Some((
        Entry {
            index: raw.playlist_index.unwrap_or(fallback_index),
            url,
            title,
            duration: raw.duration.filter(|d| d.is_finite() && *d >= 0.0),
            unavailable,
        },
        raw.playlist_count,
        raw.playlist_title,
    ))
}

#[derive(Default)]
struct Shared {
    entries: Vec<Entry>,
    progress: Progress,
}

/// A listing running in the background: entries come in as yt-dlp prints them.
pub struct Listing {
    shared: Arc<Mutex<Shared>>,
    child: Arc<Mutex<Option<Spawned>>>,
}

impl Listing {
    /// List `url`'s entries `from` to `to` (from 1; `to` None: to the end), flat and lazily.
    pub fn start(
        exe: &Path,
        url: &str,
        browser: &proc::FromBrowser,
        from: u64,
        to: Option<u64>,
    ) -> Result<Listing, ProcError> {
        let from = from.max(1);
        let range = match to {
            Some(t) => format!("{from}:{}", t.max(from)),
            None => format!("{from}:"),
        };
        let mut args: Vec<String> = [
            "--flat-playlist",
            "--lazy-playlist",
            "-j",
            "--playlist-items",
            &range,
        ]
        .map(String::from)
        .to_vec();
        let (theirs, cookies) = browser.args(url)?;
        args.extend(theirs);
        let cmd = proc::ytdlp(exe, &[], &args, url)?;
        let mut spawned = proc::spawn(cmd, "yt-dlp")?;
        let stdout = spawned.child.stdout.take().expect("piped");
        let shared = Arc::new(Mutex::new(Shared::default()));
        let child = Arc::new(Mutex::new(Some(spawned)));
        {
            let (shared, child) = (shared.clone(), child.clone());
            std::thread::spawn(move || {
                let _cookies = cookies;
                // To yt-dlp's end (#1521: not to that of whatever it started).
                let mut output = proc::Output::read(stdout, MAX_LINE);
                read(|| output.next_line(|| proc::ended(&child)), &shared, from);
                if output.held_open() {
                    proc::note_held_open("yt-dlp");
                }
                // yt-dlp's end: its own failure (a wrong address, a site that stopped answering).
                let capped = shared
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .progress
                    .capped;
                // Capped, nobody reads it any more: ended, not waited for.
                if capped && let Some(s) = child.lock().unwrap_or_else(|e| e.into_inner()).as_mut()
                {
                    s.kill();
                }
                // Polled with the lock free in between, so `cancel` never waits on it. Its
                // failure, else its last warning (#2731: yt-dlp that gives up on a list's next
                // page only warns, and ends as if the list were whole).
                let (failure, warning) = loop {
                    let mut slot = child.lock().unwrap_or_else(|e| e.into_inner());
                    let Some(s) = slot.as_mut() else {
                        break (None, None);
                    };
                    match s.child.try_wait() {
                        // Its last words read outside the lock (`failure` may wait for them).
                        Ok(Some(st)) => {
                            let ended = slot.take().expect("checked");
                            drop(slot);
                            break if st.success() {
                                (None, ended.last_warning())
                            } else {
                                (Some(ended.failure().to_string()), None)
                            };
                        }
                        Ok(None) => {}
                        Err(_) => break (None, None),
                    }
                    drop(slot);
                    std::thread::sleep(std::time::Duration::from_millis(100));
                };
                child.lock().unwrap_or_else(|e| e.into_inner()).take();
                let mut sh = shared.lock().unwrap_or_else(|e| e.into_inner());
                // Told even part-way (a site that stopped answering): what was listed stays, and
                // the window says where it stopped. Stopped by us (capped, cancelled): no error.
                if !sh.progress.capped {
                    sh.progress.error = failure;
                    sh.progress.warning = warning;
                }
                sh.progress.done = true;
            });
        }
        Ok(Listing { shared, child })
    }

    pub fn progress(&self) -> Progress {
        self.shared.lock().unwrap().progress.clone()
    }

    /// The entries listed after the first `seen` (the window takes them as they come).
    pub fn entries_from(&self, seen: usize) -> Vec<Entry> {
        let sh = self.shared.lock().unwrap();
        sh.entries
            .get(seen..)
            .map(<[Entry]>::to_vec)
            .unwrap_or_default()
    }

    /// Stop listing (what was listed stays).
    pub fn cancel(&self) {
        if let Some(mut s) = self.child.lock().unwrap().take() {
            s.kill();
        }
        self.shared.lock().unwrap().progress.done = true;
    }
}

impl Drop for Listing {
    fn drop(&mut self) {
        self.cancel();
    }
}

/// Read yt-dlp's lines into `shared` until it ends, the list is capped, or it's stopped.
fn read(mut next: impl FnMut() -> Option<Vec<u8>>, shared: &Mutex<Shared>, from: u64) {
    let mut next_index = from;
    // The rest of a line longer than MAX_LINE (it comes MAX_LINE bytes at a time): skipped.
    let mut skipping = false;
    while let Some(buf) = next() {
        let whole = buf.last() == Some(&b'\n');
        if skipping || (buf.len() >= MAX_LINE && !whole) {
            skipping = !whole;
            continue;
        }
        let Some((entry, total, title)) = parse_line(&buf, next_index) else {
            continue;
        };
        next_index = entry.index.saturating_add(1);
        let mut sh = shared.lock().unwrap();
        if sh.progress.done {
            return;
        }
        if sh.entries.len() >= MAX_ENTRIES {
            sh.progress.capped = true;
            return;
        }
        if sh.progress.total.is_none() {
            sh.progress.total = total;
        }
        if sh.progress.title.is_none() {
            sh.progress.title = title.filter(|t| !t.trim().is_empty());
        }
        sh.entries.push(entry);
        sh.progress.listed = sh.entries.len();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINE: &str = r#"{"_type": "url", "ie_key": "Youtube", "id": "Zezt6EsG9WE", "url": "https://www.youtube.com/watch?v=Zezt6EsG9WE", "title": "NASA Moon Base", "duration": 558, "playlist_index": 7, "playlist_count": 3912, "playlist_title": "NASA - Videos"}"#;

    #[test]
    fn lengths_read_as_clocks() {
        assert_eq!(clock(558.0), "9:18");
        assert_eq!(clock(3725.4), "1:02:05");
        assert_eq!(clock(7.0), "0:07");
    }

    /// #2731: a Steam store page's trailers, as yt-dlp lists them: videos whose address is the
    /// page's own, their ids and titles only counted. Each download takes its own from the page's
    /// list, wherever it is by then, or none.
    #[test]
    fn videos_of_one_page_are_told_apart() {
        let page = "https://store.example.test/app/105600/";
        // The video whose picture is `picture`, listed at `place`; its picture's server and query
        // are the look-up's own.
        let entry = |place: u32, picture: &str, look: u32| {
            serde_json::json!({"id": format!("105600-{place}"), "title": format!("A game video {place}"),
                "thumbnail": format!("https://cdn{look}.example.test/apps/{picture}/movie.jpg?t={look}"),
                "webpage_url": page, "playlist_webpage_url": page, "playlist_index": place})
        };
        let address =
            |e: &serde_json::Value| parse_line(e.to_string().as_bytes(), 1).unwrap().0.url;
        let list = |entries: &[serde_json::Value]| serde_json::json!({"_type": "playlist", "entries": entries});
        let take = |url: &str, info: serde_json::Value| {
            url::Url::parse(url).unwrap();
            let (asked, item) = item_of(url);
            assert_eq!(asked, page, "the site is asked for its page");
            one_of_list(info, &item.unwrap())
        };
        let listed = ["a", "b", "c"].iter().zip(1..).map(|(p, i)| entry(i, p, 1));
        let urls: Vec<String> = listed.map(|e| address(&e)).collect();
        assert!(urls[1].starts_with(&format!("{page}#mdm-item=105600%2D2&mdm-mark=p")));
        let same = list(&[entry(1, "a", 2), entry(2, "b", 2), entry(3, "c", 2)]);
        // One added at the top: every id and title now names another video.
        let moved = list(&[
            entry(1, "new", 3),
            entry(2, "a", 3),
            entry(3, "b", 3),
            entry(4, "c", 3),
        ]);
        for (i, url) in urls.iter().enumerate() {
            assert_eq!(
                take(url, same.clone()).unwrap(),
                entry(i as u32 + 1, ["a", "b", "c"][i], 2)
            );
            assert_eq!(
                take(url, moved.clone()).unwrap(),
                entry(i as u32 + 2, ["a", "b", "c"][i], 3)
            );
        }
        // Gone, another in its place, or the page one other video now: none.
        for info in [
            list(&[entry(1, "a", 2), entry(2, "c", 2)]),
            list(&[]),
            entry(2, "new", 2),
        ] {
            let e = take(&urls[1], info).unwrap_err();
            assert!(e.contains("Add the page again"), "{e}");
        }
        assert_eq!(
            take(&urls[1], entry(1, "b", 2)).unwrap(),
            entry(1, "b", 2),
            "the only one left"
        );

        // No pictures: the id and the title together; the same picture for all: the id.
        let plain = |id: &str, title: &str| serde_json::json!({"id": id, "title": title, "webpage_url": page, "playlist_webpage_url": page});
        let two = address(&plain("a b/#&2", "Two"));
        let now = list(&[plain("1", "One"), plain("a b/#&2", "Two")]);
        assert_eq!(take(&two, now).unwrap(), plain("a b/#&2", "Two"));
        let mut pictured = plain("a b/#&2", "Two");
        pictured["thumbnail"] = "https://cdn.example.test/two.jpg".into();
        assert_eq!(take(&two, list(&[pictured.clone()])).unwrap(), pictured);
        assert!(
            take(&two, list(&[plain("a b/#&2", "One")])).is_err(),
            "its title changed"
        );
        assert!(
            take(&two, list(&[plain("3", "Two")])).is_err(),
            "its id changed"
        );
        let shared = list(&[entry(1, "all", 2), entry(2, "all", 2)]);
        assert_eq!(
            take(&address(&entry(2, "all", 1)), shared).unwrap(),
            entry(2, "all", 2)
        );
        // The same twice: neither for certain.
        let twice = list(&[plain("a b/#&2", "Two"), plain("a b/#&2", "Two")]);
        assert!(take(&two, twice).is_err());

        // Any other address, with a fragment of the site's own or none, is as it was.
        for url in ["https://site.test/v/1", "https://site.test/v/1#t=30"] {
            assert_eq!(item_of(url), (url, None));
        }
    }

    #[test]
    fn an_entry_and_what_it_says_of_its_list() {
        let (e, total, title) = parse_line(LINE.as_bytes(), 1).unwrap();
        assert_eq!(e.index, 7);
        assert_eq!(e.url, "https://www.youtube.com/watch?v=Zezt6EsG9WE");
        assert_eq!(e.title, "NASA Moon Base");
        assert_eq!(e.duration, Some(558.0));
        assert!(!e.unavailable);
        assert_eq!(
            (total, title.as_deref()),
            (Some(3912), Some("NASA - Videos"))
        );
        // A private one is kept, marked; a line that is no entry (or no web address) isn't.
        let private = r#"{"url": "https://www.youtube.com/watch?v=x", "title": "[Private video]"}"#;
        let (p, _, _) = parse_line(private.as_bytes(), 9).unwrap();
        assert!(p.unavailable);
        assert_eq!(p.index, 9, "no index of its own: the one after the last");
        assert!(parse_line(b"not json", 1).is_none());
        assert!(parse_line(br#"{"url": "file:///etc/passwd", "title": "x"}"#, 1).is_none());
    }

    /// `text` read as yt-dlp's output is ([`proc::Output`]).
    fn read_text(text: String, shared: &Mutex<Shared>) {
        let mut output = proc::Output::read(std::io::Cursor::new(text.into_bytes()), MAX_LINE);
        read(|| output.next_line(|| false), shared, 1);
    }

    /// Thousands of lines, a giant one among them, and garbage: read in order, the giant one
    /// skipped, the list capped at MAX_ENTRIES, and quickly (no quadratic step).
    #[test]
    fn a_long_list_is_read_in_order_and_capped() {
        let lines = |n: usize, giant: bool| {
            let mut text = String::new();
            for i in 1..=n {
                text.push_str(&format!(
                    r#"{{"url": "https://v.example/{i}", "title": "Video {i}", "playlist_index": {i}}}"#
                ));
                text.push('\n');
                if giant && i == 3 {
                    text.push_str(&format!(
                        "{{\"title\": \"{}\"}}\n",
                        "x".repeat(MAX_LINE * 2)
                    ));
                    text.push_str("garbage\n");
                }
            }
            text
        };
        let text = lines(MAX_ENTRIES + 500, true);
        let shared = Mutex::new(Shared::default());
        read_text(text, &shared);
        let sh = shared.lock().unwrap();
        assert_eq!(sh.entries.len(), MAX_ENTRIES);
        assert!(sh.progress.capped);
        assert_eq!(
            sh.entries[3].title, "Video 4",
            "the giant line skipped, order kept"
        );
        // A list 16 times as long costs about as much as 16 short lists (a square: 16 times as
        // much), on any machine; the long one under the cap, read to its end.
        tdm_labserver::growth::assert_linear(
            (MAX_ENTRIES - 1) / tdm_labserver::growth::SCALE,
            |n| (lines(n, false), Mutex::new(Shared::default())),
            |(text, shared)| read_text(text, &shared),
        );
    }
}
