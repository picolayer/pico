//! Contract check: every line the real CLI wrote in our recordings must parse with the strict
//! `claude-codes` types. Our runtime parser is deliberately tolerant; this test is where protocol
//! drift shows up. Re-record fixtures with a new CLI version and run it.

#![allow(clippy::unwrap_used, reason = "tests and benchmarks should fail loudly")]

use claude_codes::ClaudeOutput;

#[test]
fn recorded_cli_output_matches_the_typed_protocol() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/claude");
    let mut checked = 0;
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        for (n, line) in std::fs::read_to_string(&path).unwrap().lines().enumerate() {
            let Some(json) = line.strip_prefix("<< ") else { continue };
            if let Err(e) = serde_json::from_str::<ClaudeOutput>(json) {
                panic!("{}:{}: {e}\n{json}", path.display(), n + 1);
            }
            checked += 1;
        }
    }
    assert!(checked >= 20, "only {checked} lines checked");
}

#[test]
fn the_tested_version_matches_the_protocol_model() {
    assert_eq!(
        pico_agents::claude::TESTED_VERSION,
        claude_codes::version::tested_cli_version(),
        "bump TESTED_VERSION together with claude-codes (see docs/claude-protocol.md)"
    );
}

#[test]
fn the_recordings_come_from_the_tested_version() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/claude");
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        let text = std::fs::read_to_string(&path).unwrap();
        let init = text.lines().find_map(|l| l.strip_prefix("<< ")).unwrap();
        let v: serde_json::Value = serde_json::from_str(init).unwrap();
        assert_eq!(
            v["claude_code_version"],
            pico_agents::claude::TESTED_VERSION,
            "{} was recorded with a different CLI; re-record it",
            path.display()
        );
    }
}
