use super::ApiError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::time::Duration;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct WordLookup {
    pub word: String,
    pub source_url: String,
    pub languages: BTreeMap<String, Vec<DefinitionGroup>>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DefinitionGroup {
    pub language: String,
    #[serde(rename = "partOfSpeech")]
    pub part_of_speech: String,
    pub definitions: Vec<Definition>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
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

pub fn fetch_cached_definitions(
    agent: &ureq::Agent,
    word: &str,
    timeout_secs: u64,
    offline_cache: bool,
    lifetime_hours: u64,
) -> Result<WordLookup, ApiError> {
    let word = word.trim().to_lowercase();
    let path = crate::paths::cache_dir()
        .join("definitions")
        .join(format!("{:016x}.json", crate::cache::fnv1a_hash(&word)));
    if offline_cache {
        let fresh = lifetime_hours == 0
            || std::fs::metadata(&path)
                .and_then(|metadata| metadata.modified())
                .ok()
                .and_then(|modified| modified.elapsed().ok())
                .is_some_and(|age| age <= Duration::from_secs(lifetime_hours.saturating_mul(3600)));
        if fresh
            && let Some(mut cached) = crate::persistence::read_json::<WordLookup>(&path)
            && cached.word == word
            && cached.languages.len() == 1
            && cached.languages.get("en").is_some_and(|groups| {
                !groups.is_empty()
                    && groups.iter().all(|group| {
                        !group.definitions.is_empty()
                            && group
                                .definitions
                                .iter()
                                .all(|definition| !definition.text().is_empty())
                    })
            })
        {
            cached.source_url = word_url("https://en.wiktionary.org/wiki/", &word)?.to_string();
            return Ok(cached);
        }
    }
    let lookup = fetch_definitions(agent, &word, timeout_secs)?;
    if offline_cache {
        crate::persistence::write_json(&path, &lookup);
    }
    Ok(lookup)
}
