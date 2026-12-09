use cister_mcp::tools;
use std::path::PathBuf;
use tempfile::TempDir;

fn project() -> (TempDir, PathBuf) {
    let t = tempfile::tempdir().unwrap();
    let root = t.path().canonicalize().unwrap();
    tools::init(&root).unwrap();
    (t, root)
}

#[test]
fn init_then_list_is_empty() {
    let (_t, root) = project();
    let out = tools::list(&root).unwrap();
    assert!(out.starts_with("no changes yet"));
    assert!(out.contains("cister_new") && !out.contains("cister new"));
}

#[test]
fn new_creates_change() {
    let (_t, root) = project();
    assert_eq!(
        tools::new(&root, "add-login").unwrap(),
        "created cister/changes/add-login"
    );
    assert!(root.join("cister/changes/add-login").is_dir());
    assert!(tools::list(&root).unwrap().contains("add-login"));
}

#[test]
fn new_rejects_bad_name() {
    let (_t, root) = project();
    assert!(tools::new(&root, "Bad Name").is_err());
}

#[test]
fn validate_fresh_project_is_ok() {
    let (_t, root) = project();
    assert_eq!(tools::validate(&root).unwrap(), "ok");
}

#[test]
fn no_project_errors() {
    let t = tempfile::tempdir().unwrap();
    for r in [
        tools::list(t.path()),
        tools::validate(t.path()),
        tools::new(t.path(), "x"),
    ] {
        assert!(r.unwrap_err().contains("cister_init"));
    }
}
