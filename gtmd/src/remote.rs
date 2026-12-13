// Copyright (c) 2026
// Author: prjctimg <prjctimg@outlook.com>
// Blocking HTTP byte source for symphonia-based native streaming
//
// This is free software released under the GPL-3.0 license.

use std::collections::{HashMap, VecDeque};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::Duration;

use gtm::audio::symphonia::StreamingReopen;
use tracing::warn;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
const READ_TIMEOUT: Duration = Duration::from_secs(60);

/// How many ICY titles are kept. A tracklist, not a log: forty entries is about
/// a radio hour and is the depth the published tracklists themselves reach.
const ICY_HISTORY: usize = 40;

/// The titles seen on the current stream, oldest first.
pub type IcyTitles = VecDeque<String>;

/// Shared slot that receives the ICY `StreamTitle`s parsed off a live stream.
/// Written on the decode thread; polled at ~1 Hz by the daemon.
///
/// A history rather than a single value, because a single value is all the
/// three registered sources need and everything else needs this. lauth.de,
/// SomaFM and dancewave each publish a tracklist, and the long tail of
/// radio-browser results matches none of them -- `track_fetch` answers
/// "no tracklist source for <host>" and the queue shows the station name alone.
/// ICY is the one thing every one of them carries, so the list can be read off
/// the stream rather than found, and it costs nothing on a station that already
/// has a source: those keep publishing theirs, which carries artist, album art
/// and timestamps ICY does not.
pub type IcySlot = Arc<Mutex<IcyTitles>>;

/// Shoutcast/ICEcast transparently tag a request with `Icy-MetaData: 1` so it
/// advertises metadata mode.
pub(crate) const ICY_META_HEADER: &str = "Icy-MetaData";
pub(crate) const ICY_META_INTERVAL: &str = "icy-metaint";

/// A blocking HTTP(S) transport exposed as a `std::io::Read` so symphonia's
/// decoder can stream radio and podcast audio natively. Reads block on the
/// decode thread exactly like local file I/O; dropping the source (a
/// pause/stop/switch) closes the underlying connection and cancels the fetch.
pub struct HttpReader {
    response: reqwest::blocking::Response,
}

impl HttpReader {
    /// Issue a GET for `url`, failing fast on non-2xx responses.
    pub fn open(url: &str) -> std::io::Result<Self> {
        let response = build_client()?.get(url).send().map_err(io_other)?;
        if !response.status().is_success() {
            return Err(std::io::Error::other(format!(
                "stream request failed: HTTP {}",
                response.status()
            )));
        }
        Ok(Self { response })
    }

    /// Wrap an already-sent successful response as a read source.
    pub fn from_response(response: reqwest::blocking::Response) -> Self {
        Self { response }
    }
}

impl Read for HttpReader {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.response.read(buf)
    }
}

impl Seek for HttpReader {
    fn seek(&mut self, _pos: SeekFrom) -> std::io::Result<u64> {
        Err(std::io::Error::other(
            "streaming source does not support seeking",
        ))
    }
}

/// Read wrapper for ICY (Shoutcast/ICEcast) live streams. The body interleaves
/// audio with periodic metadata blocks: every `icy-metaint` bytes of audio a
/// one-byte block-length header (`len * 16` bytes of metadata) follows. This
/// reader strips those blocks while publishing any `StreamTitle='...'` it
/// finds into the shared [`IcySlot`], so the byte stream handed to the decoder
/// remains pure audio.
pub struct IcyReader {
    response: reqwest::blocking::Response,
    metaint: usize,
    /// Audio bytes still to emit before the next metadata block.
    audio_remaining: usize,
    slot: IcySlot,
    /// Single leftover byte held between `read` calls.
    stash: Option<u8>,
}

