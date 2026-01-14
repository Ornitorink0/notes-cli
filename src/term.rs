use colored::Colorize;

pub fn info(msg: &str) {
    println!("{} {}", "ℹ".bright_blue(), msg);
}

pub fn success(msg: &str) {
    println!("{} {}", "✓".bright_green(), msg);
}

pub fn warning(msg: &str) {
    println!("{} {}", "⚠".bright_yellow(), msg);
}

pub fn error(msg: &str) {
    println!("{} {}", "✗".bright_red(), msg);
}
