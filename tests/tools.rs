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

const BRIEF: &str =
    "## What\nAdd a login form.\n## Why\nUsers need accounts.\n## Approach\nA small form.\n";

#[test]
fn next_without_changes() {
    let (_t, root) = project();
    assert_eq!(
        tools::next(&root, None).unwrap(),
        "No open change. Start one with cister_new."
    );
}

#[test]
fn next_with_several_open_changes() {
    let (_t, root) = project();
    tools::new(&root, "a").unwrap();
    tools::new(&root, "b").unwrap();
    assert_eq!(
        tools::next(&root, None).unwrap(),
        "Open changes: a, b. Call cister_next with a name."
    );
    assert!(tools::approve(&root, None, 1).is_err());
}

#[test]
fn next_shows_brief_stage() {
    let (_t, root) = project();
    tools::new(&root, "c").unwrap();
    let out = tools::next(&root, None).unwrap();
    assert!(out.to_lowercase().contains("brief"), "{out}");
    assert!(!out.contains("`cister "), "{out}");
    assert!(!out.contains("cister approve"), "{out}");
    assert_eq!(out, tools::next(&root, Some("c")).unwrap());
}

#[test]
fn approve_brief() {
    let (_t, root) = project();
    tools::new(&root, "c").unwrap();
    std::fs::write(root.join("cister/changes/c/brief.md"), BRIEF).unwrap();
    assert_eq!(tools::approve(&root, None, 1).unwrap(), "approved brief.md");
}

#[test]
fn archive_unfinished_change_errors() {
    let (_t, root) = project();
    tools::new(&root, "c").unwrap();
    assert!(tools::archive(&root, None, 1).is_err());
}
