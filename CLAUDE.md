# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project

**brain** — Read-only MCP server in Rust that connects Claude to an Obsidian vault. The vault acts as the user's personal knowledge base: skills, patterns, conventions, tools, and preferences. Claude must always consult brain first before any task.

## Commands

```bash
cargo build                    # Build debug
cargo build --release          # Build optimized binary
cargo clippy -- -D warnings    # Lint
cargo fmt --check              # Format check
cargo fmt                      # Auto-format
cargo test                     # Run tests
```

Binary: `brain <vault-name>` — communicates over stdio (stdin/stdout).

## Architecture

```
src/
├── main.rs      # Entry point: parses vault arg, creates ObsidianCli, starts MCP server
├── cli.rs       # ObsidianCli: executes `obsidian <command> vault=<name> [args]` as child processes
├── helpers.rs   # ArgsBuilder (constructs CLI key=value args + flags) + result converters
├── server.rs    # Brain struct with all #[tool] methods + ServerHandler with instructions
└── tools/       # Parameter structs (serde + schemars) organized by domain
    ├── files.rs, search.rs, tags.rs, properties.rs,
    ├── links.rs, templates.rs
    └── mod.rs
```

**Key pattern**: Every tool follows the same flow:
1. Accept typed params (structs in `tools/`)
2. Build CLI args via `ArgsBuilder`
3. Execute via `ObsidianCli::exec()` / `exec_flags()`
4. Return output as `CallToolResult`

All tools are read-only. The vault is never modified by this server.

All tools live in a single `#[tool_router] impl Brain` block in `server.rs` — this is a constraint of the rmcp macro system.

## MCP Registration

```bash
claude mcp add brain -- /path/to/brain "MyVault"
```

## Rules

- All tools must be read-only — never add tools that modify the vault
- Follow Rust best practices and clean code principles
- Keep modules single-responsibility
- Parameter structs in `tools/`, tool methods in `server.rs`, CLI execution in `cli.rs`
- Use `ArgsBuilder` for constructing CLI arguments consistently
- Server instructions in `get_info()` define the mandatory workflow: always search vault first

## References

- https://obsidian.md/help/cli
- https://github.com/modelcontextprotocol/rust-sdk