impl IcyReader {
    /// Consume a successful response under ICY metadata mode, with audio
    /// interleaved every `metaint` bytes.
    pub fn new(response: reqwest::blocking::Response, metaint: usize, slot: IcySlot) -> Self {
        Self {
            response,
            metaint,
            audio_remaining: metaint,
            slot,
            stash: None,
        }
    }

    /// Record a title against the stream's history.
    ///
    /// ICY re-sends the same `StreamTitle` on every metaint block, so an
    /// unconditional push fills the history with one track repeated a thousand
    /// times and evicts every real one before the listener scrolls. Only a
    /// change is recorded, which is also the only thing that makes a scroll of
    /// the list meaningful.
    fn push_title(slot: &IcySlot, title: String) {
        let mut titles = slot.lock().unwrap();
        if titles.back() == Some(&title) {
            return;
        }
        titles.push_back(title);
        while titles.len() > ICY_HISTORY {
            titles.pop_front();
        }
    }

    /// Pull the `StreamTitle='...'` value out of a metadata block body.
    fn capture_title(meta: &[u8]) -> Option<String> {
        let text = String::from_utf8_lossy(meta);
        let key = "StreamTitle='";
        let start = text.find(key)? + key.len();
        let title = text[start..]
            .split('\'')
            .next()
            .unwrap_or_default()
            .trim_matches('\0')
            .trim();
        (!title.is_empty()).then(|| title.to_string())
    }

    /// Read exactly `buf.len()` bytes when make them available; returns the
    /// actual count, which is short at end of stream.
    fn read_exact(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let mut got = 0;
        while got < buf.len() {
            match self.response.read(&mut buf[got..]) {
                Ok(0) => break,
                Ok(n) => got += n,
                Err(e) => return Err(e),
            }
        }
        Ok(got)
    }
}

impl Read for IcyReader {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let mut filled = 0;
        while filled < buf.len() {
            if let Some(b) = self.stash.take() {
                buf[filled] = b;
                filled += 1;
                continue;
            }
            if self.audio_remaining > 0 {
                let want = (buf.len() - filled).min(self.audio_remaining);
                let n = self.response.read(&mut buf[filled..filled + want])?;
                if n == 0 {
                    return Ok(filled);
                }
                self.audio_remaining -= n;
                filled += n;
                continue;
            }
            // Audio interval exhausted: consume the metadata block, then reset.
            let mut header = [0u8; 1];
            if self.read_exact(&mut header)? == 0 {
                return Ok(filled);
            }
            let block_len = header[0] as usize * 16;
            if block_len > 0 {
                let mut meta = vec![0u8; block_len];
                self.read_exact(&mut meta)?;
                if let Some(title) = Self::capture_title(&meta) {
                    Self::push_title(&self.slot, title);
                }
            }
            self.audio_remaining = self.metaint;
        }
        Ok(filled)
    }
}

/// Re-opens an HTTP transport from the stream start. Used by symphonia to
/// reconnect on seek; sufficient for on-demand content (the decoder then skips
/// forward to the requested offset) and ignored for live transports.
pub struct HttpReopen {
    url: String,
}

impl HttpReopen {
    pub fn new(url: impl Into<String>) -> Self {
        Self { url: url.into() }
    }
}

/// Re-opener for live (endless) streams: re-issues the GET against the same
/// URL, re-negotiating ICY metadata mode when the original stream used it.
/// Used both for symphonia-level reconnects and daemon-level restarts after
/// a server-side drop, so a dead radio connection resumes instead of
/// stopping playback.
pub struct LiveReopen {
    url: String,
    want_icy: bool,
    slot: Option<IcySlot>,
}

impl LiveReopen {
    pub fn new(url: impl Into<String>, slot: Option<IcySlot>) -> Self {
        Self {
            url: url.into(),
            want_icy: slot.is_some(),
            slot,
        }
    }
}

