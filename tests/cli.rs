use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::tempdir;

#[test]
fn exits_0_on_match_1_on_no_match_and_searches_recursively() {
    Command::cargo_bin("cli-grep")
        .unwrap()
        .args(["-i", "rust"])
        .write_stdin("Hello Rust\n")
        .assert()
        .code(0)
        .stdout("Hello Rust\n");

    Command::cargo_bin("cli-grep")
        .unwrap()
        .args(["nomatch"])
        .write_stdin("Hello Rust\n")
        .assert()
        .code(1);

    let dir = tempdir().unwrap();
    let sub = dir.path().join("nested");
    std::fs::create_dir(&sub).unwrap();
    std::fs::write(sub.join("a.txt"), "alpha\ntarget_hit\n").unwrap();

    Command::cargo_bin("cli-grep")
        .unwrap()
        .args(["-rn", "target_hit", dir.path().to_str().unwrap()])
        .assert()
        .code(0)
        .stdout(predicate::str::contains("a.txt:2:target_hit"));
}
