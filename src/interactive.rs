use anyhow::Result;
use colored::Colorize;
use dialoguer::{Confirm, FuzzySelect, Input, Select, theme::ColorfulTheme};
use fastembed::TextEmbedding;
use qdrant_client::Qdrant;

use crate::db::{add_document, remove_document_by_id, search_documents};
use crate::term::{error, info, success, warning};
use crate::utils::{
    format_select_row, format_table_row, format_timestamp, get_payload_i64, get_point_id,
    print_select_header, print_table_header, truncate_id,
};

const COLLECTION_NAME: &str = "notes_collection";

pub async fn run_interactive_mode(client: &Qdrant) -> Result<()> {
    use crate::db::create_embedding_model;

    let theme = ColorfulTheme::default();
    let model = create_embedding_model()?;

    loop {
        println!(
            "\n{}",
            "📝 Notes CLI - Interactive Mode".bright_cyan().bold()
        );
        println!("{}", "─".repeat(40).dimmed());

        let actions = vec![
            "🔍 Search notes",
            "📄 List all notes",
            "➕ Add new note",
            "✏️  Edit a note",
            "🗑️  Delete a note",
            "🚪 Exit",
        ];

        let selection = Select::with_theme(&theme)
            .with_prompt("What would you like to do?")
            .items(&actions)
            .default(0)
            .interact()?;

        match selection {
            0 => interactive_search(client, &model, &theme).await?,
            1 => interactive_list(client, &model, &theme).await?,
            2 => interactive_add(client, &model, &theme).await?,
            3 => interactive_edit(client, &model, &theme).await?,
            4 => interactive_delete(client, &model, &theme).await?,
            5 => {
                info("Goodbye! 👋");
                break;
            }
            _ => {}
        }
    }

    Ok(())
}

pub async fn interactive_search(
    client: &Qdrant,
    model: &TextEmbedding,
    theme: &ColorfulTheme,
) -> Result<()> {
    let query: String = Input::with_theme(theme)
        .with_prompt("Search query")
        .interact_text()?;

    let query_embedding = model.embed(vec![query.clone()], None)?;
    let res = search_documents(client, COLLECTION_NAME, &query_embedding[0], 10).await?;

    if res.result.is_empty() {
        warning("No results found.");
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

    print_select_header();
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
            let created_at = get_payload_i64(payload, "created_at");
            let updated_at = get_payload_i64(payload, "updated_at");

            format_select_row(title, category, content, created_at, updated_at)
        })
        .collect();

    let selection = FuzzySelect::with_theme(theme)
        .with_prompt("Select a note")
        .items(&items)
        .default(0)
        .interact_opt()?;

    if let Some(idx) = selection {
        show_note_detail(&res.result[idx]);
    }

    Ok(())
}

pub async fn interactive_list(
    client: &Qdrant,
    model: &TextEmbedding,
    theme: &ColorfulTheme,
) -> Result<()> {
    let query_embedding = model.embed(vec!["note document".to_string()], None)?;
    let res = search_documents(client, COLLECTION_NAME, &query_embedding[0], 20).await?;

    if res.result.is_empty() {
        warning("No notes found. Add some first!");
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

    print_select_header();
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
            let created_at = get_payload_i64(payload, "created_at");
            let updated_at = get_payload_i64(payload, "updated_at");

            format_select_row(title, category, content, created_at, updated_at)
        })
        .collect();

    let selection = FuzzySelect::with_theme(theme)
        .with_prompt("Select a note")
        .items(&items)
        .default(0)
        .interact_opt()?;

    if let Some(idx) = selection {
        show_note_detail(&res.result[idx]);
    }

    Ok(())
}

pub async fn interactive_add(
    client: &Qdrant,
    model: &TextEmbedding,
    theme: &ColorfulTheme,
) -> Result<()> {
    let title: String = Input::with_theme(theme)
        .with_prompt("Note title")
        .interact_text()?;

    let category: String = Input::with_theme(theme)
        .with_prompt("Category")
        .default("general".to_string())
        .interact_text()?;

    let use_editor = Confirm::with_theme(theme)
        .with_prompt("Open editor for content?")
        .default(true)
        .interact()?;

    let content = if use_editor {
        let template = format!("# {}\n\n<!-- Write your note below -->\n\n", title);
        match edit::edit(&template) {
            Ok(edited) => edited
                .lines()
                .filter(|line| !line.starts_with('#') && !line.starts_with("<!--"))
                .collect::<Vec<_>>()
                .join("\n")
                .trim()
                .to_string(),
            Err(e) => {
                error(&format!("Editor failed: {}", e));
                return Ok(());
            }
        }
    } else {
        Input::with_theme(theme)
            .with_prompt("Content")
            .interact_text()?
    };

    if content.is_empty() {
        warning("Empty content, note not created.");
        return Ok(());
    }

    let doc_id = add_document(
        client,
        COLLECTION_NAME,
        model,
        title.clone(),
        content,
        category,
    )
    .await?;
    success(&format!(
        "Note '{}' created! (ID: {})",
        title,
        truncate_id(&doc_id.to_string())
    ));

    Ok(())
}

