pub(super) fn is_action_link(href: &str) -> bool {
    let decoded = super::utils::decode_html_entities(href);
    let href = decoded.trim();
    let absolute = if href.starts_with("//") {
        format!("https:{href}")
    } else if href.starts_with('/') {
        format!("https://en.wikipedia.org{href}")
    } else if let Some(path) = href.strip_prefix("./") {
        format!("https://en.wikipedia.org/wiki/{path}")
    } else {
        href.to_string()
    };
    let Ok(url) = url::Url::parse(&absolute) else {
        return false;
    };
    if url.host_str() != Some("en.wikipedia.org") {
        return false;
    }
    let is_action_title = |title: &str| {
        let title = title.replace('_', " ").to_ascii_lowercase();
        title == "special:watchlist/edit"
            || title == "special:watchlist/raw"
            || matches!(
                title.split('/').next().unwrap_or(""),
                "special:newsection"
                    | "special:edittopic"
                    | "special:movepage"
                    | "special:emailuser"
            )
    };
    let path = super::utils::url_decode(url.path());
    if path.strip_prefix("/wiki/").is_some_and(is_action_title) {
        return true;
    }
    url.query_pairs().any(|(key, value)| match key.as_ref() {
        "action" => matches!(
            value.as_ref(),
            "edit"
                | "submit"
                | "delete"
                | "protect"
                | "unprotect"
                | "watch"
                | "unwatch"
                | "rollback"
                | "editredlink"
                | "discussiontoolsedit"
                | "discussiontoolssubscribe"
        ),
        "veaction" => matches!(value.as_ref(), "edit" | "editsource"),
        "title" => is_action_title(&value),
        _ => false,
    })
}

fn local_page_title(href: &str) -> Option<String> {
    let href = super::utils::decode_html_entities(href);
    let absolute = if href.starts_with('/') {
        format!("https://en.wikipedia.org{href}")
    } else {
        href.trim().to_string()
    };
    let url = url::Url::parse(&absolute).ok()?;
    if url.host_str() != Some("en.wikipedia.org") {
        return None;
    }
    let title = url
        .path()
        .strip_prefix("/wiki/")
        .map(super::utils::url_decode)
        .or_else(|| {
            url.query_pairs()
                .find(|(key, _)| key == "title")
                .map(|(_, value)| value.into_owned())
        })?;
    Some(title.replace('_', " ").to_ascii_lowercase())
}

pub(super) fn signature_utility_link(href: &str) -> bool {
    local_page_title(href).is_some_and(|title| {
        title.starts_with("user talk:") || title.starts_with("special:contributions/")
    })
}

pub(super) fn is_user_page_link(href: &str) -> bool {
    local_page_title(href).is_some_and(|title| title.starts_with("user:"))
}
