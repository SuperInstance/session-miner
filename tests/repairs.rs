use std::path::PathBuf;
use std::process::Command;

/// A scratch HOME holding one session, and the output of one subcommand.
fn run(name: &str, lines: &[String], cmd: &str) -> (bool, String) {
    let home: PathBuf =
        std::env::temp_dir().join(format!("sm-repairs-{name}-{}", std::process::id()));
    let dir = home.join(".openclaw/agents/main/sessions");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join(format!("{name}-{}.jsonl", std::process::id())),
        lines.join("\n"),
    )
    .unwrap();
    let mut c = Command::new(env!("CARGO_BIN_EXE_session-miner"));
    c.arg(cmd).env("HOME", &home).env("COLUMNS", "200");
    let out = c.output().unwrap();
    std::fs::remove_dir_all(&home).ok();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

fn call(ts: &str, args: &str) -> String {
    format!(
        r#"{{"type":"message","timestamp":"{ts}","message":{{"role":"assistant","content":[{{"type":"toolCall","name":"exec","arguments":{args}}}]}}}}"#
    )
}

#[test]
fn object_arguments_give_commands() {
    let l = call("2026-06-01T10:00:00Z", r#"{"command":"cargo build"}"#);
    let (ok, out) = run("object", &[l], "tools");
    assert!(ok);
    assert!(out.contains("cargo build"), "{out}");
}

#[test]
fn long_non_ascii_text_does_not_panic() {
    let text = "é€漢".repeat(200);
    let l = call(
        "2026-06-01T10:00:00Z",
        &format!(r#"{{"command":"echo {text}"}}"#),
    );
    let e = format!(
        r#"{{"type":"message","message":{{"role":"toolResult","toolName":"exec","isError":true,"content":[{{"type":"text","text":"x{text}"}}]}}}}"#
    );
    let lines: Vec<String> = (0..5).flat_map(|_| [l.clone(), e.clone()]).collect();
    for cmd in ["tools", "errors", "recommendations"] {
        let (ok, out) = run("utf8", &lines, cmd);
        assert!(ok, "{cmd}");
        assert!(out.contains('漢'), "{cmd}: {out}");
    }
}

#[test]
fn events_count_in_their_own_hour() {
    let s = r#"{"type":"session","timestamp":"2026-06-01T01:00:00Z"}"#.to_string();
    let l = call("2026-06-01T17:00:00Z", r#"{"command":"ls"}"#);
    let (ok, out) = run("hours", &[s, l], "timeline");
    assert!(ok);
    assert!(out.contains("17:00 "), "{out}");
}
