# Notes CLI

A fast, semantic-search enabled CLI for managing notes locally using vector embeddings and Qdrant.

> I made this project for learning purposes, and just for fun. I never used a vector db before.

Hope you enjoy!

## Features

- 📝 Create and manage notes with titles, content, and categories
- 🔍 Semantic search using embeddings (find notes by meaning, not just keywords)
- 📋 Interactive mode with fuzzy search and table view
- ✏️ Edit notes inline or with your default editor
- 🗑️ Delete notes interactively
- ⏱️ Automatic timestamps for creation and modification

## Prerequisites

- Rust 1.70+
- Qdrant instance (local or cloud) with a valid API key

## Setup

### Quick Start (Development)

1. **Clone and build:**

   ```bash
   cargo build --release
   ```

2. **Configure environment:**
   Create a `.env` file in the project root:

   ```
   QDRANT_URL=http://localhost:6334
   QDRANT_API_KEY=your-api-key-here
   QDRANT_CLUSTER_PORT=6334
   COLLECTION_NAME=notes_collection
   ```

3. **Initialize the collection (first time only):**
   ```bash
   ./target/release/notes init
   # or
   cargo run -- init
   ```

### System-Wide Installation

To install `notes` globally and use it from anywhere:

1. **Install the binary:**

   ```bash
   cargo install --path .
   ```

   This installs the binary to `~/.cargo/bin/notes`

2. **Configure environment variables:**

   Add these lines to your shell config (`~/.zshrc`, `~/.bashrc`, or equivalent):

   ```bash
   export QDRANT_URL="http://localhost:6334"
   export QDRANT_API_KEY="your-api-key-here"
   export QDRANT_CLUSTER_PORT=6334
   export COLLECTION_NAME="notes_collection"
   ```

   Then reload your shell:

   ```bash
   source ~/.zshrc  # or ~/.bashrc
   ```

3. **Initialize and use:**
   ```bash
   notes init
   notes add --title "First Note" --content "Hello!"
   ```

## Usage

### Add a note

```bash
# With inline content
notes add --title "Rust Tips" --content "Use match for pattern matching" --category "programming"

# Using default editor
notes new --title "Meeting Notes" --category "work"
```

### Search notes

```bash
# Semantic search (finds by meaning)
notes search pattern matching rust --limit 5
```

### List all notes

```bash
notes list --limit 10
```

### Interactive mode

```bash
notes interactive
```

Navigate with arrow keys, search, edit, and delete notes interactively.

### Edit or delete

```bash
notes edit your search query
notes delete your search query
```

## Table Display

All outputs show a clean table format:

```
TITLE                     │ CATEGORY     │ CONTENT              │ CREATED              │ MODIFIED
────────────────────────────────────────────────────────────────────────────────────────────────────
Rust Tips                 │ programming  │ Use match patterns   │ 2026-01-14 10:30:22  │ 2026-01-14 10:30:22
```

But I don't want to spoil everything, try it out yourself!

## License

MIT
