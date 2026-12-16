use super::{CLIENT_ID, Tokens};
use std::io::Read;
use std::time::Duration;

const SERVICE: &str = "wikid";
const ACCOUNT: &str = "wikimedia-oauth-refresh-token";

fn entry() -> Result<keyring::Entry, String> {
    keyring::Entry::new(SERVICE, ACCOUNT)
        .map_err(|_| "could not access the system credential store".to_string())
}

pub(super) fn save(tokens: &Tokens) -> Result<(), String> {
    let refresh = tokens.refresh_token.as_deref().ok_or_else(|| {
        "Wikimedia did not issue a refresh token; login is only for this session".to_string()
    })?;
    entry()?
        .set_password(refresh)
        .map_err(|_| "could not save refresh token to the system credential store".to_string())
}

pub fn clear() -> Result<(), String> {
    match entry()?.delete_credential() {
        Ok(()) => Ok(()),
        Err(keyring::Error::NoEntry) => Ok(()),
        Err(_) => Err("could not remove credentials from the system credential store".into()),
    }
}

pub(super) fn restore(timeout: u64) -> Result<Option<(Tokens, String)>, String> {
    let refresh = match entry()?.get_password() {
        Ok(refresh) => refresh,
        Err(keyring::Error::NoEntry) => return Ok(None),
        Err(_) => return Err("could not read credentials from the system credential store".into()),
    };
    let agent = ureq::builder()
        .user_agent(concat!("wikid/", env!("CARGO_PKG_VERSION")))
        .redirects(0)
        .build();
    let response = agent
        .post("https://meta.wikimedia.org/w/rest.php/oauth2/access_token")
        .timeout(Duration::from_secs(timeout.clamp(1, 60)))
        .send_form(&[
            ("grant_type", "refresh_token"),
            ("client_id", CLIENT_ID),
            ("refresh_token", &refresh),
        ])
        .map_err(|_| "could not refresh Wikimedia login".to_string())?;
    let tokens: Tokens = serde_json::from_reader(response.into_reader().take(65536))
        .map_err(|_| "invalid token refresh response".to_string())?;
    if tokens.access_token.is_empty() || !tokens.token_type.eq_ignore_ascii_case("bearer") {
        return Err("invalid token refresh response".into());
    }
    let profile_response = agent
        .get("https://meta.wikimedia.org/w/rest.php/oauth2/resource/profile")
        .timeout(Duration::from_secs(timeout.clamp(1, 60)))
        .set("Authorization", &format!("Bearer {}", tokens.access_token))
        .call()
        .map_err(|_| "could not fetch Wikimedia profile".to_string())?;
    let profile: serde_json::Value =
        serde_json::from_reader(profile_response.into_reader().take(65536))
            .map_err(|_| "invalid Wikimedia profile response".to_string())?;
    let username = profile
        .get("username")
        .and_then(serde_json::Value::as_str)
        .filter(|name| !name.trim().is_empty())
        .ok_or_else(|| "Wikimedia profile did not include a username".to_string())?
        .to_owned();
    if tokens.refresh_token.is_some() {
        save(&tokens)?;
    }
    Ok(Some((tokens, username)))
}
