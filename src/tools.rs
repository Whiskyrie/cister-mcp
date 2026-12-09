//! Plain sync functions behind the MCP tools; each mirrors one `cister` command.

use std::path::{Path, PathBuf};

fn root(cwd: &Path) -> Result<PathBuf, String> {
    cister::root::find_root(cwd).ok_or_else(|| "not a cister project (run cister_init)".to_string())
}

pub fn init(cwd: &Path) -> Result<String, String> {
    cister::change::init(cwd).map_err(|e| e.to_string())?;
    Ok(format!("initialized {}/", cister::root::DIR))
}

pub fn new(cwd: &Path, name: &str) -> Result<String, String> {
    let root = root(cwd)?;
    let dir = cister::change::new_change(&root, name).map_err(|e| e.to_string())?;
    let rel = dir.strip_prefix(&root).unwrap_or(&dir);
    Ok(format!("created {}", rel.display()))
}

pub fn list(cwd: &Path) -> Result<String, String> {
    cister::list::render(&root(cwd)?)
        .map(|out| out.replace("cister new", "cister_new"))
        .map_err(|e| e.to_string())
}

pub fn validate(cwd: &Path) -> Result<String, String> {
    let problems = cister::validate::validate(&root(cwd)?).map_err(|e| e.to_string())?;
    if problems.is_empty() {
        Ok("ok".to_string())
    } else {
        Err(problems.join("\n"))
    }
}
