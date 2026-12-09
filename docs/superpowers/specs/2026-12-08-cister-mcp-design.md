# cister-mcp — design

## Intent

An MCP server that exposes the cister flow (stages, gates, verification) as tools, so any MCP client follows the same rail without per-harness files. It is a standalone portfolio project: it shows MCP, agent tool design and Rust.

## Goals

- stdio MCP server, one binary `cister-mcp`.
- Tools return the same text the `cister` CLI prints, so agents get the same instructions.
- The project root is found from the server's working directory (`cister::root::find_root`), as the CLI does. Clients like Claude Code start stdio servers in the project folder.

## Non-goals

- Wizards (`brief`, `spec`): terminal only; the agent writes the files itself.
- `guard`: it is a hook, not a tool.
- `init --harness`: harness files are what MCP replaces. `init` only creates `cister/`.
- HTTP transport.

## Anti-goals

- No model API calls (same promise as cister).
- `verify` never runs an arbitrary command from the agent.

## Approaches

- **A. Separate repo depending on cister via git, official `rmcp` SDK** — chosen. Visible as its own project; costs keeping up with the cister lib.
- B. `cister mcp` subcommand — one install, no version drift, but reads as a feature, not a project.
- Hand-written JSON-RPC instead of `rmcp` — no tokio, but the official SDK is what the portfolio should show.

## Tools

| Tool | Args | Calls |
|---|---|---|
| `cister_init` | — | `change::init` |
| `cister_new` | `name` | `change::new_change` |
| `cister_list` | — | `list::render` |
| `cister_next` | `name?` | `change::resolve` + `stage::status` + `next::render` (with the CLI's "no open change" / "several open" messages) |
| `cister_approve` | `name?` | `approve::approve` |
| `cister_verify` | `name?` | `verify::verify` with `config::test_command` only |
| `cister_archive` | `name?` | `archive::archive` |
| `cister_validate` | — | `validate::validate` |

- **approve — decided:** approves directly, as the CLI does. The tool description says to call it only after the human agreed in the conversation. Stated limit in the README: the agent can approve itself with one call.
- **verify — decided:** runs only `test_command` from `cister/config.toml`; without it, an error telling the human to set it. Runs in `spawn_blocking`.
- Errors from cister become tool results with `isError: true` and the cister message; a missing project root says "run cister_init".
- Server `instructions` carry a short summary of the flow: call `cister_next` first and after every step.

## Constraints

- `cister = { git = "https://github.com/Whiskyrie/cister", rev = "<pinned>" }`.
- `rmcp` 3.12 with `server`, `macros`, `transport-io`; tokio.
- MIT, like cister.

## Left to the builder (my calls)

- The ~20 lines of name resolution in cister's `main.rs` are copied, not moved into the lib, so cister does not change.
- Tests: each tool handler tested on a `tempfile` project; one smoke test that starts the binary over stdio and lists the tools.
- README: install, Claude Code / Claude Desktop config snippet, stated limits.
