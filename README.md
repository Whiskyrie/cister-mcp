<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo/cister-mcp-horizontal-color-on-dark.svg">
    <img src="assets/logo/cister-mcp-horizontal-color.svg" alt="cister-mcp" width="440">
  </picture>
</p>

# cister-mcp

A stdio MCP server that exposes the [cister](https://github.com/Whiskyrie/cister) flow as eight tools. An agent in any MCP client can then drive a change through the six gated stages (explore, specify, plan, implement, verify, archive) without a shell. The tools return the same text as the CLI, with command names rewritten to tool names.

The server makes no model API calls.

The logo follows cister's [usage rules](https://github.com/Whiskyrie/cister/blob/main/assets/logo/GUIDELINES.md); `assets/logo/build_logo.py` generates every variant.

## Install

```sh
cargo install --git https://github.com/Whiskyrie/cister-mcp
```

## Tools

| Tool | Arguments | What it does |
|------|-----------|--------------|
| `cister_init` | none | creates `cister/` in the project; use it when the project has none |
| `cister_new` | `name` | starts a change; lowercase letters, digits and `-` |
| `cister_list` | none | open changes with their stage, then archived changes |
| `cister_next` | `name` (optional) | the stage, what is missing and what to do now; call it first and after every step |
| `cister_approve` | `name` (optional) | approves `brief.md` or `spec.md`; only after the human has read it and agreed |
| `cister_verify` | `name` (optional) | runs `test_command` from `cister/config.toml` and records the result in `verify.md` |
| `cister_archive` | `name` (optional) | keeps the spec, appends the lessons and moves the change to the dated archive |
| `cister_validate` | none | checks every change for skipped gates (for CI) |

`name` is optional when exactly one change is open.

To use `cister_verify`, add `cister/config.toml` with `test_command = ["cargo", "test"]`.

## Claude Code

```sh
claude mcp add cister -- cister-mcp
```

Claude Code starts the server in the directory where it runs, and that directory is the server's project.

## Claude Desktop

Add to `claude_desktop_config.json`:

```json
{
  "mcpServers": {
    "cister": {
      "command": "/home/you/.cargo/bin/cister-mcp"
    }
  }
}
```

Use an absolute path to the binary, since Desktop does not inherit your shell `PATH`. Desktop does not start servers in a project folder, and the server's project is its working directory. Start it from inside the project with a wrapper:

```json
{
  "mcpServers": {
    "cister": {
      "command": "sh",
      "args": ["-c", "cd /path/to/project && /home/you/.cargo/bin/cister-mcp"]
    }
  }
}
```

## Stated limits

- The agent calls `cister_approve` itself. Nothing technical stops it from approving without asking the human; only the tool description asks it to wait.
- `cister_verify` runs only `test_command` from `cister/config.toml`. The agent cannot supply a command through the tool's arguments. This is by design. `test_command` is read from `cister/config.toml`, though, so anyone (or any agent) who can write project files can change it.
- `cister_verify` has no timeout or cancellation, same as the CLI. A long suite still completes and is recorded.
- Concurrent `cister_archive` calls on one change can append a lesson twice, the same race as the CLI from two terminals.
- The server's project is its working directory. One server serves one project.
- Not exposed: the terminal wizards (`brief`, `spec`), `guard`, and harness install. Use the CLI for those.
- The limits of cister itself apply. See its [README](https://github.com/Whiskyrie/cister#stated-limits).

## Credits

Built on [cister](https://github.com/Whiskyrie/cister) and the official Rust MCP SDK, [rmcp](https://github.com/modelcontextprotocol/rust-sdk).

## Licence

MIT. See [LICENSE](LICENSE).