impl StreamingReopen for LiveReopen {
    fn try_reopen(&self) -> Option<Box<dyn Read + Send>> {
        let mut req = live_client().get(&self.url);
        if self.want_icy {
            req = req.header(ICY_META_HEADER, "1");
        }
        let resp = req.send().map_err(io_other).ok()?;
        if !resp.status().is_success() {
            return None;
        }
        match (&self.slot, resp.headers().get(ICY_META_INTERVAL)) {
            (Some(slot), Some(v)) => match v.to_str().ok()?.trim().parse::<usize>().ok() {
                Some(n) if n > 0 => {
                    Some(Box::new(IcyReader::new(resp, n, slot.clone())) as Box<dyn Read + Send>)
                }
                _ => Some(Box::new(HttpReader::from_response(resp)) as Box<dyn Read + Send>),
            },
            _ => Some(Box::new(HttpReader::from_response(resp)) as Box<dyn Read + Send>),
        }
    }
}

impl StreamingReopen for HttpReopen {
    fn try_reopen(&self) -> Option<Box<dyn Read + Send>> {
        HttpReader::open(&self.url)
            .map(|r| Box::new(r) as Box<dyn Read + Send>)
            .map_err(|e| {
                warn!("remote stream reconnect failed: {e}");
                e
            })
            .ok()
    }
}

const USER_AGENT: &str = concat!("gtm/", env!("CARGO_PKG_VERSION"));

/// Shared blocking client with sane timeouts. Requests carry a descriptive
/// User-Agent so streaming providers can identify gtm.
///
/// Built once and cloned per use. `reqwest::blocking::Client` owns a private
/// runtime, so building one per request started a thread and a TLS stack for
/// every stream open — and every reconnect — and threw them away when the
/// response head was read.
pub fn client() -> reqwest::blocking::Client {
    static CLIENT: std::sync::OnceLock<reqwest::blocking::Client> = std::sync::OnceLock::new();
    CLIENT
        .get_or_init(|| build_client().expect("reqwest client builder cannot fail"))
        .clone()
}

fn build_client() -> std::io::Result<reqwest::blocking::Client> {
    reqwest::blocking::Client::builder()
        .connect_timeout(CONNECT_TIMEOUT)
        .timeout(READ_TIMEOUT)
        .user_agent(USER_AGENT)
        .redirect(reqwest::redirect::Policy::limited(10))
        .build()
        .map_err(io_other)
}

/// Blocking client for live (endless) streams. Deliberately no total
/// `.timeout()`: reqwest's timeout covers the whole request including body
/// streaming, so applying it here would kill every station ~60s in. Connect
/// setup still fails fast via `CONNECT_TIMEOUT`. Cached for the same reason as
/// [`client`].
pub fn live_client() -> reqwest::blocking::Client {
    static CLIENT: std::sync::OnceLock<reqwest::blocking::Client> = std::sync::OnceLock::new();
    CLIENT
        .get_or_init(|| {
            reqwest::blocking::Client::builder()
                .connect_timeout(CONNECT_TIMEOUT)
                .user_agent(USER_AGENT)
                .redirect(reqwest::redirect::Policy::limited(10))
                .build()
                .expect("reqwest client builder cannot fail")
        })
        .clone()
}

fn io_other(e: impl std::fmt::Display) -> std::io::Error {
    std::io::Error::other(e.to_string())
}

const STREAM_CHUNK: usize = 64 * 1024;

#[derive(Default)]
struct GrowState {
    avail: u64,
    done: bool,
    err: Option<String>,
}

type Grow = Arc<(Mutex<GrowState>, Condvar)>;

fn new_grow() -> Grow {
    Arc::new((Mutex::new(GrowState::default()), Condvar::new()))
}

fn grow_path(cache_dir: &Path, url: &str) -> PathBuf {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(url.as_bytes());
    let key = format!("{:x}", h.finalize());
    cache_dir.join("streams").join(format!("{key}.bin"))
}

