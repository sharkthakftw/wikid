use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

fn respond(stream: &mut TcpStream, status: &str, message: &str) {
    let _ = stream.write_all(format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nConnection: close\r\n\r\n{message}", message.len()
    ).as_bytes());
}

fn read_target(stream: &mut TcpStream, cancelled: &AtomicBool) -> Option<String> {
    stream
        .set_read_timeout(Some(Duration::from_millis(200)))
        .ok()?;
    stream
        .set_write_timeout(Some(Duration::from_millis(200)))
        .ok()?;
    let deadline = Instant::now() + Duration::from_secs(2);
    let mut bytes = Vec::new();
    while bytes.len() < 8192 && Instant::now() < deadline && !cancelled.load(Ordering::Relaxed) {
        let mut chunk = [0; 1024];
        match stream.read(&mut chunk) {
            Ok(0) => return None,
            Ok(n) => bytes.extend_from_slice(&chunk[..n]),
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                continue;
            }
            Err(_) => return None,
        }
        if bytes.windows(4).any(|w| w == b"\r\n\r\n") {
            let request = std::str::from_utf8(&bytes).ok()?;
            let mut lines = request.split("\r\n");
            let mut parts = lines.next()?.split_whitespace();
            if parts.next()? != "GET" {
                return None;
            }
            let target = parts.next()?;
            if !matches!(parts.next()?, "HTTP/1.1" | "HTTP/1.0") || parts.next().is_some() {
                return None;
            }
            let hosts: Vec<_> = lines
                .filter_map(|line| line.split_once(':'))
                .filter(|(key, _)| key.eq_ignore_ascii_case("host"))
                .collect();
            if hosts.len() != 1 || hosts[0].1.trim() != "127.0.0.1:8008" {
                return None;
            }
            return Some(target.to_owned());
        }
    }
    None
}

pub(super) fn wait(
    listener: TcpListener,
    state: &str,
    cancelled: &AtomicBool,
    browser: &mut std::process::Child,
) -> Result<String, String> {
    let deadline = Instant::now() + Duration::from_secs(180);
    while Instant::now() < deadline {
        match browser.try_wait() {
            Ok(Some(status)) if !status.success() => return Err("browser launcher failed".into()),
            Err(_) => return Err("could not check browser launcher".into()),
            _ => {}
        }
        if cancelled.load(Ordering::Relaxed) {
            return Err("cancelled".into());
        }
        let mut stream = match listener.accept() {
            Ok((stream, _)) => stream,
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(50));
                continue;
            }
            Err(_) => return Err("could not receive browser callback".into()),
        };
        let Some(target) = read_target(&mut stream, cancelled) else {
            respond(&mut stream, "400 Bad Request", "Invalid login callback.");
            continue;
        };
        let Some(query) = target.strip_prefix("/oauth/callback?") else {
            respond(&mut stream, "404 Not Found", "Not found.");
            continue;
        };
        let params: Vec<_> = url::form_urlencoded::parse(query.as_bytes()).collect();
        let unique = |name: &str| {
            let mut values = params
                .iter()
                .filter(|(key, _)| key == name)
                .map(|(_, value)| value.as_ref());
            let value = values.next()?;
            if values.next().is_some() {
                None
            } else {
                Some(value)
            }
        };
        if unique("state") != Some(state) {
            respond(
                &mut stream,
                "400 Bad Request",
                "Login state did not match. Return to the original authorization page.",
            );
            continue;
        }
        if params.iter().any(|(key, _)| key == "error") {
            respond(
                &mut stream,
                "200 OK",
                "Authorization was declined. Return to wikid.",
            );
            return Err("authorization was declined".into());
        }
        let Some(code) = unique("code").filter(|code| !code.is_empty()) else {
            respond(
                &mut stream,
                "400 Bad Request",
                "Missing authorization code.",
            );
            continue;
        };
        respond(
            &mut stream,
            "200 OK",
            "Authorization received. Return to wikid to see the login result. You can close this tab.",
        );
        return Ok(code.to_owned());
    }
    Err("authorization timed out; run login to try again".into())
}
