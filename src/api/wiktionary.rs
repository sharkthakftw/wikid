use super::ApiError;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct WordLookup {
    pub word: String,
    pub source_url: String,
    pub languages: BTreeMap<String, Vec<DefinitionGroup>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DefinitionGroup {
    pub language: String,
    #[serde(rename = "partOfSpeech")]
    pub part_of_speech: String,
    pub definitions: Vec<Definition>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Definition {
    #[serde(rename = "definition")]
    pub html: String,
    #[serde(default, rename = "examples")]
    pub examples_html: Vec<String>,
}

impl Definition {
    pub fn text(&self) -> String {
        crate::parser::utils::strip_html_tags(&self.html)
    }
}

fn word_url(base: &str, word: &str) -> Result<url::Url, ApiError> {
    let mut url = url::Url::parse(base).map_err(|error| ApiError::Parse(error.to_string()))?;
    url.path_segments_mut()
        .map_err(|_| ApiError::Parse("invalid Wiktionary URL".to_string()))?
        .pop_if_empty()
        .push(word);
    Ok(url)
}

pub fn fetch_definitions(
    agent: &ureq::Agent,
    word: &str,
    timeout_secs: u64,
) -> Result<WordLookup, ApiError> {
    let word = word.trim();
    if word.is_empty() {
        return Err(ApiError::NotFound("enter a word to look up".to_string()));
    }
    let endpoint = word_url(
        "https://en.wiktionary.org/api/rest_v1/page/definition/",
        word,
    )?;
    let response = agent
        .get(endpoint.as_str())
        .timeout(Duration::from_secs(timeout_secs.max(1)))
        .call()
        .map_err(|error| match error {
            ureq::Error::Status(404, _) => {
                ApiError::NotFound(format!("no Wiktionary definitions for {word}"))
            }
            other => ApiError::Network(other.to_string()),
        })?;
    let mut languages: BTreeMap<String, Vec<DefinitionGroup>> = response
        .into_json()
        .map_err(|error| ApiError::Parse(error.to_string()))?;
    languages.retain(|code, groups| {
        if code != "en" {
            return false;
        }

        groups.retain_mut(|group| {
            group
                .definitions
                .retain(|definition| !definition.text().is_empty());
            !group.definitions.is_empty()
        });
        !groups.is_empty()
    });
    if languages.is_empty() {
        return Err(ApiError::NotFound(format!(
            "no Wiktionary definitions for {word}"
        )));
    }
    Ok(WordLookup {
        word: word.to_string(),
        source_url: word_url("https://en.wiktionary.org/wiki/", word)?.to_string(),
        languages,
    })
}