fn ensure_parent(path: &Path) -> std::io::Result<()> {
    if let Some(p) = path.parent() {
        fs::create_dir_all(p)?;
    }
    Ok(())
}

/// Blocking reader over a file that may still be downloading. Waits for more
/// bytes when it reaches the current frontier; returns EOF only once the
/// download has completed successfully.
pub struct GrowingFileReader {
    file: File,
    pos: u64,
    state: Grow,
}

impl GrowingFileReader {
    fn open(path: &Path, state: Grow) -> std::io::Result<Self> {
        Ok(Self {
            file: File::open(path)?,
            pos: 0,
            state,
        })
    }
}

impl Read for GrowingFileReader {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        loop {
            let (avail, done, err) = {
                let (lock, cv) = &*self.state;
                let mut st = lock.lock().unwrap();
                while st.avail <= self.pos && !st.done && st.err.is_none() {
                    st = cv.wait(st).unwrap();
                }
                (st.avail, st.done, st.err.clone())
            };
            if let Some(e) = err {
                return Err(std::io::Error::other(e));
            }
            if self.pos >= avail {
                if done {
                    return Ok(0);
                }
                continue;
            }
            let want = ((avail - self.pos) as usize).min(buf.len());
            let n = self.file.read(&mut buf[..want])?;
            if n == 0 {
                if done {
                    return Ok(0);
                }
                // Writer flushed metadata later than state; yield briefly.
                std::thread::sleep(Duration::from_millis(10));
                continue;
            }
            self.pos += n as u64;
            return Ok(n);
        }
    }
}

/// Re-opener for a cached/growing on-demand stream. Prefers the completed
/// cache file; falls back to the in-progress partial file.
pub struct CachedReopen {
    final_path: PathBuf,
    part_path: PathBuf,
    state: Grow,
}

impl CachedReopen {
    fn new(final_path: PathBuf, part_path: PathBuf, state: Grow) -> Self {
        Self {
            final_path,
            part_path,
            state,
        }
    }

    fn open_any(&self) -> std::io::Result<Box<dyn Read + Send>> {
        if self.final_path.is_file() {
            return Ok(Box::new(File::open(&self.final_path)?));
        }
        Ok(Box::new(GrowingFileReader::open(
            &self.part_path,
            self.state.clone(),
        )?))
    }
}

impl StreamingReopen for CachedReopen {
    fn try_reopen(&self) -> Option<Box<dyn Read + Send>> {
        self.open_any()
            .map_err(|e| {
                warn!("cached stream reopen failed: {e}");
                e
            })
            .ok()
    }
}

fn mark_done(state: &Grow) {
    let (lock, cv) = &**state;
    let mut st = lock.lock().unwrap();
    st.done = true;
    cv.notify_all();
}

fn mark_err(state: &Grow, msg: String) {
    let (lock, cv) = &**state;
    let mut st = lock.lock().unwrap();
    st.err = Some(msg);
    st.done = true;
    cv.notify_all();
}

fn downloads() -> &'static Mutex<HashMap<String, Grow>> {
    static DL: OnceLock<Mutex<HashMap<String, Grow>>> = OnceLock::new();
    DL.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Open an on-demand remote stream with progressive disk caching. If a
