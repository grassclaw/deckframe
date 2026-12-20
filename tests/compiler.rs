use serde_json::Value;
use std::{
    fs,
    process::{Command, Output},
};
use tempfile::tempdir;

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_deckframe"))
        .args(args)
        .output()
        .unwrap()
}
fn bad(raw: &str, reason: &str) {
    let dir = tempdir().unwrap();
    let src = dir.path().join("test.json");
    fs::write(&src, raw).unwrap();
    let out = dir.path().join("out");
    let p = run(&[
        "build",
        src.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--json",
    ]);
    assert!(!p.status.success());
    let reply: Value = serde_json::from_slice(&p.stdout).unwrap();
    assert!(reply["error"].as_str().unwrap().contains(reason), "{reply}");
    assert_eq!(reply["ok"], false);
    assert_eq!(reply["errors"][0], reply["error"]);
    assert!(!out.exists());
}
#[test]
fn rejects_overflow() {
    bad(
        &format!(
            r#"{{"title":"test","slides":[{{"kind":"list","title":"{}","items":[]}}]}}"#,
            "Wide".repeat(50)
        ),
        "does not fit",
    )
}
#[test]
fn rejects_incorrect_keys() {
    bad(
        r#"{"title":"test","slides":[{"kind":"cover","title":"t","tilte":"ignored?"}]}"#,
        "unknown field",
    )
}
#[test]
fn rejects_invalid_ranges() {
    bad(
        r#"{"title":"test","slides":[{"kind":"timeline","title":"t","ticks":["a","b"],"rows":[{"label":"x","start":2,"end":1}]}]}"#,
        "start <= end",
    )
}
#[test]
fn rejects_ambiguous_connections() {
    bad(
        r#"{"title":"test","slides":[{"kind":"flow","title":"t","stages":[[{"label":"a"},{"label":"b"}],[{"label":"x"},{"label":"y"},{"label":"z"}]]}]}"#,
        "single junction",
    )
}
#[test]
fn rejects_outside_asset() {
    let dir = tempdir().unwrap();
    fs::create_dir(dir.path().join("src")).unwrap();
    fs::write(dir.path().join("outside.jpg"), b"never decode this").unwrap();
    let path = dir.path().join("src/sample.json");
    fs::write(&path,r#"{"title":"t","slides":[{"title":"t","kind":"cover","image":"../outside.jpg","alt":"bad path"}]}"#).unwrap();
    let p = run(&["check", path.to_str().unwrap()]);
    assert!(!p.status.success());
    assert!(String::from_utf8_lossy(&p.stderr).contains("inside the source"));
}
#[test]
fn html_escapes_input_and_strips_notes() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("sample.md");
    fs::write(&path, "# <script>alert(1)</script>\n> private memo\n").unwrap();
    let out = run(&[
        "build",
        path.to_str().unwrap(),
        "--no-notes",
        "-f",
        "html",
        "-o",
        dir.path().to_str().unwrap(),
    ]);
    assert!(out.status.success());
    let html = fs::read_to_string(dir.path().join("sample.html")).unwrap();
    assert!(html.contains("&lt;script&gt;"));
    assert!(!html.contains("private memo") && !html.contains("<script>alert"));
    assert!(!dir.path().join("sample.pptx").exists());
}
#[test]
fn refuses_to_clobber_source() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("talk.md");
    fs::write(&path, "original").unwrap();
    assert!(!run(&["init", path.to_str().unwrap()]).status.success());
    assert_eq!(fs::read_to_string(path).unwrap(), "original")
}
#[test]
fn resolves_images_beside_a_bare_source_name() {
    let output = Command::new(env!("CARGO_BIN_EXE_deckframe"))
        .current_dir("examples")
        .args(["check", "handoff.json", "--json"])
        .output()
        .unwrap();
    let result: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(output.status.success(), "{result}");
    assert_eq!(result["builds"], 18);
}

#[test]
fn handles_path_with_spaces() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("a new deck.json");
    assert!(run(&["init", path.to_str().unwrap()]).status.success());
    let check = run(&["check", path.to_str().unwrap(), "--json"]);
    assert!(check.status.success());
    let data: Value = serde_json::from_slice(&check.stdout).unwrap();
    assert_eq!(data["builds"], 4);
}
#[test]
fn json_reports_the_shared_fields() {
    let p = run(&["check", "examples/start.json", "--json"]);
    let reply: Value = serde_json::from_slice(&p.stdout).unwrap();
    assert!(p.status.success(), "{reply}");
    assert_eq!(reply["tool"], "deckframe");
    assert_eq!(reply["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(reply["command"], "check");
    assert_eq!(reply["ok"], true);
    assert_eq!(reply["slides"], 2);
    for list in ["errors", "warnings", "outputs"] {
        assert!(reply[list].as_array().unwrap().is_empty(), "{reply}");
    }
    let dir = tempdir().unwrap();
    let path = dir.path().join("new.json");
    let p = run(&["init", path.to_str().unwrap(), "--json"]);
    let reply: Value = serde_json::from_slice(&p.stdout).unwrap();
    assert_eq!(reply["command"], "init");
    assert_eq!(reply["outputs"][0], path.to_str().unwrap());
}
