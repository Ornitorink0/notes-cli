// use colored::{ColoredString, Colorize};

/// Truncate ID safely to first 8 chars or return full string if shorter
pub fn truncate_id(id: &str) -> &str {
    if id.len() >= 8 {
        &id[..8]
    } else {
        id
    }
}

/// Truncate content with ellipsis and pad to max_len
pub fn truncate_content(content: &str, max_len: usize) -> String {
    let first_line = content.lines().next().unwrap_or(content);
    let result = if first_line.len() > max_len {
        format!("{}...", &first_line[..max_len.saturating_sub(3)])
    } else if content.lines().count() > 1 {
        format!("{}...", first_line)
    } else {
        first_line.to_string()
    };
    
    if result.len() < max_len {
        format!("{}{}", result, " ".repeat(max_len - result.len()))
    } else {
        result
    }
}

/// Get score color based on percentage
// pub fn score_color(score: f32) -> ColoredString {
//     let pct = score * 100.0;
//     let formatted = format!("{:.1}%", pct);
//     if pct >= 70.0 {
//         formatted.bright_green()
//     } else if pct >= 40.0 {
//         formatted.bright_yellow()
//     } else if pct >= 20.0 {
//         formatted.yellow()
//     } else {
//         formatted.dimmed()
//     }
// }

/// Extract point ID as string (works for both old numeric and new UUID points)
pub fn get_point_id(point: &qdrant_client::qdrant::ScoredPoint) -> Option<String> {
    use qdrant_client::qdrant::point_id::PointIdOptions;
    point.id.as_ref().and_then(|pid| match &pid.point_id_options {
        Some(PointIdOptions::Uuid(uuid)) => Some(uuid.clone()),
        Some(PointIdOptions::Num(num)) => Some(num.to_string()),
        None => None,
    })
}

/// Extract i64 from qdrant payload
pub fn get_payload_i64(
    payload: &std::collections::HashMap<String, qdrant_client::qdrant::Value>,
    key: &str,
) -> Option<i64> {
    use qdrant_client::qdrant::value::Kind;
    payload.get(key).and_then(|v| {
        match &v.kind {
            Some(Kind::IntegerValue(n)) => Some(*n),
            _ => None,
        }
    })
}

/// Format a Unix timestamp for display
pub fn format_timestamp(timestamp: i64) -> String {
    use chrono::{DateTime, Utc};
    match DateTime::<Utc>::from_timestamp(timestamp, 0) {
        Some(dt) => dt.format("%d/%m/%Y %H:%M").to_string(),
        None => "Invalid date".to_string(),
    }
}

/// Pad a string to a minimum width
pub fn pad_right(s: &str, width: usize) -> String {
    if s.len() >= width {
        s.to_string()
    } else {
        format!("{}{}", s, " ".repeat(width - s.len()))
    }
}

/// Print a formatted table header
pub fn print_table_header() {
    println!(
        "\n{:<30} {:<15} {:<25} {:<18} {:<18}",
        "TITLE",
        "CATEGORY",
        "CONTENT",
        "CREATED",
        "MODIFIED"
    );
    println!("{}", "─".repeat(106));
}

/// Format a single table row
pub fn format_table_row(
    title: &str,
    category: &str,
    content: &str,
    created_at: Option<i64>,
    updated_at: Option<i64>,
) -> String {
    let created_str = created_at
        .map(|ts| format_timestamp(ts))
        .unwrap_or_else(|| "unknown".to_string());
    let updated_str = updated_at
        .map(|ts| format_timestamp(ts))
        .unwrap_or_else(|| "unknown".to_string());
    let content_trunc = truncate_content(content, 25);

    format!(
        "{:<30} {:<15} {:<25} {:<18} {:<18}",
        truncate_content(title, 30),
        category,
        content_trunc,
        created_str,
        updated_str
    )
}

/// Format a select item row (for dialoguer selection menus)
pub fn format_select_row(
    title: &str,
    category: &str,
    content: &str,
    created_at: Option<i64>,
    updated_at: Option<i64>,
) -> String {
    let created_str = created_at
        .map(|ts| format_timestamp(ts))
        .unwrap_or_else(|| "-".to_string());
    let updated_str = updated_at
        .map(|ts| format_timestamp(ts))
        .unwrap_or_else(|| "-".to_string());

    format!(
        "{:<25} │ {:<12} │ {:<40} │ {:<16} │ {:<16}",
        truncate_content(title, 25),
        truncate_content(category, 12),
        truncate_content(content, 40),
        created_str,
        updated_str
    )
}

/// Print selection header (for dialoguer selection menus)
pub fn print_select_header() {
    println!(
        "\n  {:<25} │ {:<12} │ {:<40} │ {:<16} │ {:<16}",
        "TITLE", "CATEGORY", "CONTENT", "CREATED", "MODIFIED"
    );
    println!("{}", "─".repeat(100));
}
