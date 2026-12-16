mod callback;
mod login;
mod session;

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc,
};

pub const CLIENT_ID: &str = "6735f492caa151e07315b660b0fc4111";
pub const REDIRECT_URI: &str = "http://127.0.0.1:8008/oauth/callback";

#[derive(serde::Deserialize, serde::Serialize)]
pub struct Tokens {
    pub access_token: String,
    pub token_type: String,
    pub refresh_token: Option<String>,
    pub expires_in: Option<u64>,
    #[serde(skip)]
    pub saved: bool,
}

struct PendingLogin {
    result: mpsc::Receiver<Result<Option<(Tokens, String)>, String>>,
    cancelled: Arc<AtomicBool>,
}

impl Drop for PendingLogin {
    fn drop(&mut self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }
}

#[derive(Default)]
pub struct AuthState {
    pending: Option<PendingLogin>,
    tokens: Option<Tokens>,
    username: Option<String>,
}

impl AuthState {
    pub fn start(&mut self, timeout: u64) -> Result<(), String> {
        if self.pending.is_some() {
            return Err("login already in progress; use cancel login to stop it".into());
        }
        let cancelled = Arc::new(AtomicBool::new(false));
        let worker_cancelled = Arc::clone(&cancelled);
        let (tx, result) = mpsc::channel();
        std::thread::Builder::new()
            .name("wikid-login".into())
            .spawn(move || {
                let outcome = login::run(timeout, &worker_cancelled).map(Some);
                let _ = tx.send(outcome);
            })
            .map_err(|_| "could not start login worker".to_string())?;
        self.pending = Some(PendingLogin { result, cancelled });
        Ok(())
    }

    pub fn restore(&mut self, timeout: u64) {
        if self.pending.is_some() {
            return;
        }
        let (tx, result) = mpsc::channel();
        let spawned = std::thread::Builder::new()
            .name("wikid-auth-restore".into())
            .spawn(move || {
                let outcome = session::restore(timeout);
                let _ = tx.send(outcome);
            });
        if spawned.is_ok() {
            self.pending = Some(PendingLogin {
                result,
                cancelled: Arc::new(AtomicBool::new(false)),
            });
        }
    }

    pub fn logout(&mut self) -> Result<(), String> {
        session::clear()?;
        self.pending = None;
        self.tokens = None;
        self.username = None;
        Ok(())
    }

    pub fn username(&self) -> Option<&str> {
        self.username.as_deref()
    }

    pub fn cancel(&self) -> bool {
        if let Some(pending) = &self.pending {
            pending.cancelled.store(true, Ordering::Relaxed);
            true
        } else {
            false
        }
    }

    pub fn poll(&mut self) -> Option<String> {
        let pending = self.pending.as_ref()?;
        let outcome = match pending.result.try_recv() {
            Ok(result) => result,
            Err(mpsc::TryRecvError::Empty) => return None,
            Err(mpsc::TryRecvError::Disconnected) => Err("login worker stopped".into()),
        };
        let cancelled = pending.cancelled.load(Ordering::Relaxed);
        self.pending = None;
        if cancelled {
            return Some("login cancelled".into());
        }
        Some(match outcome {
            Ok(None) => "no saved Wikimedia login".into(),
            Ok(Some((tokens, username))) => {
                let mut tokens = tokens;
                let saved = session::save(&tokens).is_ok();
                tokens.saved = saved;
                self.tokens = Some(tokens);
                self.username = Some(username.clone());
                format!(
                    "logged in as {username}{}",
                    if saved { "" } else { " (this session only)" }
                )
            }
            Err(error) => format!("login failed: {error}"),
        })
    }
}
