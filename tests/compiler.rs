use serde_json::Value;
use std::{
    fs,
    io::Read,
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
const BRAND: &str = "examples/branded/brand.json";
// Ink 14212B and the deepened accent 836C2F, as each format writes them.
#[test]
fn draws_brand_colors_in_every_output() {
    let dir = tempdir().unwrap();
    let out = dir.path().to_str().unwrap();
    let p = run(&[
        "build",
        "examples/branded/tarnbeck.json",
        "-o",
        out,
        "--json",
    ]);
    let reply: Value = serde_json::from_slice(&p.stdout).unwrap();
    assert!(p.status.success(), "{reply}");
    assert_eq!(reply["brand"], "Tarnbeck Cycles");
    assert!(reply["warnings"].as_array().unwrap().is_empty());
    assert_eq!(reply["outputs"].as_array().unwrap().len(), 3);
    let html = fs::read_to_string(dir.path().join("tarnbeck.html")).unwrap();
    assert!(html.contains(r##"fill="#14212B""##) && html.contains(r##"fill="#F5F3EE""##));
    assert!(html.contains(r##"fill="#836C2F""##) && html.contains(r##"fill="#F2B632""##));
    assert!(!html.contains("092F3C"));
    // The secondary 2F8F96, deepened to read on paper, fills the highlight and positive bars.
    assert!(html.contains(r##"fill="#2A7981""##));

    let file = fs::File::open(dir.path().join("tarnbeck.pptx")).unwrap();
    let mut deck = zip::ZipArchive::new(file).unwrap();
    let mut slides = String::new();
    for i in 0..deck.len() {
        let mut part = deck.by_index(i).unwrap();
        if part.name().starts_with("ppt/slides/slide") {
            part.read_to_string(&mut slides).unwrap();
        }
    }
    for hex in ["14212B", "836C2F", "F5F3EE"] {
        assert!(slides.contains(&format!(r#"srgbClr val="{hex}""#)), "{hex}");
    }
    assert!(!slides.contains("092F3C"));

    let pdf = fs::read(dir.path().join("tarnbeck.pdf")).unwrap();
    let mut pages = String::new();
    for (at, _) in pdf.windows(7).enumerate().filter(|(_, w)| w == b"stream\n") {
        let mut text = String::new();
        if flate2::read::ZlibDecoder::new(&pdf[at + 7..])
            .read_to_string(&mut text)
            .is_ok()
        {
            pages += &text
        }
    }
    assert!(pages.contains("0.0784 0.1294 0.1686 rg"), "ink fill");
    assert!(pages.contains("0.5137 0.4235 0.1843 rg"), "accent fill");
    assert!(pages.contains("0.9608 0.9529 0.9333 rg 0 0 1280 720 re f"));
}
#[test]
fn brand_flag_wins_over_theme_and_theme_still_works() {
    let dir = tempdir().unwrap();
    let out = dir.path().to_str().unwrap();
    let args = ["build", "examples/start.json", "-f", "html", "-o", out];
    assert!(run(&args).status.success());
    let plain = fs::read_to_string(dir.path().join("start.html")).unwrap();
    assert!(plain.contains("112B5D") && !plain.contains("14212B"));
    assert!(
        run(&[&args[..], &["--brand", BRAND]].concat())
            .status
            .success()
    );
    let branded = fs::read_to_string(dir.path().join("start.html")).unwrap();
    assert!(branded.contains("14212B") && !branded.contains("112B5D"));
}
// One slide of each ground: a cover on ink, then a flow with tinted nodes on paper.
const FLOW: &str = r#""title":"t","slides":[{"kind":"cover","title":"t"},{"kind":"flow","title":"t","stages":[[{"label":"a","detail":"b"}],[{"label":"c"}]]}]"#;
const COLORS: &str = r##""colors":{"primary":"#f2b632","ink":"#14212b","paper":"#f5f3ee"}"##;
fn brand_named(name: &str, rest: &str) -> String {
    format!(r#"{{"brand":1,"name":"{name}",{rest}}}"#)
}
// Check a deck against a brand file with the given content. Returns the process and its JSON.
fn check_brand(raw: &str) -> (Output, Value) {
    let dir = tempdir().unwrap();
    let path = dir.path().join("brand.json");
    fs::write(&path, raw).unwrap();
    let p = run(&[
        "check",
        "examples/start.md",
        "--brand",
        path.to_str().unwrap(),
        "--json",
    ]);
    let reply: Value = serde_json::from_slice(&p.stdout).unwrap();
    assert_eq!(reply["ok"], p.status.success());
    assert_eq!(reply["command"], "check");
    (p, reply)
}
#[test]
fn refuses_what_the_brand_schema_refuses() {
    let full = brand_named(
        "n",
        &format!(
            r##"{COLORS},"$schema":"s","mark":{{"svg":"m.svg","svg_light":"l.svg","shapes":[{{"points":[[0,0],[100,0],[50,100]],"fill":"#2F8F96","alpha":0.5}},{{"points":[[0,0],[1,0],[1,1]]}}]}},"fonts":{{"display":{{"family":"f","file":"f.ttf"}},"mono":{{}}}},"voice":{{"default":"plain","mail":"short"}}"##
        ),
    );
    assert_eq!(check_brand(&full).1["ok"], true);
    assert_eq!(check_brand(&format!("\u{feff}{full}")).1["ok"], true);
    let tri = r#""points":[[0,0],[100,0],[50,100]]"#;
    let shapes = |list: &str| format!(r#""mark":{{"shapes":{list}}}"#);
    let with = |extra: &str| brand_named("n", &format!("{COLORS},{extra}"));
    let colors = |c: &str| brand_named("n", &format!(r#""colors":{c}"#));
    for (raw, reason) in [
        (format!(r#"{{"brand":2,"name":"n",{COLORS}}}"#), "must be 1"),
        (
            format!(r#"{{"brand":true,"name":"n",{COLORS}}}"#),
            "must be 1",
        ),
        (format!(r#"{{"brand":1,{COLORS}}}"#), "name is missing"),
        (brand_named(" ", COLORS), "name is missing"),
        (brand_named(r"\u001c\u001f \t", COLORS), "name is missing"),
        (
            with(r#""mark":{"svg":"\u001d\u001e"}"#),
            "mark.svg must be a path",
        ),
        (
            with(r#""mark":{"svg_light":"\u001c\u00a0"}"#),
            "mark.svg_light must be a path",
        ),
        (with(r#""logo":"x""#), "unknown brand key logo"),
        (with(r#""$schema":1"#), "$schema must be text"),
        (
            brand_named("n", r#""colors":[]"#),
            "colors must be an object",
        ),
        (
            colors(r##"{"primary":"gold","ink":"#14212b","paper":"#f5f3ee"}"##),
            "colors.primary must be a color",
        ),
        (
            colors(r##"{"primary":"#f2b632","ink":"#14212b"}"##),
            "colors.paper is missing",
        ),
        (
            colors(r##"{"primary":"#f2b632","ink":"#f5f3ee","paper":"#14212b"}"##),
            "ink must be darker",
        ),
        (
            colors(
                r##"{"primary":"#f2b632","ink":"#14212b","paper":"#f5f3ee","accent":"#000000"}"##,
            ),
            "unknown brand colors key accent",
        ),
        (with(r#""mark":null"#), "mark must be an object"),
        (with(r#""mark":"diamond""#), "mark must be an object"),
        (with(r#""mark":1"#), "mark must be an object"),
        (with(r#""mark":[]"#), "mark must be an object"),
        (
            with(r#""mark":{"logo":"x"}"#),
            "unknown brand mark key logo",
        ),
        (with(r#""mark":{"svg":" "}"#), "mark.svg must be a path"),
        (
            with(r#""mark":{"svg_light":3}"#),
            "mark.svg_light must be a path",
        ),
        (with(&shapes(r#""diamond""#)), "is a list of shapes"),
        (with(&shapes("[]")), "is a list of shapes"),
        (with(&shapes("[1]")), "a shape is an object"),
        (
            with(&shapes(&format!(r#"[{{{tri},"stroke":1}}]"#))),
            "unknown brand shape key stroke",
        ),
        (
            with(&shapes(r#"[{"points":[[0,0],[1,1]]}]"#)),
            "at least three points",
        ),
        (
            with(&shapes(r#"[{"fill":"accent"}]"#)),
            "at least three points",
        ),
        (
            with(&shapes(r#"[{"points":[[0,0],[1,1],[2,2,2]]}]"#)),
            "a point is two numbers",
        ),
        (
            with(&shapes(r#"[{"points":[[0,0],[1,1],["a",2]]}]"#)),
            "a point is two numbers",
        ),
        (
            with(&shapes(r#"[{"points":[[0,0],[1,1],[true,2]]}]"#)),
            "a point is two numbers",
        ),
        (
            with(&shapes(&format!(r#"[{{{tri},"fill":"gold"}}]"#))),
            "fill is accent",
        ),
        (
            with(&shapes(&format!(r#"[{{{tri},"alpha":2}}]"#))),
            "alpha is a number",
        ),
        (
            with(&shapes(&format!(r#"[{{{tri},"alpha":true}}]"#))),
            "alpha is a number",
        ),
        (with(r#""fonts":null"#), "fonts must be an object"),
        (with(r#""fonts":"Arial""#), "fonts must be an object"),
        (
            with(r#""fonts":{"title":{}}"#),
            "unknown brand fonts key title",
        ),
        (
            with(r#""fonts":{"display":"Arial"}"#),
            "fonts.display must be an object",
        ),
        (
            with(r#""fonts":{"body":{"weight":700}}"#),
            "unknown brand fonts.body key weight",
        ),
        (
            with(r#""fonts":{"mono":{"family":1}}"#),
            "fonts.mono.family must be text",
        ),
        (
            with(r#""fonts":{"mono":{"file":null}}"#),
            "fonts.mono.file must be text",
        ),
        (with(r#""voice":null"#), "voice must be an object"),
        (with(r#""voice":["plain"]"#), "voice must be an object"),
        (with(r#""voice":{"mail":1}"#), "voice.mail must be text"),
        ("[]".to_string(), "a brand file is a JSON object"),
        ("{".to_string(), "is not JSON"),
    ] {
        let (p, reply) = check_brand(&raw);
        assert!(!p.status.success(), "{raw}");
        assert!(
            reply["errors"][0].as_str().unwrap().contains(reason),
            "{reply}"
        );
    }
}
#[test]
fn refuses_brand_paths_that_are_not_small_regular_files() {
    let dir = tempdir().unwrap();
    let big = dir.path().join("big.json");
    fs::write(&big, " ".repeat(1024 * 1024 + 1)).unwrap();
    let here = dir.path().to_str().unwrap();
    let mut cases = vec![
        (here, "is not a file"),
        ("missing.json", "is not a file"),
        (big.to_str().unwrap(), "is larger than 1 MB"),
    ];
    if cfg!(unix) {
        cases.extend([
            ("/dev/zero", "is not a file"),
            ("/dev/null", "is not a file"),
        ]);
    }
    for (path, reason) in cases {
        let started = std::time::Instant::now();
        let p = run(&["check", "examples/start.md", "--brand", path, "--json"]);
        assert!(!p.status.success(), "{path}");
        assert!(started.elapsed().as_secs() < 5, "{path} was read");
        let reply: Value = serde_json::from_slice(&p.stdout).unwrap();
        assert!(
            reply["errors"][0].as_str().unwrap().contains(reason),
            "{reply}"
        );
    }
}
#[test]
fn source_brand_is_a_relative_path_and_the_flag_wins() {
    let dir = tempdir().unwrap();
    fs::create_dir(dir.path().join("talks")).unwrap();
    fs::write(
        dir.path().join("shared.json"),
        brand_named("Shared", COLORS),
    )
    .unwrap();
    let flag = dir.path().join("flag.json");
    fs::write(&flag, brand_named("Flag", COLORS)).unwrap();
    let source = dir.path().join("talks/deck.json");
    let check = |brand: &str, extra: &[&str]| {
        fs::write(&source, format!(r#"{{"brand":{brand},{FLOW}}}"#)).unwrap();
        let p = run(&[&["check", source.to_str().unwrap(), "--json"], extra].concat());
        let reply: Value = serde_json::from_slice(&p.stdout).unwrap();
        assert_eq!(reply["ok"], p.status.success());
        reply
    };
    let with_flag = ["--brand", flag.to_str().unwrap()];
    // A path may climb out of the source's folder, so one file serves several projects.
    assert_eq!(check(r#""../shared.json""#, &[])["brand"], "Shared");
    assert_eq!(check(r#""../shared.json""#, &with_flag)["brand"], "Flag");
    let absolute = format!("{:?}", dir.path().join("shared.json"));
    for (brand, reason) in [
        (absolute.as_str(), "not an absolute one"),
        (r#""""#, "must be a path"),
        (r#""  ""#, "must be a path"),
        ("null", "invalid deck JSON"),
        ("7", "invalid deck JSON"),
    ] {
        for extra in [&[][..], &with_flag] {
            let reply = check(brand, extra);
            assert!(
                reply["errors"][0].as_str().unwrap().contains(reason),
                "{reply}"
            );
        }
    }
}
// WCAG 2 contrast between two RRGGBB colors, worked out apart from the compiler.
fn contrast(a: &str, b: &str) -> f64 {
    let light = |c: &str| {
        let part = |i| {
            let v = u8::from_str_radix(&c[i..i + 2], 16).unwrap() as f64 / 255.;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * part(0) + 0.7152 * part(2) + 0.0722 * part(4) + 0.05
    };
    light(a).max(light(b)) / light(a).min(light(b))
}
// Build the two-slide flow deck as HTML under a brand. Returns the process and the HTML.
fn build_flow(colors: &str, json: bool) -> (Output, String) {
    let dir = tempdir().unwrap();
    let brand = dir.path().join("brand.json");
    fs::write(&brand, brand_named("n", colors)).unwrap();
    let source = dir.path().join("deck.json");
    fs::write(&source, format!("{{{FLOW}}}")).unwrap();
    let mut args = vec!["build", source.to_str().unwrap(), "-f", "html", "--brand"];
    args.extend([brand.to_str().unwrap(), "-o", dir.path().to_str().unwrap()]);
    if json {
        args.push("--json")
    }
    let p = run(&args);
    assert!(p.status.success());
    (p, fs::read_to_string(dir.path().join("deck.html")).unwrap())
}
#[test]
fn pales_the_tint_until_ink_reads_on_it() {
    let colors = r##""colors":{"primary":"#000000","ink":"#757575","paper":"#FFFFFF"}"##;
    let (p, html) = build_flow(colors, true);
    let reply: Value = serde_json::from_slice(&p.stdout).unwrap();
    assert!(reply["warnings"].as_array().unwrap().is_empty(), "{reply}");
    // A fifth of the way from paper to primary would be CCCCCC, where this ink reads at 2.9:1.
    assert!(contrast("757575", "CCCCCC") < 4.5 && !html.contains("CCCCCC"));
    let grounds: Vec<&str> = html
        .split(r##"<rect "##)
        .skip(1)
        .map(|rect| rect.split_once(r##"fill="#"##).unwrap().1)
        .map(|fill| &fill[..6])
        .filter(|fill| *fill != "757575")
        .collect();
    assert_eq!(grounds.len(), 2, "the paper slide and the tinted node");
    for ground in grounds {
        assert!(contrast("757575", ground) >= 4.5, "{ground}");
    }
}
#[test]
fn warns_when_ink_and_paper_are_close() {
    let colors = r##""colors":{"primary":"#f2b632","ink":"#777777","paper":"#888888"}"##;
    let (p, _) = build_flow(colors, true);
    let reply: Value = serde_json::from_slice(&p.stdout).unwrap();
    assert_eq!(reply["ok"], true);
    let warning = reply["warnings"][0].as_str().unwrap();
    assert!(warning.contains("ink on paper") && warning.contains("below 4.5:1"));
    let (p, _) = build_flow(colors, false);
    let stderr = String::from_utf8_lossy(&p.stderr);
    assert!(
        stderr.contains("deckframe: warning: ink on paper"),
        "{stderr}"
    );
}
