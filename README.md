# Coffee Parser

This powers my coffee log in Obsidian. I got tired of manually updating a markdown table and decided to use Obsidian Base instead. 

## Usage

```bash
cargo run
```

Choose from two options:

1. **Backfill from markdown file** - Convert a `coffee_table.md` file with multiple coffee entries
2. **Enter coffee manually** - Add a single coffee entry interactively

## Input Format (Option 1)

Create a `coffee_table.md` file with this format:

```markdown
| Roaster | Coffee | Origin | Process | Date | Brew Method | Notes |
|---------|--------|--------|---------|------|-------------|-------|
| Sey | Bukeye | Burundi | Washed | January 15, 2024 | V60 | Tasty! |
```

## Output

Creates markdown files in `~/Documents/Obsidian Vault/Coffee/Coffee List/` with YAML frontmatter:

```yaml
---
roaster: "Sey"
coffee: "Bukeye"
origin: "Burundi"
process: "Washed"
date: 2024-01-15
brew_method: ["V60"]
notes: "Tasty!"
tags: coffee-log
---

# Bukeye by Sey
```

## Requirements

- Rust
- Obsidian Vault at `~/Documents/Obsidian Vault/`
