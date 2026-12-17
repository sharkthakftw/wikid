use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssociatedPage {
    pub title: String,
    pub exists: bool,
}

#[derive(Deserialize)]
struct Response {
    query: Option<Query>,
    error: Option<WikipediaError>,
}

#[derive(Deserialize)]
struct WikipediaError {
    info: String,
}

#[derive(Deserialize)]
struct Query {
    pages: Vec<Page>,
}

#[derive(Deserialize)]
struct Page {
    title: String,
    #[serde(default)]
    missing: bool,
    #[serde(default)]
    invalid: bool,
    associatedpage: Option<String>,
    talkid: Option<u64>,
    subjectid: Option<u64>,
}

pub fn fetch_associated_page(
    agent: &ureq::Agent,
    title: &str,
    timeout_secs: u64,
) -> Result<Option<AssociatedPage>, super::ApiError> {
    let req = agent
        .get("https://en.wikipedia.org/w/api.php")
        .query("action", "query")
        .query("prop", "info")
        .query("inprop", "associatedpage|talkid|subjectid")
        .query("titles", title)
        .query("redirects", "1")
        .query("format", "json")
        .query("formatversion", "2");
    let response: Response = super::send_request_json(req, timeout_secs)?;
    if let Some(error) = response.error {
        return Err(super::ApiError::Wikipedia(error.info));
    }
    let mut pages = response
        .query
        .ok_or_else(|| super::ApiError::Parse("missing page information".to_string()))?
        .pages;
    if pages.len() != 1 {
        return Err(super::ApiError::Parse(
            "expected information for one page".to_string(),
        ));
    }
    let page = pages.remove(0);
    if page.invalid {
        return Err(super::ApiError::Wikipedia(format!(
            "invalid page title: {}",
            page.title
        )));
    }
    if page.missing {
        return Err(super::ApiError::NotFound(page.title));
    }
    Ok(page.associatedpage.map(|title| AssociatedPage {
        title,
        exists: page.talkid.or(page.subjectid).is_some_and(|id| id > 0),
    }))
}
