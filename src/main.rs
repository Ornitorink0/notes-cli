use std::env;

use anyhow::Result;
use clap::{Parser, Subcommand};
use colored::Colorize;
use dialoguer::{Confirm, Select, theme::ColorfulTheme};
use dotenv::dotenv;

mod db;
mod interactive;
mod term;
mod utils;

use crate::db::{
    add_document, create_client, create_collection, create_embedding_model, remove_document_by_id,
    search_documents,
};
use crate::interactive::run_interactive_mode;
use crate::term::{error, info, success, warning};
use crate::utils::{
    format_table_row, get_payload_i64, get_point_id, print_table_header, truncate_content,
    truncate_id,
};

#[derive(Parser)]
#[command(name = "notes")]
#[command(author = "Ornitorink0")]
#[command(version = "0.1.0")]
#[command(about = "A CLI for managing notes with semantic search", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Add a new note
    Add {
        /// Title of the note
        #[arg(short, long)]
        title: String,

        /// Content of the note (if omitted, opens editor)
        #[arg(short = 'C', long)]
        content: Option<String>,

        /// Category of the note (optional)
        #[arg(short = 'c', long, default_value = "general")]
        category: String,
    },

    /// Create a new note using an editor
    New {
        /// Title of the note
        #[arg(short, long)]
        title: String,

        /// Category of the note (optional)
        #[arg(short = 'c', long, default_value = "general")]
        category: String,
    },

    /// Search notes by query
    Search {
        /// Search query (multiple words allowed)
        #[arg(trailing_var_arg = true, num_args = 1..)]
        query: Vec<String>,

        /// Maximum number of results
        #[arg(short, long, default_value = "5")]
        limit: usize,
    },

    /// Delete a note interactively
    Delete {
        /// Search query to find the note (optional, lists all if empty)
        #[arg(trailing_var_arg = true, num_args = 0..)]
        query: Vec<String>,
    },

    /// Edit an existing note
    Edit {
        /// Search query to find the note
        #[arg(trailing_var_arg = true, num_args = 1..)]
        query: Vec<String>,
    },

    /// List all notes (shows top results)
    List {
        /// Maximum number of notes to show
        #[arg(short, long, default_value = "10")]
        limit: usize,
    },

    /// Initialize the collection (run once)
    Init,

    /// Interactive mode - browse, search, edit, delete notes
    Interactive,
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenv().ok();
    let collection_name = env::var("COLLECTION_NAME").expect("Set COLLECTION_NAME env variable");

    let cli = Cli::parse();
    let client = create_client()?;

    match cli.command {
        Commands::Init => {
            info("Initializing collection...");
            match create_collection(&client, &collection_name).await {
                Ok(_) => success(&format!(
                    "Collection '{}' created successfully!",
                    collection_name
                )),
                Err(e) => {
                    if e.to_string().contains("already exists") {
                        warning(&format!("Collection '{}' already exists", collection_name));
                    } else {
                        error(&format!("Failed to create collection: {}", e));
                        return Err(e);
                    }
                }
            }
        }

        Commands::Add {
            title,
            content,
            category,
        } => {
            let final_content = match content {
                Some(c) => c,
                None => {
                    info("Opening editor for content...");
                    let template =
                        format!("# {}\n\n<!-- Write your note content below -->\n\n", title);
                    match edit::edit(&template) {
                        Ok(edited) => {
                            let cleaned: String = edited
                                .lines()
                                .filter(|line| !line.starts_with('#') && !line.starts_with("<!--"))
                                .collect::<Vec<_>>()
                                .join("\n")
                                .trim()
                                .to_string();
                            if cleaned.is_empty() {
                                warning("Empty content, note not created.");
                                return Ok(());
                            }
                            cleaned
                        }
                        Err(e) => {
                            error(&format!("Failed to open editor: {}", e));
                            return Ok(());
                        }
                    }
                }
            };

            info("Adding note...");
            let model = create_embedding_model()?;

            let doc_id = add_document(
                &client,
                &collection_name,
                &model,
                title.clone(),
                final_content.clone(),
                category.clone(),
            )
            .await?;

            success(&format!(
                "Note added!\n  {} {}\n  {} {}\n  {} {}\n  {} {}",
                "ID:".bright_cyan(),
                doc_id.to_string().bright_white(),
                "Title:".bright_cyan(),
                title.bright_white(),
                "Category:".bright_cyan(),
                category.bright_white(),
                "Content:".bright_cyan(),
                final_content.bright_white()
            ));
        }

        Commands::New { title, category } => {
            info("Opening editor for new note...");
            let template = format!("# {}\n\n<!-- Write your note content below -->\n\n", title);

            let content = match edit::edit(&template) {
                Ok(edited) => {
                    let cleaned: String = edited
                        .lines()
                        .filter(|line| !line.starts_with('#') && !line.starts_with("<!--"))
                        .collect::<Vec<_>>()
                        .join("\n")
                        .trim()
                        .to_string();
                    if cleaned.is_empty() {
                        warning("Empty content, note not created.");
                        return Ok(());
                    }
                    cleaned
                }
                Err(e) => {
                    error(&format!("Failed to open editor: {}", e));
                    return Ok(());
                }
            };

            let model = create_embedding_model()?;

            let doc_id = add_document(
                &client,
                &collection_name,
                &model,
                title.clone(),
                content.clone(),
                category.clone(),
            )
            .await?;

            success(&format!(
                "Note created!\n  {} {}\n  {} {}\n  {} {}\n  {} {}",
                "ID:".bright_cyan(),
                doc_id.to_string().bright_white(),
                "Title:".bright_cyan(),
                title.bright_white(),
                "Category:".bright_cyan(),
                category.bright_white(),
                "Content:".bright_cyan(),
                content.bright_white()
            ));
        }

        Commands::Search { query, limit } => {
            let query_str = query.join(" ");
            info(&format!("Searching for '{}'...", query_str.bright_yellow()));
            let model = create_embedding_model()?;
            let query_embedding = model.embed(vec![query_str.clone()], None)?;

            let res =
                search_documents(&client, &collection_name, &query_embedding[0], limit).await?;

            if res.result.is_empty() {
                warning("No results found.");
                return Ok(());
            }

            print_table_header();
            for point in res.result.iter() {
                let payload = &point.payload;
                let title = payload
                    .get("title")
                    .and_then(|v| v.as_str())
                    .map(|s| &**s)
                    .unwrap_or("?");
                let content = payload
                    .get("content")
                    .and_then(|v| v.as_str())
                    .map(|s| &**s)
                    .unwrap_or("?");
                let category = payload
                    .get("category")
                    .and_then(|v| v.as_str())
                    .map(|s| &**s)
                    .unwrap_or("?");
                let created_at = get_payload_i64(payload, "created_at");
                let updated_at = get_payload_i64(payload, "updated_at");

                println!(
                    "{}",
                    format_table_row(title, category, content, created_at, updated_at)
                );
            }
            println!();
        }

        Commands::Delete { query } => {
            let theme = ColorfulTheme::default();
            let model = create_embedding_model()?;

            let query_str = if query.is_empty() {
                "note document".to_string()
            } else {
                query.join(" ")
            };

            info(&format!(
                "Searching for '{}' to delete...",
                query_str.bright_yellow()
            ));
            let query_embedding = model.embed(vec![query_str.clone()], None)?;
            let res = search_documents(&client, &collection_name, &query_embedding[0], 10).await?;

            if res.result.is_empty() {
                warning("No notes found.");
                return Ok(());
            }

            // Show table view
            print_table_header();
            for point in res.result.iter() {
                let payload = &point.payload;
                let title = payload
                    .get("title")
                    .and_then(|v| v.as_str())
                    .map(|s| &**s)
                    .unwrap_or("?");
                let content = payload
                    .get("content")
                    .and_then(|v| v.as_str())
                    .map(|s| &**s)
                    .unwrap_or("?");
                let category = payload
                    .get("category")
                    .and_then(|v| v.as_str())
                    .map(|s| &**s)
                    .unwrap_or("?");
                let created_at = get_payload_i64(payload, "created_at");
                let updated_at = get_payload_i64(payload, "updated_at");

                println!(
                    "{}",
                    format_table_row(title, category, content, created_at, updated_at)
                );
            }
            println!();

            let items: Vec<String> = res
                .result
                .iter()
                .map(|point| {
                    let payload = &point.payload;
                    let title = payload
                        .get("title")
                        .and_then(|v| v.as_str())
                        .map(|s| &**s)
                        .unwrap_or("?");
                    let category = payload
                        .get("category")
                        .and_then(|v| v.as_str())
                        .map(|s| &**s)
                        .unwrap_or("?");
                    let content = payload
                        .get("content")
                        .and_then(|v| v.as_str())
                        .map(|s| &**s)
                        .unwrap_or("?");
                    let id = get_point_id(point).unwrap_or_else(|| "?".to_string());
                    format!(
                        "{} ({}) [{}] - {}",
                        title,
                        category,
                        truncate_id(&id),
                        truncate_content(content, 30)
                    )
                })
                .collect();

            let selection = Select::with_theme(&theme)
                .with_prompt("Select note to delete (↑↓ to navigate, Enter to select)")
                .items(&items)
                .default(0)
                .interact_opt()?;

            if let Some(idx) = selection {
                let point = &res.result[idx];
                let payload = &point.payload;
                let title = payload
                    .get("title")
                    .and_then(|v| v.as_str())
                    .map(|s| &**s)
                    .unwrap_or("?");

                let point_id = match get_point_id(point) {
                    Some(id) => id,
                    None => {
                        error("Note has no valid ID, cannot delete");
                        return Ok(());
                    }
                };

                let confirm = Confirm::with_theme(&theme)
                    .with_prompt(format!("Are you sure you want to delete '{}'?", title))
                    .default(false)
                    .interact()?;

                if confirm {
                    remove_document_by_id(&client, &collection_name, &point_id).await?;
                    success(&format!("Deleted note '{}'", title));
                } else {
                    info("Deletion cancelled.");
                }
            } else {
                info("Deletion cancelled.");
            }
        }

        Commands::Edit { query } => {
            let model = create_embedding_model()?;
            let theme = ColorfulTheme::default();
            let query_str = query.join(" ");

            info(&format!("Searching for '{}'...", query_str.bright_yellow()));
            let query_embedding = model.embed(vec![query_str.clone()], None)?;
            let res = search_documents(&client, &collection_name, &query_embedding[0], 10).await?;

            if res.result.is_empty() {
                warning(&format!("No notes found matching '{}'", query_str));
                return Ok(());
            }

            // Show table view
            print_table_header();
            for point in res.result.iter() {
                let payload = &point.payload;
                let title = payload
                    .get("title")
                    .and_then(|v| v.as_str())
                    .map(|s| &**s)
                    .unwrap_or("?");
                let content = payload
                    .get("content")
                    .and_then(|v| v.as_str())
                    .map(|s| &**s)
                    .unwrap_or("?");
                let category = payload
                    .get("category")
                    .and_then(|v| v.as_str())
                    .map(|s| &**s)
                    .unwrap_or("?");
                let created_at = get_payload_i64(payload, "created_at");
                let updated_at = get_payload_i64(payload, "updated_at");

                println!(
                    "{}",
                    format_table_row(title, category, content, created_at, updated_at)
                );
            }
            println!();

            let items: Vec<String> = res
                .result
                .iter()
                .map(|point| {
                    let payload = &point.payload;
                    let title = payload
                        .get("title")
                        .and_then(|v| v.as_str())
                        .map(|s| &**s)
                        .unwrap_or("?");
                    let category = payload
                        .get("category")
                        .and_then(|v| v.as_str())
                        .map(|s| &**s)
                        .unwrap_or("?");
                    let content = payload
                        .get("content")
                        .and_then(|v| v.as_str())
                        .map(|s| &**s)
                        .unwrap_or("?");
                    let score = point.score * 100.0;
                    format!(
                        "{} ({}) - {:.0}% - {}",
                        title,
                        category,
                        score,
                        truncate_content(content, 40)
                    )
                })
                .collect();

            let selection = Select::with_theme(&theme)
                .with_prompt(&format!(
                    "Select a note to edit (found {} matches)",
                    res.result.len()
                ))
                .items(&items)
                .default(0)
                .interact_opt()?;

            if let Some(idx) = selection {
                let point = &res.result[idx];
                let payload = &point.payload;
                let old_point_id = get_point_id(point);
                let old_title = payload
                    .get("title")
                    .and_then(|v| v.as_str())
                    .map(|s| &**s)
                    .unwrap_or("");
                let old_content = payload
                    .get("content")
                    .and_then(|v| v.as_str())
                    .map(|s| &**s)
                    .unwrap_or("");
                let old_category = payload
                    .get("category")
                    .and_then(|v| v.as_str())
                    .map(|s| &**s)
                    .unwrap_or("");

                info(&format!(
                    "Opening editor for '{}'...",
                    old_title.bright_white()
                ));
                let template = format!(
                    "# {}\n# Category: {}\n\n{}",
                    old_title, old_category, old_content
                );

                let edited = match edit::edit(&template) {
                    Ok(content) => content,
                    Err(e) => {
                        error(&format!("Editor failed: {}", e));
                        return Ok(());
                    }
                };

                // Parse the edited content
                let lines: Vec<&str> = edited.lines().collect();
                let mut new_title = old_title.to_string();
                let mut new_category = old_category.to_string();
                let mut content_lines = Vec::new();

                for line in lines {
                    if line.starts_with("# ") && !line.starts_with("# Category:") {
                        new_title = line[2..].trim().to_string();
                    } else if line.starts_with("# Category:") {
                        new_category = line[12..].trim().to_string();
                    } else if !line.starts_with('#') {
                        content_lines.push(line);
                    }
                }

                let new_content = content_lines.join("\n").trim().to_string();

                if new_content.is_empty() {
                    warning("Content is empty, edit cancelled.");
                    return Ok(());
                }

                // Delete old note and create new one
                if let Some(ref id) = old_point_id {
                    remove_document_by_id(&client, &collection_name, id).await?;
                }

                let doc_id = add_document(
                    &client,
                    &collection_name,
                    &model,
                    new_title.clone(),
                    new_content,
                    new_category,
                )
                .await?;

                success(&format!(
                    "Note '{}' updated! (ID: {})",
                    new_title,
                    truncate_id(&doc_id.to_string())
                ));
            } else {
                info("Edit cancelled.");
            }
        }

        Commands::List { limit } => {
            info("Listing notes...");
            let model = create_embedding_model()?;
            let query_embedding = model.embed(vec!["note document".to_string()], None)?;

            let res =
                search_documents(&client, &collection_name, &query_embedding[0], limit).await?;

            if res.result.is_empty() {
                warning("No notes found. Add some with 'notes add'");
                return Ok(());
            }

            print_table_header();
            for point in res.result.iter() {
                let payload = &point.payload;
                let title = payload
                    .get("title")
                    .and_then(|v| v.as_str())
                    .map(|s| &**s)
                    .unwrap_or("?");
                let content = payload
                    .get("content")
                    .and_then(|v| v.as_str())
                    .map(|s| &**s)
                    .unwrap_or("?");
                let category = payload
                    .get("category")
                    .and_then(|v| v.as_str())
                    .map(|s| &**s)
                    .unwrap_or("?");
                let created_at = get_payload_i64(payload, "created_at");
                let updated_at = get_payload_i64(payload, "updated_at");

                println!(
                    "{}",
                    format_table_row(title, category, content, created_at, updated_at)
                );
            }
            println!();
        }

        Commands::Interactive => {
            run_interactive_mode(&client).await?;
        }
    }

    Ok(())
}
