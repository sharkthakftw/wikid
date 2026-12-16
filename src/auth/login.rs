use super::{CLIENT_ID, REDIRECT_URI, Tokens, callback};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use ring::rand::{SecureRandom, SystemRandom};
use std::io::Read;
use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

fn random_secret() -> Result<String, String> {
    let mut bytes = [0; 32];
    SystemRandom::new()
        .fill(&mut bytes)
        .map_err(|_| "secure random generation failed".to_string())?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

fn open_browser(url: &str) -> Result<Child, String> {
    let mut command = if cfg!(target_os = "macos") {
        Command::new("open")
    } else if cfg!(target_os = "windows") {
        let mut command = Command::new("rundll32.exe");
        command.arg("url.dll,FileProtocolHandler");
        command
    } else {
        Command::new("xdg-open")
    };
    command
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "could not open the browser".to_string())
}

pub(super) fn run(timeout: u64, cancelled: &AtomicBool) -> Result<(Tokens, String), String> {
    let listener = TcpListener::bind("127.0.0.1:8008").map_err(|_| {
        "could not listen on 127.0.0.1:8008; check whether the port is occupied".to_string()
    })?;
    listener
        .set_nonblocking(true)
        .map_err(|_| "could not configure login listener".to_string())?;
    let verifier = random_secret()?;
    let state = random_secret()?;
    let challenge = URL_SAFE_NO_PAD
        .encode(ring::digest::digest(&ring::digest::SHA256, verifier.as_bytes()).as_ref());
    let mut authorization =
        url::Url::parse("https://meta.wikimedia.org/w/rest.php/oauth2/authorize")
            .map_err(|_| "invalid authorization endpoint".to_string())?;
    authorization.query_pairs_mut().extend_pairs([
        ("response_type", "code"),
        ("client_id", CLIENT_ID),
        ("redirect_uri", REDIRECT_URI),
        ("state", state.as_str()),
        ("code_challenge", challenge.as_str()),
        ("code_challenge_method", "S256"),
    ]);
    let mut browser = open_browser(authorization.as_str())?;
    let result = callback::wait(listener, &state, cancelled, &mut browser);
    let _ = std::thread::Builder::new()
        .name("wikid-browser".into())
        .spawn(move || {
            let _ = browser.wait();
        });
    let code = result?;
    if cancelled.load(Ordering::Relaxed) {
        return Err("cancelled".into());
    }
    let agent = ureq::builder()
        .user_agent(concat!("wikid/", env!("CARGO_PKG_VERSION")))
        .redirects(0)
        .build();
    let response = agent.post("https://meta.wikimedia.org/w/rest.php/oauth2/access_token")
        .timeout(Duration::from_secs(timeout.clamp(1, 60)))
        .send_form(&[
            ("grant_type", "authorization_code"), ("client_id", CLIENT_ID), ("redirect_uri", REDIRECT_URI),
            ("code", &code), ("code_verifier", &verifier), ("code_challenge_method", "S256"),
        ]).map_err(|error| match error {
            ureq::Error::Status(status, _) => format!("token exchange rejected (HTTP {status}); check the public-client registration and callback URL"),
            _ => "token exchange could not reach Wikimedia".into(),
        })?;
    if response.status() != 200 {
        return Err("unexpected token response status".into());
    }
    let tokens: Tokens = serde_json::from_reader(response.into_reader().take(65536))
        .map_err(|_| "invalid token response".to_string())?;
    if tokens.access_token.is_empty() || !tokens.token_type.eq_ignore_ascii_case("bearer") {
        return Err("invalid access token response".into());
    }
    let profile_response = agent
        .get("https://meta.wikimedia.org/w/rest.php/oauth2/resource/profile")
        .timeout(Duration::from_secs(timeout.clamp(1, 60)))
        .set("Authorization", &format!("Bearer {}", tokens.access_token))
        .call()
        .map_err(|_| "login succeeded, but Wikimedia profile lookup failed".to_string())?;
    let profile: serde_json::Value =
        serde_json::from_reader(profile_response.into_reader().take(65536))
            .map_err(|_| "Wikimedia returned an invalid profile".to_string())?;
    let username = profile
        .get("username")
        .and_then(serde_json::Value::as_str)
        .filter(|username| !username.trim().is_empty())
        .ok_or_else(|| "Wikimedia profile did not include a username".to_string())?
        .to_owned();
    Ok((tokens, username))
}
