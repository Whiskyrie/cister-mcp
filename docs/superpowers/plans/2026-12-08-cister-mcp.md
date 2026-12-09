# cister-mcp Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A stdio MCP server that exposes the cister flow as eight tools.

**Architecture:** `src/tools.rs` holds plain sync functions, one per tool, that take the server's working directory and return `Result<String, String>` (Ok = tool text, Err = tool error text); they call the `cister` lib. `src/server.rs` is a thin `rmcp` wrapper that maps Ok to `CallToolResult::success` and Err to `CallToolResult::error`. `src/main.rs` serves it on stdio.

**Tech Stack:** Rust 2021, `rmcp` 3.12.1, tokio, schemars 1, serde, `cister` (git).

**Spec:** `docs/superpowers/specs/2026-12-08-cister-mcp-design.md`

## Global Constraints

- `cister = { git = "https://github.com/Whiskyrie/cister", rev = "6ebf65c3c4bd42787428ba241ecbfe871c80bc15" }`.
- `rmcp = { version = "3.12.1", features = ["server", "macros", "transport-io"] }`; dev-dependency `rmcp` adds `client`, `transport-child-process`.
- `tokio = { version = "1", features = ["macros", "rt-multi-thread"] }`, `schemars = "1"`, `serde` with `derive`; dev: `tempfile = "3"`.
- No model API calls. `verify` never runs a command the agent sends: only `test_command` from `cister/config.toml`.
- Tool text matches what the `cister` CLI prints for the same command.
- MIT licence, same author as cister.

Verified against rmcp 3.12.1 with a compiled probe: `#[tool_router]` on the impl, `#[tool(description = "...")]` on `async fn(&self, Parameters(a): Parameters<T>) -> Result<CallToolResult, ErrorData>`, `#[tool_handler] impl ServerHandler` with `fn get_info(&self) -> ServerConfig`, `ServerConfig::new(ServerCapabilities::builder().enable_tools().build()).with_instructions(..).with_server_info(Implementation::new(name, version))`, serve with `S::new().serve(rmcp::transport::stdio()).await?.waiting().await?`. `Option<String>` fields serialize as `"type": ["string","null"]`; a `///` doc comment on a field becomes its schema description.

## Review Focus

1. **Server started outside a cister project** (no `cister/` up the tree): every tool but `cister_init` returns an error naming `cister_init`, never panics. → test `no_project_errors` in Task 1.
2. **Several open changes and no `name`**: `cister_next` lists them (success text, like the CLI); `approve`/`archive`/`verify` return cister's resolve error. → test `next_with_several_open_changes` in Task 2.
3. **`config.toml` with no `test_command`**: `cister_verify` returns an error telling the human to set it, and runs nothing. → test `verify_without_test_command` in Task 3.
4. **Failing test command**: `cister_verify` is an error result whose text holds the captured output and the exit code, and `verify.md` is still written. → test `verify_failing_command` in Task 3.
5. **Invalid change name** (`Bad Name`): `cister_new` returns cister's validation error. → test `new_rejects_bad_name` in Task 1.

---

### Task 1: Scaffold and the project tools (init, new, list, validate)

**Files:**
- Create: `Cargo.toml`, `src/lib.rs`, `src/tools.rs`, `tests/tools.rs`, `.gitignore` (`/target`)

**Interfaces:**
- Produces, in `src/tools.rs` (`pub mod tools;` in `lib.rs`):
  - `fn root(cwd: &Path) -> Result<PathBuf, String>` — `cister::root::find_root`; on `None`: `"not a cister project (run cister_init)"`.
  - `pub fn init(cwd: &Path) -> Result<String, String>` → `"initialized cister/"`.
  - `pub fn new(cwd: &Path, name: &str) -> Result<String, String>` → `"created cister/changes/<name>"` (path relative to root).
  - `pub fn list(cwd: &Path) -> Result<String, String>` → `cister::list::render`.
  - `pub fn validate(cwd: &Path) -> Result<String, String>` → `"ok"`, or Err with problems joined by `"\n"`.
  - cister errors map with `e.to_string()`.

- [ ] **Step 1: Write the failing tests** in `tests/tools.rs` (helper `fn project() -> (TempDir, PathBuf)` = tempdir canonicalized + `tools::init`):

```rust
#[test] fn init_then_list_is_empty() { /* list ok, contains no change name */ }
#[test] fn new_creates_change() {
    let (_t, root) = project();
    assert_eq!(tools::new(&root, "add-login").unwrap(), "created cister/changes/add-login");
    assert!(root.join("cister/changes/add-login").is_dir());
    assert!(tools::list(&root).unwrap().contains("add-login"));
}
#[test] fn new_rejects_bad_name() { assert!(tools::new(&root, "Bad Name").is_err()); }
#[test] fn validate_fresh_project_is_ok() { assert_eq!(tools::validate(&root).unwrap(), "ok"); }
#[test] fn no_project_errors() {
    let t = tempfile::tempdir().unwrap();
    for r in [tools::list(t.path()), tools::validate(t.path()), tools::new(t.path(), "x")] {
        assert!(r.unwrap_err().contains("cister_init"));
    }
}
```

