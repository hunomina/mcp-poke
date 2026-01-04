# MCP Poke

A Model Context Protocol (MCP) server written in Rust that exposes the Pokedex and a few utility tools.

## Setup

```bash
cargo build --release
```

## Usage

Run the server:
```bash
cargo run
```

The server exposes the `add_pokemon` tool through the MCP protocol.

## References

- [MCP Inspector](https://modelcontextprotocol.io/docs/tools/inspector)
- [MCP Architecture](https://modelcontextprotocol.io/docs/learn/architecture#lifecycle-management)
- [Axum Framework](https://github.com/tokio-rs/axum?tab=readme-ov-file)