use std::path::PathBuf;
use std::sync::mpsc;

#[derive(Debug, Clone, PartialEq)]
pub enum WikiTarget {
    Article(String),
    Search(String),
}

impl WikiTarget {
    // what goes over the socket
    pub fn to_wire(&self) -> String {
        match self {
            WikiTarget::Article(t) => t.clone(),
            WikiTarget::Search(q) => format!("search\t{}", q),
        }
    }

    pub fn from_wire(line: &str) -> WikiTarget {
        match line.strip_prefix("search\t") {
            Some(q) => WikiTarget::Search(q.to_string()),
            None => WikiTarget::Article(line.to_string()),
        }
    }
}

pub fn parse_wiki_target(input: &str) -> Option<WikiTarget> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }

    let without_scheme = trimmed
        .strip_prefix("wikid://")
        .or_else(|| trimmed.strip_prefix("wikid:"))
        .unwrap_or(trimmed)
        .trim();

    if without_scheme.is_empty() {
        return None;
    }

    if let Some(idx) = without_scheme.find("wikipedia.org/wiki/") {
        let rest = &without_scheme[idx + "wikipedia.org/wiki/".len()..];
        let (path, query) = rest.split_once('?').unwrap_or((rest, ""));
        let raw = path.split('#').next().unwrap_or(path);
        let title = crate::parser::utils::url_decode(raw)
            .replace('_', " ")
            .trim()
            .to_string();

        if title.eq_ignore_ascii_case("Special:Search") {
            return search_param(query);
        }
        if title.to_ascii_lowercase().starts_with("special:") {
            return None;
        }
        return (!title.is_empty()).then(|| WikiTarget::Article(with_fragment(title, rest)));
    }

    if let Some(idx) = without_scheme.find("wikipedia.org/w/index.php") {
        let query = &without_scheme[idx + "wikipedia.org/w/index.php".len()..];
        if let Some(t) = search_param(query.trim_start_matches('?')) {
            return Some(t);
        }
        if let Some(t_idx) = query.find("title=") {
            let rest = &query[t_idx + "title=".len()..];
            let raw = rest.split(['&', '#']).next().unwrap_or(rest);
            let decoded = crate::parser::utils::url_decode(raw).replace('_', " ");
            let cleaned = decoded.trim().to_string();
            return (!cleaned.is_empty())
                .then(|| WikiTarget::Article(with_fragment(cleaned, query)));
        }
        return None;
    }

    if without_scheme.starts_with("http://") || without_scheme.starts_with("https://") {
        return None;
    }

    let decoded = crate::parser::utils::url_decode(without_scheme).replace('_', " ");
    let cleaned = decoded.trim().to_string();
    (!cleaned.is_empty()).then_some(WikiTarget::Article(cleaned))
}

fn with_fragment(title: String, url: &str) -> String {
    match url.split_once('#') {
        Some((_, fragment)) => format!(
            "{title}#{}",
            crate::parser::utils::url_decode(&fragment.replace('+', "%2B"))
        ),
        None => title,
    }
}

fn search_param(query: &str) -> Option<WikiTarget> {
    let query = query.split('#').next().unwrap_or(query);
    let value = query
        .split('&')
        .find_map(|pair| pair.strip_prefix("search="))?;
    let q = crate::parser::utils::url_decode(&value.replace('+', " ")).replace('_', " ");
    let q = q.trim().to_string();
    (!q.is_empty()).then_some(WikiTarget::Search(q))
}

pub fn socket_path() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(crate::paths::cache_dir)
        .join("wikid.sock")
}

#[cfg(unix)]
pub struct IpcGuard {
    path: PathBuf,
}

#[cfg(unix)]
impl Drop for IpcGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

#[cfg(not(unix))]
pub struct IpcGuard;

#[cfg(unix)]
pub fn try_send(title: &str) -> bool {
    use std::io::Write;
    use std::os::unix::net::UnixStream;

    let path = socket_path();
    let Ok(mut stream) = UnixStream::connect(&path) else {
        return false;
    };
    stream.write_all(format!("{}\n", title).as_bytes()).is_ok() && stream.flush().is_ok()
}

#[cfg(not(unix))]
pub fn try_send(_title: &str) -> bool {
    false
}

#[cfg(unix)]
pub fn start_listener() -> Option<(mpsc::Receiver<String>, IpcGuard)> {
    use std::io::{BufRead, BufReader};
    use std::os::unix::net::{UnixListener, UnixStream};

    let path = socket_path();
    if UnixStream::connect(&path).is_ok() {
        return None;
    }
    let _ = std::fs::remove_file(&path);
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }

    let listener = UnixListener::bind(&path).ok()?;
    let (tx, rx) = mpsc::channel();

    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let reader = BufReader::new(stream);
            for line in reader.lines().map_while(Result::ok) {
                let title = line.trim();
                if !title.is_empty() && tx.send(title.to_string()).is_err() {
                    return;
                }
            }
        }
    });

    Some((rx, IpcGuard { path }))
}

#[cfg(not(unix))]
pub fn start_listener() -> Option<(mpsc::Receiver<String>, IpcGuard)> {
    None
}
