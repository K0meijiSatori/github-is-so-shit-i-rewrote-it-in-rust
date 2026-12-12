use std::process::Command;

fn cli(args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_ghrs"))
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{args:?} {:?}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn respects_the_last_words_for_exactly_one_command() {
    assert_eq!(
        cli(&["classic"]),
        "TRASH VS GARBAGE -> 各位别浪费 Token 了，洗洗睡吧。\n"
    );
}

#[test]
fn demo_preserves_both_spaces_and_the_entire_problem() {
    let text = cli(&[]);
    for line in [
        "Minecraft  Edition",
        r#"{"worldHeight":384}"#,
        "剩余 0 Token",
        "1050 FPS",
        "整个 GitHub 太狗屎了",
        env!("CARGO_PKG_REPOSITORY"),
    ] {
        assert!(text.contains(line), "missing {line}");
    }
}

#[test]
fn reads_its_own_source_offline() {
    assert_eq!(
        cli(&["repo", "src/main.rs"]).trim_end(),
        include_str!("../src/main.rs").trim_end()
    );
    assert!(cli(&["repo"]).contains("README.md"));
}

#[test]
fn issues_have_replies() {
    assert!(cli(&["issues"]).contains("#3"));
    assert!(cli(&["issue", "3"]).contains("你现在就在看"));
}

#[test]
fn infinite_progress_is_bounded() {
    let log = cli(&["actions", "32"]);
    assert_eq!(log.matches("重开 #1").count(), 32);
    assert!(log.contains("★ 32 · 1 Open"));
}

#[test]
fn fails_cleanly_on_invalid_inputs() {
    for args in [
        vec!["issue", "0"],
        vec!["issue", "-1"],
        vec!["actions", "33"],
        vec!["actions", "0"],
        vec!["repo", "../README.md"],
        vec!["push"],
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_ghrs"))
            .args(args)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2));
        assert!(out.stdout.is_empty() && !out.stderr.is_empty());
    }
}