/// completed cache exists, reads from it directly. Otherwise downloads in
/// chunks to a partial file while serving reads from the growing file.
pub fn open_cached_stream(
    url: &str,
    cache_dir: &Path,
) -> std::io::Result<(Box<dyn Read + Send>, Box<dyn StreamingReopen>)> {
    let final_path = grow_path(cache_dir, url);
    let part_path = final_path.with_extension("bin.part");
    if final_path.is_file() {
        let file = File::open(&final_path)?;
        let reopen = Box::new(CachedReopen {
            final_path: final_path.clone(),
            part_path,
            state: new_grow(),
        }) as Box<dyn StreamingReopen>;
        return Ok((Box::new(file), reopen));
    }

    if let Some(state) = downloads().lock().unwrap().get(url).cloned() {
        let (done, err) = {
            let st = state.0.lock().unwrap();
            (st.done, st.err.clone())
        };
        if err.is_none() && part_path.is_file() && !done {
            let reader = GrowingFileReader::open(&part_path, state.clone())?;
            let reopen = Box::new(CachedReopen::new(final_path, part_path, state))
                as Box<dyn StreamingReopen>;
            return Ok((Box::new(reader), reopen));
        }
        if done && err.is_none() && final_path.is_file() {
            let file = File::open(&final_path)?;
            let reopen = Box::new(CachedReopen {
                final_path: final_path.clone(),
                part_path,
                state: new_grow(),
            }) as Box<dyn StreamingReopen>;
            return Ok((Box::new(file), reopen));
        }
    }

    ensure_parent(&final_path)?;
    let mut out = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(&part_path)?;
    let mut resp = live_client().get(url).send().map_err(io_other)?;
    if !resp.status().is_success() {
        return Err(std::io::Error::other(format!(
            "stream request failed: HTTP {}",
            resp.status()
        )));
    }

    let state = new_grow();
    downloads()
        .lock()
        .unwrap()
        .insert(url.to_string(), state.clone());
    // Seed with an initial chunk so the decoder can probe format quickly.
    let mut buf = vec![0u8; STREAM_CHUNK];
    let mut seeded = 0usize;
    while seeded < STREAM_CHUNK {
        let n = resp.read(&mut buf[seeded..]).map_err(io_other)?;
        if n == 0 {
            break;
        }
        seeded += n;
    }
    if seeded > 0 {
        out.write_all(&buf[..seeded]).map_err(io_other)?;
        out.flush().map_err(io_other)?;
        let (lock, cv) = &*state;
        let mut st = lock.lock().unwrap();
        st.avail = seeded as u64;
        cv.notify_all();
    }
    // If the whole response fit in the first chunk, finalize now.
    let small_done = seeded < STREAM_CHUNK;
    if small_done {
        out.flush().map_err(io_other)?;
        drop(out);
        fs::rename(&part_path, &final_path).map_err(io_other)?;
        mark_done(&state);
        downloads().lock().unwrap().remove(url);
        let reader = File::open(&final_path)?;
        let reopen =
            Box::new(CachedReopen::new(final_path, part_path, state)) as Box<dyn StreamingReopen>;
        return Ok((Box::new(reader), reopen));
    }

    let dl_state = state.clone();
    let dl_final = final_path.clone();
    let dl_part = part_path.clone();
    let dl_url = url.to_string();
    std::thread::spawn(move || {
        let mut out = out;
        let mut resp = resp;
        let mut buf = vec![0u8; STREAM_CHUNK];
        let res: std::io::Result<()> = (|| {
            loop {
                let n = resp.read(&mut buf).map_err(io_other)?;
                if n == 0 {
                    break;
                }
                out.write_all(&buf[..n])?;
                out.flush()?;
                let (lock, cv) = &*dl_state;
                let mut st = lock.lock().unwrap();
                st.avail += n as u64;
                cv.notify_all();
            }
            out.flush()?;
            drop(out);
            fs::rename(&dl_part, &dl_final)?;
            Ok(())
        })();
        match res {
            Ok(()) => {
                mark_done(&dl_state);
                downloads().lock().unwrap().remove(&dl_url);
            }
            Err(e) => {
                warn!(
                    "stream cache download failed for {}: {e}",
                    dl_final.display()
                );
                mark_err(&dl_state, e.to_string());
                downloads().lock().unwrap().remove(&dl_url);
            }
        }
    });

    let reader = GrowingFileReader::open(&part_path, state.clone())?;
    let reopen =
        Box::new(CachedReopen::new(final_path, part_path, state)) as Box<dyn StreamingReopen>;
    Ok((Box::new(reader), reopen))
}
