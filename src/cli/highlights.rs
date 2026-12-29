use crate::cli::output::{bold, dim, yellow};
use crate::highlights::HighlightsStore;

#[derive(Debug, Clone)]
pub struct HighlightsArgs {
    pub title: Option<String>,
    pub markdown: bool,
    pub json: bool,
}

pub fn run_highlights(args: &HighlightsArgs) -> Result<(), Box<dyn std::error::Error>> {
    let store = HighlightsStore::load();
    if store.articles.is_empty() {
        eprintln!("Error: no highlights found");
        std::process::exit(1);
    }

    let Some(title) = &args.title else {
        if args.json {
            println!("{}", serde_json::to_string_pretty(&store.articles)?);
        } else if args.markdown {
            println!("# Highlights\n");
            for (article, items) in &store.articles {
                println!("## {} ({})\n", article, items.len());
                for h in items {
                    println!("{}\n", h.markdown_quote());
                }
            }
        } else {
            for (article, items) in &store.articles {
                println!("{} {}", bold(article), dim(&format!("({})", items.len())));
            }
        }
        return Ok(());
    };

    let key = HighlightsStore::key(title);
    let matched = store.articles.get_key_value(&key).or_else(|| {
        let lowercase = key.to_lowercase();
        store
            .articles
            .iter()
            .find(|(stored_title, _)| stored_title.to_lowercase() == lowercase)
    });
    let Some((title, items)) = matched else {
        eprintln!("Error: no highlights for '{}'", title);
        std::process::exit(1);
    };
    if items.is_empty() {
        eprintln!("Error: no highlights for '{}'", title);
        std::process::exit(1);
    }

    if args.json {
        println!("{}", serde_json::to_string_pretty(items)?);
    } else if args.markdown {
        println!("# {}\n", title);
        for h in items {
            println!("{}\n", h.markdown_quote());
        }
    } else {
        println!("{}\n", bold(title));
        for h in items {
            println!("{} {}", yellow("▍"), h.text);
        }
    }
    Ok(())
}
