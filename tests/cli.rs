use std::fs;

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;

/// Create a projj command with home directory override.
fn projj_cmd(home: &std::path::Path) -> Command {
    let mut cmd = Command::cargo_bin("projj").unwrap();
    cmd.env("PROJJ_HOME", home);
    cmd
}

/// Convert path to forward slashes for TOML (Windows backslashes break TOML parsing).
fn toml_path(path: &std::path::Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// Create a temp config dir with a `config.toml` and return the dir.
fn setup_config(base_dir: &std::path::Path) -> TempDir {
    let config_dir = tempfile::tempdir().unwrap();
    let config_content = format!(
        r#"base = "{}"
platform = "github.com"

[tasks]
hello = "echo hello"

[[hooks]]
event = "post_add"
tasks = ["true"]
"#,
        toml_path(base_dir)
    );
    fs::write(config_dir.path().join("config.toml"), config_content).unwrap();
    config_dir
}

/// Create a fake repo structure: base/host/owner/repo/.git
fn create_repo(base: &std::path::Path, host: &str, owner: &str, repo: &str) {
    let repo_path = base.join(host).join(owner).join(repo).join(".git");
    fs::create_dir_all(repo_path).unwrap();
}

// ── projj list ──

#[test]
fn test_list_raw() {
    let base = tempfile::tempdir().unwrap();
    create_repo(base.path(), "github.com", "popomore", "projj");
    create_repo(base.path(), "github.com", "SeeleAI", "agent");

    let config_dir = setup_config(base.path());
    // HOME needs to be parent of .projj
    let home = tempfile::tempdir().unwrap();
    let projj_dir = home.path().join(".projj");
    fs::create_dir_all(&projj_dir).unwrap();
    fs::copy(
        config_dir.path().join("config.toml"),
        projj_dir.join("config.toml"),
    )
    .unwrap();

    projj_cmd(home.path())
        .args(["list", "--raw"])
        .assert()
        .success()
        .stdout(predicate::str::contains("popomore").and(predicate::str::contains("projj")))
        .stdout(predicate::str::contains("SeeleAI").and(predicate::str::contains("agent")));
}

#[test]
fn test_list_pretty() {
    let base = tempfile::tempdir().unwrap();
    create_repo(base.path(), "github.com", "popomore", "projj");

    let home = tempfile::tempdir().unwrap();
    let projj_dir = home.path().join(".projj");
    fs::create_dir_all(&projj_dir).unwrap();
    let config_content = format!(
        "base = \"{}\"\nplatform = \"github.com\"\n",
        toml_path(base.path())
    );
    fs::write(projj_dir.join("config.toml"), config_content).unwrap();

    projj_cmd(home.path())
        .args(["list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("popomore/projj"))
        .stdout(predicate::str::contains("Total: 1 repositories"));
}

// ── projj find ──

#[test]
fn test_find_single_match() {
    let base = tempfile::tempdir().unwrap();
    create_repo(base.path(), "github.com", "popomore", "projj");

    let home = tempfile::tempdir().unwrap();
    let projj_dir = home.path().join(".projj");
    fs::create_dir_all(&projj_dir).unwrap();
    let config_content = format!(
        "base = \"{}\"\nplatform = \"github.com\"\n",
        toml_path(base.path())
    );
    fs::write(projj_dir.join("config.toml"), config_content).unwrap();

    projj_cmd(home.path())
        .args(["find", "projj"])
        .assert()
        .success()
        .stdout(predicate::str::contains("popomore").and(predicate::str::contains("projj")));
}

#[test]
fn test_find_no_match() {
    let base = tempfile::tempdir().unwrap();
    create_repo(base.path(), "github.com", "popomore", "projj");

    let home = tempfile::tempdir().unwrap();
    let projj_dir = home.path().join(".projj");
    fs::create_dir_all(&projj_dir).unwrap();
    let config_content = format!(
        "base = \"{}\"\nplatform = \"github.com\"\n",
        toml_path(base.path())
    );
    fs::write(projj_dir.join("config.toml"), config_content).unwrap();

    projj_cmd(home.path())
        .args(["find", "nonexistent"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("No repository found"));
}

// ── projj run ──

#[test]
fn test_run_inline_command() {
    let home = tempfile::tempdir().unwrap();
    let projj_dir = home.path().join(".projj");
    fs::create_dir_all(&projj_dir).unwrap();
    let config_content = "base = \"/tmp\"\nplatform = \"github.com\"\n";
    fs::write(projj_dir.join("config.toml"), config_content).unwrap();

    projj_cmd(home.path())
        .args(["run", "echo hello-projj"])
        .assert()
        .success()
        .stdout(predicate::str::contains("hello-projj"));
}

#[test]
fn test_run_named_script() {
    let base = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let projj_dir = home.path().join(".projj");
    fs::create_dir_all(&projj_dir).unwrap();
    let config_content = format!(
        "base = \"{}\"\nplatform = \"github.com\"\n\n[tasks]\nhello = \"echo from-script\"\n",
        toml_path(base.path())
    );
    fs::write(projj_dir.join("config.toml"), config_content).unwrap();

    projj_cmd(home.path())
        .args(["run", "hello"])
        .assert()
        .success()
        .stdout(predicate::str::contains("from-script"));
}

#[test]
fn test_run_all() {
    let base = tempfile::tempdir().unwrap();
    create_repo(base.path(), "github.com", "a", "repo1");
    create_repo(base.path(), "github.com", "b", "repo2");

    let home = tempfile::tempdir().unwrap();
    let projj_dir = home.path().join(".projj");
    fs::create_dir_all(&projj_dir).unwrap();
    let config_content = format!(
        "base = \"{}\"\nplatform = \"github.com\"\n",
        toml_path(base.path())
    );
    fs::write(projj_dir.join("config.toml"), config_content).unwrap();

    projj_cmd(home.path())
        .args(["run", "echo hi", "--all"])
        .assert()
        .success()
        .stderr(predicate::str::contains("[1/2]"))
        .stderr(predicate::str::contains("[2/2]"));
}

#[test]
fn test_run_all_with_match() {
    let base = tempfile::tempdir().unwrap();
    create_repo(base.path(), "github.com", "teamA", "repo1");
    create_repo(base.path(), "github.com", "teamB", "repo2");

    let home = tempfile::tempdir().unwrap();
    let projj_dir = home.path().join(".projj");
    fs::create_dir_all(&projj_dir).unwrap();
    let config_content = format!(
        "base = \"{}\"\nplatform = \"github.com\"\n",
        toml_path(base.path())
    );
    fs::write(projj_dir.join("config.toml"), config_content).unwrap();

    projj_cmd(home.path())
        .args(["run", "echo hi", "--all", "--match", "teamA"])
        .assert()
        .success()
        .stderr(predicate::str::contains("[1/1]"))
        .stderr(predicate::str::contains("teamA/repo1"));
}

#[test]
fn test_run_invalid_match_regex() {
    let home = tempfile::tempdir().unwrap();
    let projj_dir = home.path().join(".projj");
    fs::create_dir_all(&projj_dir).unwrap();
    let config_content = "base = \"/tmp\"\nplatform = \"github.com\"\n";
    fs::write(projj_dir.join("config.toml"), config_content).unwrap();

    projj_cmd(home.path())
        .args(["run", "echo hi", "--all", "--match", "[invalid"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("Invalid --match pattern"));
}

// ── projj (no config) ──

#[test]
fn test_no_config() {
    let home = tempfile::tempdir().unwrap();

    projj_cmd(home.path())
        .args(["list"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("projj init"));
}

// ── projj shell-setup ──

#[test]
fn test_shell_setup_zsh() {
    Command::cargo_bin("projj")
        .unwrap()
        .args(["shell-setup", "zsh"])
        .assert()
        .success()
        .stdout(predicate::str::contains("compdef _projj projj"))
        .stdout(predicate::str::contains("p() {"));
}

#[test]
fn test_shell_setup_bash() {
    Command::cargo_bin("projj")
        .unwrap()
        .args(["shell-setup", "bash"])
        .assert()
        .success()
        .stdout(predicate::str::contains("p() {"));
}

#[test]
fn test_shell_setup_fish() {
    Command::cargo_bin("projj")
        .unwrap()
        .args(["shell-setup", "fish"])
        .assert()
        .success()
        .stdout(predicate::str::contains("function p"));
}

// ── projj --help / --version ──

#[test]
fn test_help() {
    Command::cargo_bin("projj")
        .unwrap()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("Manage git repositories"));
}

#[test]
fn test_version() {
    Command::cargo_bin("projj")
        .unwrap()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::starts_with("projj "));
}

// ── projj add (existing repo) ──

#[test]
fn test_add_existing_repo() {
    let base = tempfile::tempdir().unwrap();
    create_repo(base.path(), "github.com", "popomore", "projj");

    let home = tempfile::tempdir().unwrap();
    let projj_dir = home.path().join(".projj");
    fs::create_dir_all(&projj_dir).unwrap();
    let config_content = format!(
        "base = \"{}\"\nplatform = \"github.com\"\n",
        toml_path(base.path())
    );
    fs::write(projj_dir.join("config.toml"), config_content).unwrap();

    projj_cmd(home.path())
        .args(["add", "popomore/projj"])
        .assert()
        .success()
        .stderr(predicate::str::contains("already exists"));
}

// ── projj add (clone) ──

#[test]
fn test_add_shallow_clone_runs_post_add_hook() {
    assert_add_shallow_clone(false);
}

#[test]
fn test_add_shallow_clone_with_separate_git_dir() {
    assert_add_shallow_clone(true);
}

fn assert_add_shallow_clone(separate_git_dir: bool) {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("source repo");
    fs::create_dir(&src).unwrap();
    let git = || {
        let mut cmd = Command::new("git");
        cmd.current_dir(&src)
            .env("GIT_CONFIG_GLOBAL", tmp.path().join("empty-gitconfig"))
            .env("GIT_CONFIG_NOSYSTEM", "1");
        cmd
    };
    git().arg("init").assert().success();
    for message in ["first commit", "second commit"] {
        git()
            .args([
                "-c",
                "user.name=Projj Test",
                "-c",
                "user.email=projj@example.invalid",
                "commit",
                "--allow-empty",
                "-m",
                message,
            ])
            .assert()
            .success();
    }
    git()
        .args(["rev-list", "--count", "HEAD"])
        .assert()
        .success()
        .stdout(predicate::eq("2").trim());

    let base = tmp.path().join("base");
    let projj_dir = tmp.path().join(".projj");
    fs::create_dir(&projj_dir).unwrap();
    fs::write(
        projj_dir.join("config.toml"),
        format!(
            r#"base = "{}"

[[hooks]]
event = "post_add"
tasks = ["git rev-list --count HEAD > post-add-count"]
"#,
            toml_path(&base)
        ),
    )
    .unwrap();

    // Projj keeps the URL's host/owner/repo layout; Git rewrites the transport
    // for this process only. file:// makes Git honor --depth for a local source.
    let url = "https://example.invalid/owner/repo.git";
    let prefix = if cfg!(windows) { "file:///" } else { "file://" };
    let rewrite = format!("url.{prefix}{}.insteadOf", toml_path(&src));
    let mut add = projj_cmd(tmp.path());
    // A Git pre-commit hook can export an index path for its own checkout.
    add.env_remove("GIT_INDEX_FILE");
    add.env("GIT_CONFIG_GLOBAL", tmp.path().join("empty-gitconfig"))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_COUNT", "1")
        .env("GIT_CONFIG_KEY_0", rewrite)
        .env("GIT_CONFIG_VALUE_0", url)
        .args(["add", url, "--", "--depth", "1"]);
    if separate_git_dir {
        add.arg("--separate-git-dir")
            .arg(tmp.path().join("git data"));
    }
    add.assert().success();

    let target = base.join("example.invalid/owner/repo");
    if separate_git_dir {
        assert!(target.join(".git").is_file());
    }
    projj_cmd(tmp.path())
        .args(["list", "--raw"])
        .assert()
        .success()
        .stdout(predicate::str::contains("example.invalid/owner/repo"));
    git()
        .current_dir(&target)
        .args(["rev-list", "--count", "HEAD"])
        .assert()
        .success()
        .stdout(predicate::eq("1").trim());
    let hook_count = fs::read_to_string(target.join("post-add-count")).unwrap();
    assert_eq!(hook_count.trim(), "1");
}

#[cfg(unix)]
#[test]
fn test_add_git_help_success_does_not_run_post_add() {
    let tmp = tempfile::tempdir().unwrap();
    let base = tmp.path().join("base");
    let projj_dir = tmp.path().join(".projj");
    fs::create_dir(&projj_dir).unwrap();
    fs::write(
        projj_dir.join("config.toml"),
        format!(
            r#"base = "{}"

[[hooks]]
event = "post_add"
tasks = ["touch post-add-ran"]
"#,
            toml_path(&base)
        ),
    )
    .unwrap();

    // Use Git's real help path with a deterministic viewer that exits zero.
    let mut help = std::process::Command::new("git");
    help.args(["clone", "--help"])
        .env("GIT_MAN_VIEWER", "projj-test")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", tmp.path().join("empty-gitconfig"))
        .env("GIT_CONFIG_COUNT", "1")
        .env("GIT_CONFIG_KEY_0", "man.projj-test.cmd")
        .env("GIT_CONFIG_VALUE_0", "true");
    assert!(help.output().unwrap().status.success());

    let mut add = projj_cmd(tmp.path());
    add.current_dir(tmp.path())
        .envs(help.get_envs().map(|(key, value)| (key, value.unwrap())))
        .env("GIT_ALLOW_PROTOCOL", "")
        .args(["add", "owner/repo", "--", "--help"]);
    let result = add.output().unwrap();
    assert!(!tmp.path().join("post-add-ran").exists());
    assert!(!base.join("github.com/owner/repo").exists());
    assert!(!result.status.success());
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(!stderr.contains("Added"), "{stderr}");
    assert!(
        stderr.contains("did not create a Git working tree"),
        "{stderr}"
    );
}

#[test]
fn test_add_rejects_bare_and_mirror_clones() {
    let tmp = tempfile::tempdir().unwrap();
    let base = tmp.path().join("base");
    let projj_dir = tmp.path().join(".projj");
    fs::create_dir(&projj_dir).unwrap();
    fs::write(
        projj_dir.join("config.toml"),
        format!("base = \"{}\"\n", toml_path(&base)),
    )
    .unwrap();

    for flag in ["--bare", "--mirror"] {
        projj_cmd(tmp.path())
            .env("GIT_ALLOW_PROTOCOL", "")
            .args(["add", "owner/repo", "--", flag])
            .assert()
            .failure()
            .stderr(predicate::str::contains(
                "does not support bare or mirror clones",
            ))
            .stderr(predicate::str::contains("Added").not());
        assert!(!base.exists());
    }
}

// ── projj add (local move) ──

#[cfg(unix)]
#[test]
fn test_add_local_repo() {
    let base = tempfile::tempdir().unwrap();
    let local = tempfile::tempdir().unwrap();

    // Create a fake local git repo with remote
    let repo_dir = local.path().join("myrepo");
    fs::create_dir_all(repo_dir.join(".git")).unwrap();
    // Create a minimal git config with remote
    fs::create_dir_all(repo_dir.join(".git")).unwrap();
    fs::write(
        repo_dir.join(".git/config"),
        "[remote \"origin\"]\n\turl = git@github.com:testowner/testrepo.git\n",
    )
    .unwrap();
    // git config --get needs a proper git repo, so init it
    std::process::Command::new("git")
        .args(["init"])
        .current_dir(&repo_dir)
        .output()
        .unwrap();
    std::process::Command::new("git")
        .args([
            "remote",
            "add",
            "origin",
            "git@github.com:testowner/testrepo.git",
        ])
        .current_dir(&repo_dir)
        .output()
        .unwrap();

    let home = tempfile::tempdir().unwrap();
    let projj_dir = home.path().join(".projj");
    fs::create_dir_all(&projj_dir).unwrap();
    let config_content = format!(
        "base = \"{}\"\nplatform = \"github.com\"\n",
        toml_path(base.path())
    );
    fs::write(projj_dir.join("config.toml"), config_content).unwrap();

    projj_cmd(home.path())
        .arg("add")
        .arg(&repo_dir)
        .args(["--", "--depth", "1"])
        .assert()
        .failure()
        .stderr(predicate::str::contains(
            "Arguments after -- are only supported when cloning",
        ));
    assert!(repo_dir.exists());

    projj_cmd(home.path())
        .args(["add", &repo_dir.to_string_lossy()])
        .assert()
        .success()
        .stderr(predicate::str::contains("Moving"))
        .stderr(predicate::str::contains("Added"));

    // Original should be moved
    assert!(!repo_dir.exists());
    // Target should exist
    assert!(
        base.path()
            .join("github.com")
            .join("testowner")
            .join("testrepo")
            .join(".git")
            .exists()
    );
}

// ── projj list (multiple bases) ──

#[test]
fn test_list_multiple_bases() {
    let base1 = tempfile::tempdir().unwrap();
    let base2 = tempfile::tempdir().unwrap();
    create_repo(base1.path(), "github.com", "a", "repo1");
    create_repo(base2.path(), "gitlab.com", "b", "repo2");

    let home = tempfile::tempdir().unwrap();
    let projj_dir = home.path().join(".projj");
    fs::create_dir_all(&projj_dir).unwrap();
    let config_content = format!(
        "base = [\"{}\", \"{}\"]\nplatform = \"github.com\"\n",
        toml_path(base1.path()),
        toml_path(base2.path())
    );
    fs::write(projj_dir.join("config.toml"), config_content).unwrap();

    // Pretty list should show group headers
    projj_cmd(home.path())
        .args(["list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("a/repo1"))
        .stdout(predicate::str::contains("b/repo2"))
        .stdout(predicate::str::contains("Total: 2 repositories"));

    // Raw list
    projj_cmd(home.path())
        .args(["list", "--raw"])
        .assert()
        .success()
        .stdout(predicate::str::contains("repo1"))
        .stdout(predicate::str::contains("repo2"));
}

// ── projj find (case insensitive) ──

#[test]
fn test_find_case_insensitive() {
    let base = tempfile::tempdir().unwrap();
    create_repo(base.path(), "github.com", "Owner", "MyRepo");

    let home = tempfile::tempdir().unwrap();
    let projj_dir = home.path().join(".projj");
    fs::create_dir_all(&projj_dir).unwrap();
    let config_content = format!(
        "base = \"{}\"\nplatform = \"github.com\"\n",
        toml_path(base.path())
    );
    fs::write(projj_dir.join("config.toml"), config_content).unwrap();

    projj_cmd(home.path())
        .args(["find", "myrepo"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Owner").and(predicate::str::contains("MyRepo")));
}

// ── projj add with hooks ──

#[test]
fn test_add_existing_skips_hooks() {
    let base = tempfile::tempdir().unwrap();
    create_repo(base.path(), "github.com", "popomore", "projj");

    let home = tempfile::tempdir().unwrap();
    let projj_dir = home.path().join(".projj");
    fs::create_dir_all(&projj_dir).unwrap();
    let config_content = format!(
        "base = \"{}\"\nplatform = \"github.com\"\n",
        toml_path(base.path())
    );
    fs::write(projj_dir.join("config.toml"), config_content).unwrap();

    projj_cmd(home.path())
        .args(["add", "popomore/projj"])
        .assert()
        .success()
        .stderr(predicate::str::contains("already exists"));
}

// ── projj run with hooks dir ──

#[cfg(unix)]
#[test]
fn test_run_from_tasks_dir() {
    let home = tempfile::tempdir().unwrap();
    let projj_dir = home.path().join(".projj");
    let tasks_dir = projj_dir.join("tasks");
    fs::create_dir_all(&tasks_dir).unwrap();

    // Create a task script
    let script_path = tasks_dir.join("greet");
    fs::write(&script_path, "#!/bin/bash\necho hello-from-hook").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&script_path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    let config_content = "base = \"/tmp\"\nplatform = \"github.com\"\n";
    fs::write(projj_dir.join("config.toml"), config_content).unwrap();

    projj_cmd(home.path())
        .args(["run", "greet"])
        .assert()
        .success()
        .stdout(predicate::str::contains("hello-from-hook"));
}

// ── no config for various commands ──

#[test]
fn test_no_config_find() {
    let home = tempfile::tempdir().unwrap();
    projj_cmd(home.path())
        .args(["find", "foo"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("projj init"));
}

#[test]
fn test_no_config_add() {
    let home = tempfile::tempdir().unwrap();
    projj_cmd(home.path())
        .args(["add", "owner/repo"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("projj init"));
}

#[test]
fn test_no_config_run() {
    let home = tempfile::tempdir().unwrap();
    projj_cmd(home.path())
        .args(["run", "echo hi"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("projj init"));
}

// ── NO_COLOR ──

#[test]
fn test_list_no_color() {
    let base = tempfile::tempdir().unwrap();
    create_repo(base.path(), "github.com", "popomore", "projj");

    let home = tempfile::tempdir().unwrap();
    let projj_dir = home.path().join(".projj");
    fs::create_dir_all(&projj_dir).unwrap();
    let config_content = format!(
        "base = \"{}\"\nplatform = \"github.com\"\n",
        toml_path(base.path())
    );
    fs::write(projj_dir.join("config.toml"), config_content).unwrap();

    let output = projj_cmd(home.path())
        .env("NO_COLOR", "1")
        .args(["list"])
        .output()
        .unwrap();

    let stdout = String::from_utf8(output.stdout).unwrap();
    // Should not contain any ANSI escape codes
    assert!(
        !stdout.contains("\x1b["),
        "output should not contain ANSI codes"
    );
    assert!(stdout.contains("popomore/projj"));
    assert!(stdout.contains("Total:"));
}

#[test]
fn test_find_no_color() {
    let base = tempfile::tempdir().unwrap();
    create_repo(base.path(), "github.com", "popomore", "projj");

    let home = tempfile::tempdir().unwrap();
    let projj_dir = home.path().join(".projj");
    fs::create_dir_all(&projj_dir).unwrap();
    let config_content = format!(
        "base = \"{}\"\nplatform = \"github.com\"\n",
        toml_path(base.path())
    );
    fs::write(projj_dir.join("config.toml"), config_content).unwrap();

    let output = projj_cmd(home.path())
        .env("NO_COLOR", "1")
        .args(["find", "projj"])
        .output()
        .unwrap();

    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        !stdout.contains("\x1b["),
        "stdout should not contain ANSI codes"
    );
    assert!(
        !stderr.contains("\x1b["),
        "stderr should not contain ANSI codes"
    );
    assert!(stdout.contains("popomore") && stdout.contains("projj"));
}

#[test]
fn test_list_no_color_raw_unchanged() {
    let base = tempfile::tempdir().unwrap();
    create_repo(base.path(), "github.com", "popomore", "projj");

    let home = tempfile::tempdir().unwrap();
    let projj_dir = home.path().join(".projj");
    fs::create_dir_all(&projj_dir).unwrap();
    let config_content = format!(
        "base = \"{}\"\nplatform = \"github.com\"\n",
        toml_path(base.path())
    );
    fs::write(projj_dir.join("config.toml"), config_content).unwrap();

    // --raw should be identical with and without NO_COLOR
    let with_color = projj_cmd(home.path())
        .args(["list", "--raw"])
        .output()
        .unwrap();

    let without_color = projj_cmd(home.path())
        .env("NO_COLOR", "1")
        .args(["list", "--raw"])
        .output()
        .unwrap();

    assert_eq!(with_color.stdout, without_color.stdout);
}