- [ ] **Step 2:** `cargo test` — Expected: FAIL (unresolved `tools`).
- [ ] **Step 3:** Write `Cargo.toml` (package `cister-mcp`, edition 2021, `license = "MIT"`, deps from Global Constraints) and implement the functions above.
- [ ] **Step 4:** `cargo test` — Expected: 5 passed.
- [ ] **Step 5:** Commit `feat: project tools — init, new, list, validate`.

### Task 2: Change tools (next, approve, archive)

**Files:**
- Modify: `src/tools.rs`, `tests/tools.rs`

**Interfaces:**
- Consumes: `root` from Task 1.
- Produces:
  - `pub fn next(cwd: &Path, name: Option<&str>) -> Result<String, String>` — copy of cister `main.rs` `Command::Next`: no name and 0 open → `"No open change. Start one with cister_new."`; no name and ≥2 open → `"Open changes: a, b. Call cister_next with a name."`; else `next::render(&name, &stage::status(&dir)?)`.
  - `pub fn approve(cwd: &Path, name: Option<&str>, now: u64) -> Result<String, String>` → `"approved <file>"`.
  - `pub fn archive(cwd: &Path, name: Option<&str>, now: u64) -> Result<String, String>` → `"archived <name> to <path relative to root>"`.
  - Name resolution for these and Task 3 via `cister::change::resolve(&root, name)`; change dir = `root.join(cister::root::DIR).join("changes").join(name)`.
  - `now` is a parameter so tests are deterministic; the server passes UNIX seconds.

- [ ] **Step 1: Write the failing tests** (use the `BRIEF` constant from cister's `tests/flow.rs`):

```rust
#[test] fn next_without_changes() { assert!(tools::next(&root, None).unwrap().contains("cister_new")); }
#[test] fn next_with_several_open_changes() {
    tools::new(&root, "a").unwrap(); tools::new(&root, "b").unwrap();
    assert!(tools::next(&root, None).unwrap().contains("a, b"));
    assert!(tools::approve(&root, None, 1).is_err());
}
#[test] fn next_shows_brief_stage() { /* one change: text equals cister::next::render for that dir */ }
#[test] fn approve_brief() {
    tools::new(&root, "c").unwrap();
    std::fs::write(root.join("cister/changes/c/brief.md"), BRIEF).unwrap();
    assert_eq!(tools::approve(&root, None, 1).unwrap(), "approved brief.md");
}
#[test] fn archive_unfinished_change_errors() { /* new "c", archive(None) is Err */ }
```

- [ ] **Step 2:** `cargo test` — Expected: FAIL (missing functions).
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** `cargo test` — Expected: all pass.
- [ ] **Step 5:** Commit `feat: change tools — next, approve, archive`.

### Task 3: verify with the saved test command only

**Files:**
- Modify: `src/tools.rs`, `tests/tools.rs`

**Interfaces:**
- Produces: `pub fn verify(cwd: &Path, name: Option<&str>, now: u64) -> Result<String, String>`
  - `config::test_command(&root)? == None` → Err `"no test_command in cister/config.toml: ask the human to add test_command = [\"cargo\", \"test\"] (or their test command) there"`.
  - Runs `cister::verify::verify(&root, &dir, &command, now)`. Summary line: `"verify: exit code <code>, recorded in cister/changes/<name>/verify.md"`.
  - Exit 0 → Ok(summary). Nonzero → Err(captured output from `verify.md` (fenced ```` ```text ```` block, same parsing as cister `main.rs::captured_output`) + `"\n"` + summary).

- [ ] **Step 1: Write the failing tests** (a change advanced to the implement stage: brief + approve, spec + approve, `tasks.md` = `"- [x] a\n"`, as in cister `tests/flow.rs`; `SPEC` from there):

```rust
#[test] fn verify_without_test_command() {
    let e = tools::verify(&root, None, 3).unwrap_err();
    assert!(e.contains("test_command"));
    assert!(!root.join("cister/changes/c/verify.md").exists());
}
#[test] fn verify_passing_command() {
    std::fs::write(root.join("cister/config.toml"), "test_command = [\"true\"]\n").unwrap();
    assert!(tools::verify(&root, None, 3).unwrap().contains("exit code 0"));
}
#[test] fn verify_failing_command() {
    std::fs::write(root.join("cister/config.toml"), "test_command = [\"sh\", \"-c\", \"echo boom; exit 3\"]\n").unwrap();
    let e = tools::verify(&root, None, 3).unwrap_err();
    assert!(e.contains("boom") && e.contains("exit code 3"));
    assert!(root.join("cister/changes/c/verify.md").exists());
}
```

- [ ] **Step 2:** `cargo test` — Expected: FAIL.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** `cargo test` — Expected: all pass.
- [ ] **Step 5:** Commit `feat: verify runs only the saved test command`.

### Task 4: MCP server on stdio

**Files:**
- Create: `src/server.rs`, `src/main.rs`, `tests/stdio.rs`
- Modify: `src/lib.rs` (`pub mod server;`)

**Interfaces:**
- Consumes: all of `tools::*`.
- Produces: `pub struct CisterServer { cwd: PathBuf, tool_router: ToolRouter<Self> }`, `CisterServer::new(cwd: PathBuf) -> Self`.
  - Arg structs (derive `Deserialize`, `schemars::JsonSchema`): `NameArg { name: Option<String> }` with `/// Change name (optional when only one change is open)`; `NewArg { name: String }` with `/// Change name: lowercase letters, digits and '-'`.
  - Tools `cister_init`, `cister_new(NewArg)`, `cister_list`, `cister_next(NameArg)`, `cister_approve(NameArg)`, `cister_verify(NameArg)`, `cister_archive(NameArg)`, `cister_validate`. Each maps Ok → `CallToolResult::success(vec![ContentBlock::text(s)])`, Err → `CallToolResult::error(..)`.
  - `cister_verify` runs `tools::verify` inside `tokio::task::spawn_blocking`.
  - `now` = `SystemTime::now().duration_since(UNIX_EPOCH)` seconds.
  - Descriptions (exact):
    - approve: `"Approve brief.md or spec.md of a change. Call it only after the human has read the file and agreed in the conversation."`
    - verify: `"Run the project's saved test command (test_command in cister/config.toml) and record the result in verify.md."`
    - next: `"Show the stage of a change, what is missing and what to do now. Call it first and after every step."`
    - others: the `cister --help` line for that command.
  - `get_info`: `ServerConfig::new(tools enabled).with_server_info(Implementation::new("cister-mcp", env!("CARGO_PKG_VERSION"))).with_instructions(INSTRUCTIONS)`, where `INSTRUCTIONS` = `"cister drives each code change through six gated stages. Call cister_next first and after every step, and do what it says. Approve only after the human agrees."`
  - `main`: `CisterServer::new(std::env::current_dir()?)` served on `rmcp::transport::stdio()`.

