//! Fake torrents at the fake services (#44): a magnet link sent to the account is "fetched"
//! over a few polls, then its files are there, each a link the service hands back. Answers as each
//! service's public API documentation shows them (paths, JSON shapes, status words and codes);
//! nothing is copied from the services.
//!
//! - The torrent's name is the magnet's `dn` (else "torrent"). It holds two files:
//!   `<name>/video.mkv` (2 MB) and `<name>/extras/notes.txt` (64 KB).
//! - Its info hash (`xt=urn:btih:…`) says how it goes: `dead…` dies at the service; `one…` holds
//!   only `<name>/video.mkv`; `bad…` gives a file whose path climbs out of the folder
//!   (`../../escape.bin`); anything else is ready after two status polls.
//! - Real-Debrid's and AllDebrid's file links are the fake host's (`http://hoster.test/file/…`),
//!   unrestricted as any link; Premiumize's are the lab's own direct links (`/gen/…`).
//! - `GET /_debrid/torrents` lists what the accounts still hold (a test checks the cleanup).
//! - Real-Debrid's `selectFiles` takes `all` or the files' ids (comma-separated): only those are
//!   fetched and linked; `GET /_debrid/rd-selected/{id}` shows what a torrent was sent.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use axum::extract::{Path, Query, State as AxumState};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use bytes::Bytes;
use serde_json::{Value, json};

use crate::debrid::{HOSTER, seed};
use crate::server::Shared;

struct Torrent {
    service: &'static str,
    name: String,
    hash: String,
    polls: u32,
    /// Real-Debrid's `selectFiles`: the chosen files' ids (1-based), once chosen.
    selected: Option<Vec<usize>>,
}

pub(crate) struct State {
    torrents: Mutex<HashMap<String, Torrent>>,
    /// Real-Debrid's `selectFiles` as sent (`all` or the ids), by torrent id: kept after the
    /// torrent is deleted, for the tests (`GET /_debrid/rd-selected/{id}`).
    rd_selected: Mutex<HashMap<String, String>>,
    next: Mutex<u64>,
    tb_web: Mutex<HashMap<u64, Web>>,
    tb_device: Mutex<HashMap<String, u32>>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            torrents: Mutex::new(HashMap::new()),
            rd_selected: Mutex::new(HashMap::new()),
            next: Mutex::new(1),
            tb_web: Mutex::new(HashMap::new()),
            tb_device: Mutex::new(HashMap::new()),
        }
    }
}

fn with<T>(state: &State, f: impl FnOnce(&mut HashMap<String, Torrent>) -> T) -> T {
    f(&mut state.torrents.lock().unwrap())
}

/// The files of a torrent: (path in it, size text, bytes).
fn files(t: &Torrent) -> Vec<(String, &'static str, u64)> {
    let mut v = vec![
        (format!("{}/video.mkv", t.name), "2M", 2 << 20),
        (format!("{}/extras/notes.txt", t.name), "64K", 64 << 10),
    ];
    if t.hash.starts_with("one") {
        // A torrent of one file, kept in a folder of its name (as TorBox keeps them).
        v.truncate(1);
    }
    if t.hash.starts_with("bad") {
        v.push(("../../escape.bin".to_owned(), "1K", 1 << 10));
    }
    v
}

/// The fake host's link for a file: the same bytes on every unlock.
fn host_link(path: &str, size: &str) -> String {
    let name = path.rsplit('/').next().unwrap_or("file");
    format!("http://{HOSTER}/file/{size}/{name}")
}

/// The lab's direct link for a file (Premiumize's cloud), the bytes the fake host's would be.
fn direct_link(headers: &HeaderMap, path: &str, size: &str) -> String {
    let name = path.rsplit('/').next().unwrap_or("file");
    let lab = headers
        .get(header::HOST)
        .and_then(|h| h.to_str().ok())
        .unwrap_or("127.0.0.1");
    format!(
        "http://{lab}/gen/{size}/{name}?seed={}",
        seed(&format!("{HOSTER}/file/{size}/{name}"))
    )
}