pub async fn interactive_edit(
    client: &Qdrant,
    model: &TextEmbedding,
    theme: &ColorfulTheme,
) -> Result<()> {
    let query: String = Input::with_theme(theme)
        .with_prompt("Search for note to edit")
        .interact_text()?;

    let query_embedding = model.embed(vec![query.clone()], None)?;
    let res = search_documents(client, COLLECTION_NAME, &query_embedding[0], 10).await?;

    if res.result.is_empty() {
        warning("No notes found.");
        return Ok(());
    }

    print_select_header();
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
            let created_at = get_payload_i64(payload, "created_at");
            let updated_at = get_payload_i64(payload, "updated_at");
            format_select_row(title, category, content, created_at, updated_at)
        })
        .collect();

    let selection = Select::with_theme(theme)
        .with_prompt("Select note to edit")
        .items(&items)
        .default(0)
        .interact()?;

    let point = &res.result[selection];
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

    let new_title: String = Input::with_theme(theme)
        .with_prompt("Title")
        .default(old_title.to_string())
        .interact_text()?;

    let new_category: String = Input::with_theme(theme)
        .with_prompt("Category")
        .default(old_category.to_string())
        .interact_text()?;

    let template = format!("# {}\n\n{}", new_title, old_content);
    let new_content = match edit::edit(&template) {
        Ok(edited) => edited
            .lines()
            .filter(|line| !line.starts_with('#'))
            .collect::<Vec<_>>()
            .join("\n")
            .trim()
            .to_string(),
        Err(e) => {
            error(&format!("Editor failed: {}", e));
            return Ok(());
        }
    };

    // Delete old note
    if let Some(ref id) = old_point_id {
        remove_document_by_id(client, COLLECTION_NAME, id).await?;
    }

    // Create new note with updated content
    let doc = add_document(
        client,
        COLLECTION_NAME,
        model,
        new_title.clone(),
        new_content,
        new_category,
    )
    .await?;
    success(&format!(
        "Note '{}' updated! (ID: {})",
        new_title,
        truncate_id(&doc.to_string())
    ));

    Ok(())
}

pub async fn interactive_delete(
    client: &Qdrant,
    model: &TextEmbedding,
    theme: &ColorfulTheme,
) -> Result<()> {
    let query: String = Input::with_theme(theme)
        .with_prompt("Search for note to delete")
        .interact_text()?;

    let query_embedding = model.embed(vec![query.clone()], None)?;
    let res = search_documents(client, COLLECTION_NAME, &query_embedding[0], 10).await?;

    if res.result.is_empty() {
        warning("No notes found.");
        return Ok(());
    }

    print_select_header();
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
            let created_at = get_payload_i64(payload, "created_at");
            let updated_at = get_payload_i64(payload, "updated_at");
            format_select_row(title, category, content, created_at, updated_at)
        })
        .collect();

    let selection = Select::with_theme(theme)
        .with_prompt("Select note to delete")
        .items(&items)
        .default(0)
        .interact()?;

    let point = &res.result[selection];
    let payload = &point.payload;
    let title = payload
        .get("title")
        .and_then(|v| v.as_str())
        .map(|s| &**s)
        .unwrap_or("?");

    let point_id = match get_point_id(point) {
        Some(id) => id,
        None => {
            error("Note has no valid ID.");
            return Ok(());
        }
    };

    let confirm = Confirm::with_theme(theme)
        .with_prompt(format!("Are you sure you want to delete '{}'?", title))
        .default(false)
        .interact()?;

    if confirm {
        remove_document_by_id(client, COLLECTION_NAME, &point_id).await?;
        success(&format!("Note '{}' deleted!", title));
    } else {
        info("Deletion cancelled.");
    }

    Ok(())
}

pub fn show_note_detail(point: &qdrant_client::qdrant::ScoredPoint) {
    let payload = &point.payload;
    let id = get_point_id(point).unwrap_or_else(|| "unknown".to_string());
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

    println!("\n{}", "═".repeat(50).bright_cyan());
    println!("{} {}", "📝".to_string(), title.bright_white().bold());
    println!("{}", "─".repeat(50).dimmed());
    println!(
        "{} {}  {} {}",
        "Category:".dimmed(),
        category.bright_yellow(),
        "ID:".dimmed(),
        truncate_id(&id)
    );

    // Extract and display timestamps
    if let Some(created_ts) = get_payload_i64(payload, "created_at") {
        let created_str = format_timestamp(created_ts);
        if let Some(updated_ts) = get_payload_i64(payload, "updated_at") {
            let updated_str = format_timestamp(updated_ts);
            if created_ts == updated_ts {
                println!("{} {}", "Created:".dimmed(), created_str.bright_black());
            } else {
                println!(
                    "{} {}  {} {}",
                    "Created:".dimmed(),
                    created_str.bright_black(),
                    "Updated:".dimmed(),
                    updated_str.bright_black()
                );
            }
        } else {
            println!("{} {}", "Created:".dimmed(), created_str.bright_black());
        }
    }

    println!("{}", "─".repeat(50).dimmed());
    println!("{}", content);
    println!("{}\n", "═".repeat(50).bright_cyan());
}
