use crate::saved_lists::SavedListsStore;

#[derive(Debug, Clone)]
pub struct ListsArgs {
    pub name: Option<String>,
    pub markdown: bool,
    pub json: bool,
}

pub fn run_lists(args: &ListsArgs) -> Result<(), Box<dyn std::error::Error>> {
    let Some(store) = SavedListsStore::try_load() else {
        eprintln!("Error: no saved lists found");
        std::process::exit(1);
    };

    let Some(name) = &args.name else {
        if args.json {
            println!("{}", serde_json::to_string_pretty(&store.lists)?);
        } else {
            for list in &store.lists {
                println!("{} ({})", list.name, list.articles.len());
            }
        }
        return Ok(());
    };

    let wanted = name.trim().to_lowercase();
    let Some(list) = store
        .lists
        .iter()
        .find(|l| l.name.to_lowercase() == wanted || l.id == wanted)
    else {
        eprintln!("Error: no list named '{}'", name);
        std::process::exit(1);
    };

    if args.json {
        println!("{}", serde_json::to_string_pretty(list)?);
    } else if args.markdown {
        print!("{}", list.to_markdown());
    } else {
        for title in &list.articles {
            println!("{}", title);
        }
    }
    Ok(())
}
