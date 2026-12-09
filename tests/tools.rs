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

#[test]
fn error_text_names_the_tool() {
    let (_t, root) = project();
    let e = tools::archive(&root, None, 1).unwrap_err();
    assert!(e.contains("cister_new") && !e.contains("cister new"), "{e}");
}

const SPEC: &str = "## Requirement: Login\n### Scenario: valid credentials\nGiven a user, when they sign in, then they see home.\n";

/// A change `c` advanced to the implement stage.
fn implementing() -> (TempDir, PathBuf) {
    let (t, root) = project();
    tools::new(&root, "c").unwrap();
    let dir = root.join("cister/changes/c");
    std::fs::write(dir.join("brief.md"), BRIEF).unwrap();
    tools::approve(&root, None, 1).unwrap();
    std::fs::write(dir.join("spec.md"), SPEC).unwrap();
    tools::approve(&root, None, 2).unwrap();
    std::fs::write(dir.join("tasks.md"), "- [x] a\n").unwrap();
    (t, root)
}

#[test]
fn verify_without_test_command() {
    let (_t, root) = implementing();
    let e = tools::verify(&root, None, 3).unwrap_err();
    assert!(e.contains("test_command"));
    assert!(!root.join("cister/changes/c/verify.md").exists());
}

#[test]
fn verify_passing_command() {
    let (_t, root) = implementing();
    std::fs::write(
        root.join("cister/config.toml"),
        "test_command = [\"true\"]\n",
    )
    .unwrap();
    assert!(tools::verify(&root, None, 3)
        .unwrap()
        .contains("exit code 0"));
}

#[test]
fn verify_failing_command() {
    let (_t, root) = implementing();
    std::fs::write(
        root.join("cister/config.toml"),
        "test_command = [\"sh\", \"-c\", \"echo boom; exit 3\"]\n",
    )
    .unwrap();
    let e = tools::verify(&root, None, 3).unwrap_err();
    assert!(e.contains("boom") && e.contains("exit code 3"), "{e}");
    assert!(root.join("cister/changes/c/verify.md").exists());
}

#[test]
fn next_at_verify_stage_names_the_tool() {
    let (_t, root) = implementing();
    let out = tools::next(&root, None).unwrap();
    assert!(out.contains("cister_verify"), "{out}");
    assert!(
        !out.contains(" -- ") && !out.contains("cister verify"),
        "{out}"
    );
}

#[test]
fn verify_output_is_not_rewritten() {
    let (_t, root) = implementing();
    std::fs::write(
        root.join("cister/config.toml"),
        "test_command = [\"sh\", \"-c\", \"echo cister approve; exit 1\"]\n",
    )
    .unwrap();
    let e = tools::verify(&root, None, 3).unwrap_err();
    assert!(e.contains("cister approve"), "{e}");
}

#[test]
fn verify_failure_leads_with_summary() {
    let (_t, root) = implementing();
    std::fs::write(
        root.join("cister/config.toml"),
        "test_command = [\"sh\", \"-c\", \"echo boom; exit 3\"]\n",
    )
    .unwrap();
    let e = tools::verify(&root, None, 3).unwrap_err();
    assert!(e.starts_with("verify: exit code 3"), "{e}");
}
