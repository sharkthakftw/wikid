pub mod category;
pub mod completions;
pub mod highlights;
pub mod lists;
pub mod output;
pub mod random;
pub mod search;
pub mod summary;

use crate::{cli::highlights::HighlightsArgs, config::Config};
use category::CategoryArgs;
use lists::ListsArgs;
use random::RandomArgs;
use search::SearchArgs;
use summary::SummaryArgs;

pub enum CliCommand {
    Search(SearchArgs),
    Random(RandomArgs),
    Summary(SummaryArgs),
    Category(CategoryArgs),
    Lists(ListsArgs),
    Highlights(HighlightsArgs),
    Completions(String),
    Help,
    Version,
    Path,
}

pub fn client() -> (ureq::Agent, crate::config::Config) {
    let config = crate::config::Config::load();
    (crate::api::default_agent(), config)
}

fn has_flag(args: &[String], long: &str, short: &str) -> bool {
    args.iter().any(|a| a == long || a == short)
}

fn parse_title_args(command: &str, args: &[String]) -> (String, bool) {
    let mut words = Vec::new();
    let mut json = false;
    for arg in args {
        match arg.as_str() {
            "--json" | "-j" => json = true,
            word => words.push(word),
        }
    }
    if words.is_empty() {
        eprintln!("Error: '{command}' requires an article title");
        eprintln!("Usage: wikid {command} [OPTIONS] <title>");
        std::process::exit(1);
    }
    (words.join(" "), json)
}

pub fn parse_args(args: &[String]) -> Option<CliCommand> {
    if args.is_empty() {
        return None;
    }

    let first = args[0].as_str();

    match first {
        "help" | "--help" | "-h" => Some(CliCommand::Help),
        "version" | "--version" | "-v" => Some(CliCommand::Version),
        "path" => Some(CliCommand::Path),
        "completions" => {
            let shell = args.get(1).map(|s| s.as_str()).unwrap_or("fish");
            Some(CliCommand::Completions(shell.to_string()))
        }
        "random" => {
            let json = has_flag(&args[1..], "--json", "-j");
            let full = has_flag(&args[1..], "--full", "-f");
            Some(CliCommand::Random(RandomArgs { json, full }))
        }
        "summary" => {
            let (title, json) = parse_title_args(first, &args[1..]);
            Some(CliCommand::Summary(SummaryArgs { title, json }))
        }
        "category" => {
            let (title, json) = parse_title_args(first, &args[1..]);
            Some(CliCommand::Category(CategoryArgs { title, json }))
        }
        "search" => {
            let mut query_words = Vec::new();
            let mut limit = 10usize;
            let mut json = false;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--json" | "-j" => {
                        json = true;
                    }
                    "--limit" | "-l" => {
                        if i + 1 < args.len()
                            && let Ok(l) = args[i + 1].parse::<usize>()
                        {
                            limit = l;
                            i += 1;
                        }
                    }
                    other => {
                        query_words.push(other.to_string());
                    }
                }
                i += 1;
            }
            if query_words.is_empty() {
                eprintln!("Error: 'search' requires a search query");
                eprintln!("Usage: wikid search [OPTIONS] <query>");
                std::process::exit(1);
            }
            Some(CliCommand::Search(SearchArgs {
                query: query_words.join(" "),
                limit,
                json,
            }))
        }
        "lists" => {
            let mut name_words = Vec::new();
            let mut markdown = false;
            let mut json = false;
            for a in &args[1..] {
                match a.as_str() {
                    "--markdown" | "-m" => markdown = true,
                    "--json" | "-j" => json = true,
                    other => name_words.push(other.to_string()),
                }
            }
            Some(CliCommand::Lists(ListsArgs {
                name: (!name_words.is_empty()).then(|| name_words.join(" ")),
                markdown,
                json,
            }))
        }
        "highlights" => {
            let mut title_words = Vec::new();
            let mut markdown = false;
            let mut json = false;
            for a in &args[1..] {
                match a.as_str() {
                    "--markdown" | "-m" => markdown = true,
                    "--json" | "-j" => json = true,
                    other => title_words.push(other.to_string()),
                }
            }
            Some(CliCommand::Highlights(HighlightsArgs {
                title: (!title_words.is_empty()).then(|| title_words.join(" ")),
                markdown,
                json,
            }))
        }
        _ => None,
    }
}

pub fn run(cmd: CliCommand) -> Result<(), Box<dyn std::error::Error>> {
    match cmd {
        CliCommand::Search(args) => search::run_search(&args),
        CliCommand::Random(args) => random::run_random(&args),
        CliCommand::Summary(args) => summary::run_summary(&args),
        CliCommand::Category(args) => category::run_category(&args),
        CliCommand::Lists(args) => lists::run_lists(&args),
        CliCommand::Highlights(args) => highlights::run_highlights(&args),
        CliCommand::Completions(shell) => completions::run_completions(&shell),
        CliCommand::Help => {
            print_help();
            Ok(())
        }
        CliCommand::Version => {
            println!("wikid {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        CliCommand::Path => {
            println!("config path: {}", Config::config_path().display());
            Ok(())
        }
    }
}

fn print_help() {
    println!("wikid - a feature-rich terminal wikipedia client");
    println!();
    println!("USAGE:");
    println!("    wikid [OPTIONS] [URL|TITLE]");
    println!("    wikid [COMMAND] [OPTIONS]");
    println!();
    println!("OPTIONS:");
    println!("    -r, --random        open the tui with a random article");
    println!("    --ipc               send url/title to running instance and exit");
    println!("    -h, --help          print help information");
    println!("    -v, --version       print version");
    println!();
    println!("COMMANDS:");
    println!("    search <query>      search wikipedia articles");
    println!("    summary <title>     fetch and print an article summary");
    println!("    category <title>    fetch article categories");
    println!("    random              fetch and print a random article summary");
    println!("    lists [name]        print saved lists, or the articles in one list");
    println!("    highlights [title]  print highlighted articles, or highlights in one article");
    println!("    completions <shell> generate shell completions (fish)");
    println!("    help                print help information");
    println!("    version             print version");
    println!("    path                print config path");
    println!();
    println!("SEARCH OPTIONS:");
    println!("    -l, --limit <n>     maximum number of results (default: 10)");
    println!("    -j, --json          output results as json");
    println!();
    println!("SUMMARY OPTIONS:");
    println!("    -j, --json          output results as json");
    println!();
    println!("CATEGORY OPTIONS:");
    println!("    -j, --json          output results as json");
    println!();
    println!("RANDOM OPTIONS:");
    println!("    -f, --full          fetch and print the full article");
    println!("    -j, --json          output results as json");
    println!();
    println!("LISTS OPTIONS:");
    println!("    -m, --markdown      print the list as markdown");
    println!("    -j, --json          output as json");
    println!();
    println!("HIGHLIGHTS OPTIONS:");
    println!("    -m, --markdown      print highlights as markdown");
    println!("    -j, --json          output as json");
}