- [ ] **Step 1: Write the failing test** `tests/stdio.rs`: start `env!("CARGO_BIN_EXE_cister-mcp")` with `current_dir` = a tempdir via `TokioChildProcess::new(Command::new(..).configure(|c| { c.current_dir(&dir); }))`, `().serve(transport).await`, then:

```rust
let names: Vec<_> = client.list_all_tools().await?.into_iter().map(|t| t.name.to_string()).collect();
assert_eq!(names.len(), 8);
assert!(names.contains(&"cister_verify".to_string()));
let r = client.call_tool(CallToolRequestParams::new("cister_list")).await?;  // adjust to rmcp's constructor
assert_eq!(r.is_error, Some(true)); // no project yet
```

- [ ] **Step 2:** `cargo test --test stdio` — Expected: FAIL (no binary).
- [ ] **Step 3:** Implement `server.rs` and `main.rs`.
- [ ] **Step 4:** `cargo test` — Expected: all pass. Then `cargo clippy -- -D warnings` clean.
- [ ] **Step 5:** Commit `feat: MCP server on stdio with the eight cister tools`.

### Task 5: README, licence, and a real client

**Files:**
- Create: `README.md`, `LICENSE` (MIT, copy holder line from cister's LICENSE)

- [ ] **Step 1:** README: what it is (one paragraph, link to cister), install (`cargo install --git https://github.com/Whiskyrie/cister-mcp`), tool table from the spec, Claude Code config (`claude mcp add cister -- cister-mcp`) and Claude Desktop JSON (`"command": "cister-mcp"`, note that Desktop needs `cwd`/a project folder), **Stated limits**: the agent can call `cister_approve` without asking; `verify` runs only `test_command`; the server's project is its working directory.
- [ ] **Step 2:** `cargo install --path .`, then `claude mcp add cister -- cister-mcp` in a scratch project with `cister/`; in Claude Code run `/mcp` and call `cister_list` and `cister_next`. Expected: the eight tools listed, same text as the CLI.
- [ ] **Step 3:** Commit `docs: README and licence`.
