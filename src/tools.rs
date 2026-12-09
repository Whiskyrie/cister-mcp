//! Plain sync functions behind the MCP tools; each mirrors one `cister` command.

use std::path::{Path, PathBuf};

const VERIFY_CLI: &str =
    "cister verify -- <your test command> (or `cister verify` with test_command in cister/config.toml)";
const COMMANDS: [&str; 8] = [
    "init", "new", "list", "next", "approve", "verify", "archive", "validate",
];

/// Point agents at MCP tools instead of the CLI commands named in cister's texts.
fn mcp_text(text: &str) -> String {
    let mut out = text.replace(
        VERIFY_CLI,
        "cister_verify (it runs test_command from cister/config.toml)",
    );
    // `cister verify -- <anything>`, up to a closing backtick or end of line, takes no command here.
    let mut res = String::new();
    let mut rest = out.as_str();
    while let Some(i) = rest.find("cister verify -- ") {
        res.push_str(&rest[..i]);
        res.push_str("cister_verify");
        let after = &rest[i + "cister verify -- ".len()..];
        rest = &after[after.find(['`', '\n']).unwrap_or(after.len())..];
    }
    res.push_str(rest);
    out = res;
    for cmd in COMMANDS {
        let pat = format!("cister {cmd}");
        let mut res = String::new();
        let mut rest = out.as_str();
        while let Some(i) = rest.find(&pat) {
            let after = &rest[i + pat.len()..];
            let whole = !after.starts_with(|c: char| c.is_alphanumeric() || c == '-' || c == '_');
            res.push_str(&rest[..i]);
            res.push_str(&if whole {
                format!("cister_{cmd}")
            } else {
                pat.clone()
            });
            rest = after;
        }
        res.push_str(rest);
        out = res;
    }
    out
}

fn root(cwd: &Path) -> Result<PathBuf, String> {
    cister::root::find_root(cwd).ok_or_else(|| "not a cister project (run cister_init)".to_string())
}

pub fn init(cwd: &Path) -> Result<String, String> {
    run(|| {
        cister::change::init(cwd).map_err(|e| e.to_string())?;
        Ok(format!("initialized {}/", cister::root::DIR))
    })
}

pub fn new(cwd: &Path, name: &str) -> Result<String, String> {
    run(|| {
        let root = root(cwd)?;
        let dir = cister::change::new_change(&root, name).map_err(|e| e.to_string())?;
        let rel = dir.strip_prefix(&root).unwrap_or(&dir);
        Ok(format!("created {}", rel.display()))
    })
}

pub fn list(cwd: &Path) -> Result<String, String> {
    run(|| cister::list::render(&root(cwd)?).map_err(|e| e.to_string()))
}

pub fn validate(cwd: &Path) -> Result<String, String> {
    run(|| {
        let problems = cister::validate::validate(&root(cwd)?).map_err(|e| e.to_string())?;
        if problems.is_empty() {
            Ok("ok".to_string())
        } else {
            Err(problems.join("\n"))
        }
    })
}

pub fn next(cwd: &Path, name: Option<&str>) -> Result<String, String> {
    run(|| {
        let root = root(cwd)?;
        if name.is_none() {
            let open = cister::change::open_changes(&root).map_err(|e| e.to_string())?;
            match open.len() {
                0 => return Ok("No open change. Start one with cister new.".to_string()),
                1 => {}
                _ => {
                    return Ok(format!(
                        "Open changes: {}. Call cister next with a name.",
                        open.join(", ")
                    ))
                }
            }
        }
        let name = cister::change::resolve(&root, name).map_err(|e| e.to_string())?;
        let status = cister::stage::status(&change_dir(&root, &name)).map_err(|e| e.to_string())?;
        Ok(cister::next::render(&name, &status))
    })
}

pub fn approve(cwd: &Path, name: Option<&str>, now: u64) -> Result<String, String> {
    run(|| {
        let root = root(cwd)?;
        let name = cister::change::resolve(&root, name).map_err(|e| e.to_string())?;
        let file =
            cister::approve::approve(&change_dir(&root, &name), now).map_err(|e| e.to_string())?;
        Ok(format!("approved {file}"))
    })
}

pub fn archive(cwd: &Path, name: Option<&str>, now: u64) -> Result<String, String> {
    run(|| {
        let root = root(cwd)?;
        let name = cister::change::resolve(&root, name).map_err(|e| e.to_string())?;
        let dest = cister::archive::archive(&root, &name, now).map_err(|e| e.to_string())?;
        let shown = dest.strip_prefix(&root).unwrap_or(&dest);
        Ok(format!("archived {name} to {}", shown.display()))
    })
}

pub fn verify(cwd: &Path, name: Option<&str>, now: u64) -> Result<String, String> {
    // Captured test output is evidence: kept out of `run`'s rewrite, appended after it.
    let mut captured = String::new();
    let result = run(|| {
        let root = root(cwd)?;
        let name = cister::change::resolve(&root, name).map_err(|e| e.to_string())?;
        let dir = change_dir(&root, &name);
        let command = cister::config::test_command(&root)
            .map_err(|e| e.to_string())?
            .ok_or("no test_command in cister/config.toml: ask the human to add test_command = [\"cargo\", \"test\"] (or their test command) there")?;
        let code = cister::verify::verify(&root, &dir, &command, now).map_err(|e| e.to_string())?;
        let summary = format!(
            "verify: exit code {code}, recorded in {}/changes/{name}/verify.md",
            cister::root::DIR
        );
        if code == 0 {
            return Ok(summary);
        }
        let md = std::fs::read_to_string(dir.join("verify.md")).unwrap_or_default();
        captured = captured_output(&md).unwrap_or("").to_string();
        Err(summary)
    });
    result.map_err(|e| {
        if captured.is_empty() {
            e
        } else {
            format!("{e}\n{captured}")
        }
    })
}

fn captured_output(md: &str) -> Option<&str> {
    let start = md.find("```text\n")? + "```text\n".len();
    let end = md.rfind("```")?;
    md.get(start..end)
}

fn change_dir(root: &Path, name: &str) -> PathBuf {
    root.join(cister::root::DIR).join("changes").join(name)
}

/// Rewrite CLI command names to tool names in both the Ok and Err text.
fn run(f: impl FnOnce() -> Result<String, String>) -> Result<String, String> {
    f().map(|s| mcp_text(&s)).map_err(|e| mcp_text(&e))
}

#[cfg(test)]
mod tests {
    use super::mcp_text;

    #[test]
    fn rewrites_verify_phrase() {
        assert_eq!(
            mcp_text("Run: cister verify -- <your test command> (or `cister verify` with test_command in cister/config.toml)"),
            "Run: cister_verify (it runs test_command from cister/config.toml)"
        );
    }

    #[test]
    fn rewrites_whole_word_commands_only() {
        assert_eq!(
            mcp_text("run `cister approve` once"),
            "run `cister_approve` once"
        );
        assert_eq!(mcp_text("cister new <name>"), "cister_new <name>");
        assert_eq!(mcp_text("cister news"), "cister news");
        assert_eq!(mcp_text("cister new"), "cister_new");
    }
}
