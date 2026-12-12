use base64::Engine as _;
use sha2::{Digest, Sha256};
use std::io::Write;

fn valid_token(token: &str) -> bool {
    (22..=64).contains(&token.len())
        && token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn write_seq(seq: &str) {
    if let Ok(mut tty) = std::fs::OpenOptions::new().write(true).open("/dev/tty") {
        let _ = tty.write_all(seq.as_bytes());
        let _ = tty.flush();
    } else {
        let mut out = std::io::stdout().lock();
        let _ = out.write_all(seq.as_bytes());
        let _ = out.flush();
    }
}

fn mac_hex(body: &str, token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(body.as_bytes());
    hasher.update(b":");
    hasher.update(token.as_bytes());
    format!("{:x}", hasher.finalize())
}

/// Report a resume command to the terminal via OSC 7577 (Program Resume
/// Protocol). This is a hint only; terminals decide whether to honor it.
pub fn report() {
    let Ok(token) = std::env::var("OSC7577_TOKEN") else {
        return;
    };
    if !valid_token(&token) {
        return;
    }
    let pid = std::process::id();
    let time = now_secs();
    let mut argv: Vec<String> = std::env::args().collect();
    if argv.is_empty() {
        return;
    }
    if let Ok(exe) = std::env::current_exe() {
        argv[0] = exe.to_string_lossy().into_owned();
    }
    let argv_enc = argv
        .iter()
        .map(|a| base64::engine::general_purpose::STANDARD.encode(a.as_bytes()))
        .collect::<Vec<_>>()
        .join(",");

    let mut body = format!("pid={pid}:time={time}:argv={argv_enc}");
    if let Ok(cwd) = std::env::current_dir() {
        let cwd = cwd.to_string_lossy();
        if cwd.starts_with('/') {
            let cwd_enc = base64::engine::general_purpose::STANDARD.encode(cwd.as_bytes());
            body.push_str(":cwd=");
            body.push_str(&cwd_enc);
        }
    }
    let mac = mac_hex(&body, &token);
    let seq = format!("\x1b]7577;{body}:mac={mac}\x1b\\");
    write_seq(&seq);
}

/// Clear any previously reported resume command for this process.
pub fn clear() {
    let Ok(token) = std::env::var("OSC7577_TOKEN") else {
        return;
    };
    if !valid_token(&token) {
        return;
    }
    let pid = std::process::id();
    let time = now_secs();
    let body = format!("pid={pid}:time={time}:clear=1");
    let mac = mac_hex(&body, &token);
    let seq = format!("\x1b]7577;{body}:mac={mac}\x1b\\");
    write_seq(&seq);
}