/// A magnet link's name and hash.
fn magnet(text: &str) -> Option<(String, String)> {
    let url = url::Url::parse(text).ok()?;
    if url.scheme() != "magnet" {
        return None;
    }
    let q: HashMap<String, String> = url.query_pairs().into_owned().collect();
    let hash = q.get("xt")?.strip_prefix("urn:btih:")?.to_ascii_lowercase();
    Some((
        q.get("dn").cloned().unwrap_or_else(|| "torrent".into()),
        hash,
    ))
}

fn add(state: &State, service: &'static str, text: &str) -> Option<(String, String, String)> {
    let (name, hash) = magnet(text)?;
    let id = {
        let mut n = state.next.lock().unwrap();
        *n += 1;
        match service {
            "rd" => format!("RDT{}", *n),
            "ad" | "tb" => n.to_string(),
            _ => format!("pmt{}", *n),
        }
    };
    with(state, |m| {
        m.insert(
            id.clone(),
            Torrent {
                service,
                name: name.clone(),
                hash: hash.clone(),
                polls: 0,
                selected: None,
            },
        )
    });
    Some((id, name, hash))
}

/// One poll of a torrent: (still there, its polls so far, dead?).
fn poll(state: &State, id: &str, service: &str) -> Option<(u32, bool)> {
    with(state, |m| {
        let t = m.get_mut(id).filter(|t| t.service == service)?;
        t.polls += 1;
        Some((t.polls, t.hash.starts_with("dead")))
    })
}

fn form(body: &Bytes) -> Vec<(String, String)> {
    serde_urlencoded::from_bytes(body).unwrap_or_default()
}

fn field(f: &[(String, String)], name: &str) -> Option<String> {
    f.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone())
}

fn token_ok(headers: &HeaderMap) -> bool {
    headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .is_some_and(|t| t == "good" || t.starts_with("good-") || t.starts_with("at-"))
}

/// `GET /_debrid/torrents`: the ids the fake accounts still hold.
pub async fn held(AxumState(shared): AxumState<Arc<Shared>>) -> Response {
    let state = &shared.debrid_torrents;
    let mut ids: Vec<String> = with(state, |m| m.keys().cloned().collect());
    // TorBox's web downloads too.
    ids.extend(state.tb_web.lock().unwrap().keys().map(u64::to_string));
    axum::Json(json!(ids)).into_response()
}

/// `GET /_debrid/rd-selected/{id}`: what that fake Real-Debrid torrent was sent in
/// `selectFiles`, as plain text (`all`, `1`, `1,3`); 404 when it was sent nothing.
pub async fn rd_selected(
    AxumState(shared): AxumState<Arc<Shared>>,
    Path(id): Path<String>,
) -> Response {
    let sent = shared
        .debrid_torrents
        .rd_selected
        .lock()
        .unwrap()
        .get(&id)
        .cloned();
    match sent {
        Some(s) => s.into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

// ---- Real-Debrid -----------------------------------------------------------------------------

fn rd_error(status: StatusCode, error: &str, code: i64) -> Response {
    (
        status,
        axum::Json(json!({"error": error, "error_code": code})),
    )
        .into_response()
}

/// `POST /rd/rest/1.0/torrents/addMagnet`.
pub async fn rd_add(
    AxumState(shared): AxumState<Arc<Shared>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if !token_ok(&headers) {
        return rd_error(StatusCode::UNAUTHORIZED, "bad_token", 8);
    }
    match field(&form(&body), "magnet").and_then(|m| add(&shared.debrid_torrents, "rd", &m)) {
        Some((id, ..)) => (
            StatusCode::CREATED,
            axum::Json(json!({"id": id, "uri": format!("https://api.real-debrid.com/rest/1.0/torrents/info/{id}")})),
        )
            .into_response(),
        None => rd_error(StatusCode::BAD_REQUEST, "wrong_parameter", 2),
    }
}

/// `GET /rd/rest/1.0/torrents/info/{id}`.
pub async fn rd_info(
    AxumState(shared): AxumState<Arc<Shared>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if !token_ok(&headers) {
        return rd_error(StatusCode::UNAUTHORIZED, "bad_token", 8);
    }
    let state = &shared.debrid_torrents;
    let Some((polls, dead)) = poll(state, &id, "rd") else {
        return rd_error(StatusCode::NOT_FOUND, "unknown_ressource", 7);
    };
    let (name, hash, selected, files) = with(state, |m| {
        let t = &m[&id];
        (t.name.clone(), t.hash.clone(), t.selected.clone(), files(t))
    });
    let (status, progress) = if dead {
        ("dead", 0)
    } else if polls == 1 {
        ("magnet_conversion", 0)
    } else if selected.is_none() {
        ("waiting_files_selection", 0)
    } else if polls < 4 {
        ("downloading", 50)
    } else {
        ("downloaded", 100)
    };
    let ready = status == "downloaded";
    let chosen = |i: usize| selected.as_ref().is_some_and(|s| s.contains(&(i + 1)));
    let list: Vec<Value> = files
        .iter()
        .enumerate()
        .map(|(i, (p, _, b))| json!({"id": i + 1, "path": format!("/{p}"), "bytes": b, "selected": i32::from(chosen(i))}))
        .collect();
    // One link per selected file, in order; the torrent's size is theirs.
    let links: Vec<String> = if ready {
        files
            .iter()
            .enumerate()
            .filter(|(i, _)| chosen(*i))
            .map(|(_, (p, s, _))| host_link(p, s))
            .collect()
    } else {
        Vec::new()
    };
    let bytes: u64 = files
        .iter()
        .enumerate()
        .filter(|(i, _)| selected.is_none() || chosen(*i))
        .map(|(_, f)| f.2)
        .sum();
    axum::Json(json!({
        "id": id, "filename": name, "original_filename": name, "hash": hash, "bytes": bytes,
        "original_bytes": bytes, "host": "real-debrid.com", "split": 2000, "progress": progress,
        "status": status, "added": "2026-11-06T00:00:00.000Z", "files": list, "links": links,
    }))
    .into_response()
}

/// `POST /rd/rest/1.0/torrents/selectFiles/{id}` (`files`: `all`, or the files' ids
/// comma-separated, as Real-Debrid documents it): 204. An id the torrent hasn't: 400.
pub async fn rd_select(
    AxumState(shared): AxumState<Arc<Shared>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    body: Bytes,
) -> Response {
    if !token_ok(&headers) {
        return rd_error(StatusCode::UNAUTHORIZED, "bad_token", 8);
    }
    let Some(sent) = field(&form(&body), "files") else {
        return rd_error(StatusCode::BAD_REQUEST, "wrong_parameter", 2);
    };
    let state = &shared.debrid_torrents;
    let Some(count) = with(state, |m| m.get(&id).map(|t| files(t).len())) else {
        return rd_error(StatusCode::NOT_FOUND, "unknown_ressource", 7);
    };
    let ids: Option<Vec<usize>> = if sent == "all" {
        Some((1..=count).collect())
    } else {
        sent.split(',')
            .map(|n| {
                n.trim()
                    .parse::<usize>()
                    .ok()
                    .filter(|n| (1..=count).contains(n))
            })
            .collect()
    };
    let Some(ids) = ids.filter(|ids| !ids.is_empty()) else {
        return rd_error(StatusCode::BAD_REQUEST, "wrong_parameter", 2);
    };
    state.rd_selected.lock().unwrap().insert(id.clone(), sent);
    match with(state, |m| m.get_mut(&id).map(|t| t.selected = Some(ids))) {
        Some(()) => StatusCode::NO_CONTENT.into_response(),
        None => rd_error(StatusCode::NOT_FOUND, "unknown_ressource", 7),
    }
}

/// `DELETE /rd/rest/1.0/torrents/delete/{id}`: 204.
pub async fn rd_delete(
    AxumState(shared): AxumState<Arc<Shared>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if !token_ok(&headers) {
        return rd_error(StatusCode::UNAUTHORIZED, "bad_token", 8);
    }
    match with(&shared.debrid_torrents, |m| m.remove(&id)) {
        Some(_) => StatusCode::NO_CONTENT.into_response(),
        None => rd_error(StatusCode::NOT_FOUND, "unknown_ressource", 7),
    }
}

// ---- AllDebrid -------------------------------------------------------------------------------

fn ad_ok(data: Value) -> Response {
    axum::Json(json!({"status": "success", "data": data})).into_response()
}

fn ad_error(code: &str) -> Response {
    axum::Json(
        json!({"status": "error", "error": {"code": code, "message": format!("lab: {code}")}}),
    )
    .into_response()
}

/// `POST /ad/v4/magnet/upload` (`magnets[]`).
pub async fn ad_upload(
    AxumState(shared): AxumState<Arc<Shared>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if !token_ok(&headers) {
        return ad_error("AUTH_BAD_APIKEY");
    }
    let f = form(&body);
    let Some(m) = field(&f, "magnets[]") else {
        return ad_error("MAGNET_NO_URI");
    };
    match add(&shared.debrid_torrents, "ad", &m) {
        Some((id, name, hash)) => ad_ok(json!({"magnets": [{
            "magnet": m, "hash": hash, "name": name, "size": (2 << 20) + (64 << 10),
            "ready": false, "id": id.parse::<i64>().unwrap_or(0)}]})),
        None => ad_ok(json!({"magnets": [{"magnet": m,
            "error": {"code": "MAGNET_INVALID_URI", "message": "Magnet is not valid"}}]})),
    }
}

/// `POST /ad/v4.1/magnet/status` (`id`).
pub async fn ad_status(
    AxumState(shared): AxumState<Arc<Shared>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if !token_ok(&headers) {
        return ad_error("AUTH_BAD_APIKEY");
    }
    let id = field(&form(&body), "id").unwrap_or_default();
    let state = &shared.debrid_torrents;
    let Some((polls, dead)) = poll(state, &id, "ad") else {
        return ad_error("MAGNET_INVALID_ID");
    };
    let name = with(state, |m| m[&id].name.clone());
    let size: u64 = (2 << 20) + (64 << 10);
    let (status, code, done) = if dead {
        ("File not available - no peer", 15, 0)
    } else if polls < 3 {
        ("Downloading", 1, size / 2)
    } else {
        ("Ready", 4, size)
    };
    ad_ok(json!({"magnets": [{
        "id": id.parse::<i64>().unwrap_or(0), "filename": name, "size": size, "status": status,
        "statusCode": code, "downloaded": done, "uploaded": 0, "seeders": 3,
        "downloadSpeed": 0, "uploadSpeed": 0, "uploadDate": 0, "completionDate": 0}]}))
}

/// `POST /ad/v4/magnet/files` (`id[]`): each file a node `{n, s, l}`, each folder `{n, e}`.
pub async fn ad_files(
    AxumState(shared): AxumState<Arc<Shared>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if !token_ok(&headers) {
        return ad_error("AUTH_BAD_APIKEY");
    }
    let id = field(&form(&body), "id[]").unwrap_or_default();
    let Some(files) = with(&shared.debrid_torrents, |m| {
        m.get(&id).filter(|t| t.service == "ad").map(files)
    }) else {
        return ad_ok(
            json!({"magnets": [{"id": id, "error": {"code": "MAGNET_INVALID_ID", "message": "lab"}}]}),
        );
    };
    // The tree: the torrent's folder, its files and its "extras" folder.
    let mut root: Vec<Value> = Vec::new();
    for (path, size, bytes) in &files {
        let parts: Vec<&str> = path.split('/').collect();
        let leaf = json!({"n": parts[parts.len() - 1], "s": bytes, "l": host_link(path, size)});
        let mut level = &mut root;
        for dir in &parts[..parts.len() - 1] {
            let at = match level
                .iter()
                .position(|n| n["n"] == *dir && n.get("e").is_some())
            {
                Some(i) => i,
                None => {
                    level.push(json!({"n": dir, "e": []}));
                    level.len() - 1
                }
            };
            level = level[at]["e"].as_array_mut().expect("a folder");
        }
        level.push(leaf);
    }
    ad_ok(json!({"magnets": [{"id": id.parse::<i64>().unwrap_or(0), "files": root}]}))
}

/// `POST /ad/v4/magnet/delete` (`id`).
pub async fn ad_delete(
    AxumState(shared): AxumState<Arc<Shared>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if !token_ok(&headers) {
        return ad_error("AUTH_BAD_APIKEY");
    }
    let id = field(&form(&body), "id").unwrap_or_default();
    match with(&shared.debrid_torrents, |m| m.remove(&id)) {
        Some(_) => ad_ok(json!({"message": "Magnet was successfully deleted"})),
        None => ad_error("MAGNET_INVALID_ID"),
    }
}

// ---- Premiumize ------------------------------------------------------------------------------

fn pm_error(code: &str) -> Response {
    axum::Json(json!({"status": "error", "message": format!("lab: {code}"), "code": code}))
        .into_response()
}

/// `POST /pm/api/transfer/create` (`src`).
pub async fn pm_create(
    AxumState(shared): AxumState<Arc<Shared>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if !token_ok(&headers) {
        return pm_error("authentication_failed");
    }
    match field(&form(&body), "src").and_then(|m| add(&shared.debrid_torrents, "pm", &m)) {
        Some((id, name, _)) => {
            axum::Json(json!({"status": "success", "id": id, "name": name, "type": "torrent"}))
                .into_response()
        }
        None => pm_error("invalid_request"),
    }
}

/// `GET /pm/api/transfer/list`: every transfer, each asked once more.
pub async fn pm_list(AxumState(shared): AxumState<Arc<Shared>>, headers: HeaderMap) -> Response {
    if !token_ok(&headers) {
        return pm_error("authentication_failed");
    }
    let state = &shared.debrid_torrents;
    let ids: Vec<String> = with(state, |m| {
        m.iter()
            .filter(|(_, t)| t.service == "pm")
            .map(|(id, _)| id.clone())
            .collect()
    });
    let transfers: Vec<Value> = ids
        .iter()
        .filter_map(|id| {
            let (polls, dead) = poll(state, id, "pm")?;
            let name = with(state, |m| m[id].name.clone());
            let (status, progress, folder) = if dead {
                ("error", 0.0, Value::Null)
            } else if polls < 3 {
                ("running", 0.5, Value::Null)
            } else {
                ("finished", 1.0, json!(format!("f-{id}")))
            };
            Some(
                json!({"id": id, "name": name, "message": if dead { "lab: no peers" } else { "" },
                "status": status, "progress": progress, "folder_id": folder, "file_id": null,
                "created_at": 0}),
            )
        })
        .collect();
    axum::Json(json!({"status": "success", "transfers": transfers})).into_response()
}

/// `GET /pm/api/folder/list?id=`: `f-<transfer>` is the torrent's folder, `f-<transfer>-x` its
/// "extras".
pub async fn pm_folder(
    AxumState(shared): AxumState<Arc<Shared>>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if !token_ok(&headers) {
        return pm_error("authentication_failed");
    }
    let fid = q.get("id").cloned().unwrap_or_default();
    let (tid, extras) = match fid.strip_prefix("f-") {
        Some(rest) => match rest.strip_suffix("-x") {
            Some(t) => (t.to_owned(), true),
            None => (rest.to_owned(), false),
        },
        None => return pm_error("not_found"),
    };
    let Some(files) = with(&shared.debrid_torrents, |m| m.get(&tid).map(files)) else {
        return pm_error("not_found");
    };
    let mut content = Vec::new();
    for (path, size, bytes) in &files {
        let in_extras = path.contains("/extras/");
        let name = path.rsplit('/').next().unwrap_or("file");
        if in_extras == extras {
            content.push(
                json!({"id": format!("i-{name}"), "name": name, "type": "file",
                "size": bytes, "mime_type": "application/octet-stream", "created_at": 0,
                "link": direct_link(&headers, path, size)}),
            );
        }
    }
    if !extras {
        content.push(json!({"id": format!("f-{tid}-x"), "name": "extras", "type": "folder", "created_at": 0}));
    }
    axum::Json(json!({"status": "success", "name": "x", "parent_id": "root", "folder_id": fid, "content": content}))
        .into_response()
}

/// `POST /pm/api/transfer/delete` (`id`).
pub async fn pm_delete(
    AxumState(shared): AxumState<Arc<Shared>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if !token_ok(&headers) {
        return pm_error("authentication_failed");
    }
    let id = field(&form(&body), "id").unwrap_or_default();
    match with(&shared.debrid_torrents, |m| m.remove(&id)) {
        Some(_) => axum::Json(json!({"status": "success"})).into_response(),
        None => pm_error("not_found"),
    }
}

// ---- TorBox, as https://api-docs.torbox.app/ documents it ------------------------------------
//
// `{"success","error","detail","data"}`, the error a code. Tokens `good` (premium) and `free`
// (Bearer; `requestdl` takes `?token=`). Web downloads of the fake host's links and torrents (the
// store above, service "tb"), each ready after two `mylist` polls; every file's link is the lab's own direct one.

/// A web download: (its polls so far, the file's size, name and direct link, the link it was
/// made from).
type Web = (u32, u64, String, String, String);

fn tb_ok(data: Value) -> Response {
    axum::Json(json!({"success": true, "error": null, "detail": "lab", "data": data}))
        .into_response()
}

fn tb_error(status: StatusCode, code: &str) -> Response {
    (
        status,
        axum::Json(
            json!({"success": false, "error": code, "detail": format!("lab: {code}"), "data": null}),
        ),
    )
        .into_response()
}

/// As the documentation shows it: `ITEM_NOT_FOUND` with `success: true`.
fn tb_not_found() -> Response {
    (
        StatusCode::NOT_FOUND,
        axum::Json(
            json!({"success": true, "error": "ITEM_NOT_FOUND", "detail": "lab", "data": null}),
        ),
    )
        .into_response()
}

fn tb_token(t: &str) -> Option<bool> {
    match t {
        t if t == "good" || t.starts_with("good-") => Some(true),
        "free" => Some(false),
        _ => None,
    }
}

fn tb_premium(headers: &HeaderMap) -> Option<bool> {
    tb_token(
        headers
            .get(header::AUTHORIZATION)?
            .to_str()
            .ok()?
            .strip_prefix("Bearer ")?,
    )
}

fn tb_bad_token() -> Response {
    tb_error(StatusCode::FORBIDDEN, "BAD_TOKEN")
}

fn tb_next(state: &State) -> u64 {
    let mut n = state.next.lock().unwrap();
    *n += 1;
    *n
}

/// `GET /tb/v1/api/user/me`.
pub async fn tb_user(headers: HeaderMap) -> Response {
    let Some(premium) = tb_premium(&headers) else {
        return tb_bad_token();
    };
    let until = if premium {
        "2099-01-01T00:00:00Z"
    } else {
        "2020-01-01T00:00:00Z"
    };
    tb_ok(
        json!({"id": 1, "email": "lab@example.invalid", "plan": if premium { 2 } else { 0 },
        "is_subscribed": premium, "premium_expires_at": until}),
    )
}

/// `GET /tb/v1/api/user/auth/device/start?app=` (public).
pub async fn tb_device_start(AxumState(shared): AxumState<Arc<Shared>>) -> Response {
    let state = &shared.debrid_torrents;
    let device = format!("tbdev{}", tb_next(state));
    state.tb_device.lock().unwrap().insert(device.clone(), 0);
    tb_ok(
        json!({"device_code": device, "interval": 0, "expires_at": "2099-01-01T00:00:00Z",
        "verification_url": "https://torbox.app/oauth/device?app=MisterDownloadManager",
        "friendly_verification_url": "https://tor.box/link", "code": "123456"}),
    )
}

/// `POST /tb/v1/api/user/auth/device/token`, JSON `device_code`: allowed on the third poll,
/// then a premium token (`good-device`).
pub async fn tb_device_token(
    AxumState(shared): AxumState<Arc<Shared>>,
    body: Bytes,
) -> Response {
    let v: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
    let device = v["device_code"].as_str().unwrap_or_default().to_owned();
    let mut all = shared.debrid_torrents.tb_device.lock().unwrap();
    let Some(polls) = all.get_mut(&device) else {
        return tb_error(StatusCode::BAD_REQUEST, "ITEM_NOT_FOUND");
    };
    *polls += 1;
    if *polls < 3 {
        return tb_error(StatusCode::BAD_REQUEST, "DEVICE_CODE_NOT_USED");
    }
    tb_ok(json!({"access_token": "good-device", "token_type": "Bearer"}))
}

/// `GET /tb/v1/api/webdl/hosters` (public).
pub async fn tb_hosters() -> Response {
    tb_ok(
        json!([{"id": 1, "name": "Hostertest", "domains": [HOSTER, "hoster2.test"],
        "status": true, "type": "hoster"}]),
    )
}

/// `POST /tb/v1/api/webdl/createwebdownload` (`link`).
pub async fn tb_web_create(
    AxumState(shared): AxumState<Arc<Shared>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let Some(premium) = tb_premium(&headers) else {
        return tb_bad_token();
    };
    let Some(link) = field(&form(&body), "link").and_then(|l| url::Url::parse(&l).ok()) else {
        return tb_error(StatusCode::BAD_REQUEST, "INVALID_LINK");
    };
    let (size, name, direct) = match crate::debrid::direct_for(&headers, &link) {
        Ok(d) => d,
        Err("unsupported") => return tb_error(StatusCode::BAD_REQUEST, "UNSUPPORTED_SITE"),
        Err("down") => return tb_error(StatusCode::INTERNAL_SERVER_ERROR, "TEMPORARILY_DISABLED"),
        Err(_) => return tb_error(StatusCode::BAD_REQUEST, "LINK_OFFLINE"),
    };
    if !premium {
        return tb_error(StatusCode::FORBIDDEN, "PLAN_RESTRICTED_FEATURE");
    }
    let state = &shared.debrid_torrents;
    let id = tb_next(state);
    state
        .tb_web
        .lock()
        .unwrap()
        .insert(id, (0, size, name, direct, link.to_string()));
    tb_ok(json!({"hash": "h", "webdownload_id": id, "auth_id": "a"}))
}

/// One `mylist` entry: still at it for two polls, then finished with `files`.
fn tb_item(id: u64, name: &str, polls: u32, dead: bool, files: Vec<Value>) -> Value {
    let done = polls > 2 && !dead;
    let state = if dead {
        "failed"
    } else if done {
        "completed"
    } else {
        "downloading"
    };
    json!({"id": id, "name": name, "download_state": state,
        "progress": if done { 1.0 } else { 0.5 }, "download_finished": done,
        "download_present": done, "error": null, "files": if done { files } else { vec![] }})
}

/// `GET /tb/v1/api/{webdl,torrents}/mylist?id=`.
pub async fn tb_list(
    AxumState(shared): AxumState<Arc<Shared>>,
    headers: HeaderMap,
    Path(kind): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if tb_premium(&headers).is_none() {
        return tb_bad_token();
    }
    let state = &shared.debrid_torrents;
    let id: u64 = q.get("id").and_then(|i| i.parse().ok()).unwrap_or(0);
    if kind == "webdl" {
        let mut all = state.tb_web.lock().unwrap();
        // No id: the whole list, each with the link it was made from.
        if !q.contains_key("id") {
            if all.is_empty() {
                return tb_not_found();
            }
            let list: Vec<Value> = all
                .iter()
                .map(|(id, (polls, _, name, _, link))| {
                    let mut v = tb_item(*id, name, *polls, false, vec![]);
                    v["original_url"] = json!(link);
                    v
                })
                .collect();
            return tb_ok(json!(list));
        }
        let Some((polls, size, name, _, _)) = all.get_mut(&id) else {
            return tb_not_found();
        };
        *polls += 1;
        let files = vec![json!({"id": 0, "name": name, "short_name": name, "size": size})];
        return tb_ok(tb_item(id, name, *polls, false, files));
    }
    let Some((polls, dead)) = poll(state, &id.to_string(), "tb") else {
        return tb_not_found();
    };
    let Some((name, list)) = with(state, |m| {
        m.get(&id.to_string()).map(|t| (t.name.clone(), files(t)))
    }) else {
        return tb_not_found();
    };
    let files = list
        .iter()
        .enumerate()
        .map(|(i, (path, _, bytes))| {
            json!({"id": i, "name": path, "short_name": path.rsplit('/').next().unwrap_or(path),
                "size": bytes})
        })
        .collect();
    tb_ok(tb_item(id, &name, polls, dead, files))
}

/// `GET /tb/v1/api/{webdl,torrents}/requestdl?token=&<id>=&file_id=&redirect=false`.
pub async fn tb_requestdl(
    AxumState(shared): AxumState<Arc<Shared>>,
    headers: HeaderMap,
    Path(kind): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if q.get("token").and_then(|t| tb_token(t)).is_none() {
        return tb_bad_token();
    }
    if q.get("redirect").map(String::as_str) != Some("false") {
        // MDM always asks for the link itself: a redirect puts the key in the download's address.
        return tb_error(StatusCode::BAD_REQUEST, "INVALID_OPTION");
    }
    let state = &shared.debrid_torrents;
    let file: usize = q.get("file_id").and_then(|i| i.parse().ok()).unwrap_or(0);
    let id_name = if kind == "webdl" {
        "web_id"
    } else {
        "torrent_id"
    };
    let id: u64 = q.get(id_name).and_then(|i| i.parse().ok()).unwrap_or(0);
    if kind == "webdl" {
        let all = state.tb_web.lock().unwrap();
        return match all.get(&id) {
            Some((_, _, _, direct, _)) => tb_ok(json!(direct)),
            None => tb_not_found(),
        };
    }
    match with(state, |m| m.get(&id.to_string()).map(files)).and_then(|l| l.into_iter().nth(file))
    {
        Some((path, size, _)) => tb_ok(json!(direct_link(&headers, &path, size))),
        None => tb_not_found(),
    }
}

/// `POST /tb/v1/api/torrents/createtorrent` (`magnet`).
pub async fn tb_torrent_create(
    AxumState(shared): AxumState<Arc<Shared>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if tb_premium(&headers).is_none() {
        return tb_bad_token();
    }
    match field(&form(&body), "magnet").and_then(|m| add(&shared.debrid_torrents, "tb", &m)) {
        Some((id, _, hash)) => tb_ok(
            json!({"hash": hash, "torrent_id": id.parse::<u64>().unwrap_or(0), "auth_id": "a"}),
        ),
        None => tb_error(StatusCode::BAD_REQUEST, "BOZO_TORRENT"),
    }
}

/// `POST /tb/v1/api/{webdl/controlwebdownload,torrents/controltorrent}`, JSON
/// `{"<webdl_id|torrent_id>": id, "operation": "delete"}`.
pub async fn tb_control(
    AxumState(shared): AxumState<Arc<Shared>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if tb_premium(&headers).is_none() {
        return tb_bad_token();
    }
    let v: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
    if v["operation"] != "delete" {
        return tb_error(StatusCode::BAD_REQUEST, "INVALID_OPTION");
    }
    let Some(id) = ["webdl_id", "torrent_id"]
        .iter()
        .find_map(|k| v[k].as_u64())
    else {
        return tb_error(StatusCode::BAD_REQUEST, "MISSING_REQUIRED_OPTION");
    };
    let state = &shared.debrid_torrents;
    let torrent = with(state, |m| m.remove(&id.to_string())).is_some();
    let web = state.tb_web.lock().unwrap().remove(&id).is_some();
    if torrent || web {
        tb_ok(Value::Null)
    } else {
        tb_not_found()
    }
}
