//! Sets `WARP_TUI_RELEASE` when the binary is built from the release tag of its version.

use std::env;
use std::path::Path;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-env-changed=GITHUB_REF_TYPE");
    println!("cargo:rerun-if-env-changed=GITHUB_REF_NAME");

    let version = env::var("CARGO_PKG_VERSION").expect("set by cargo");
    if is_release(&format!("v{version}")) {
        println!("cargo:rustc-env=WARP_TUI_RELEASE=1");
    }
}

fn is_release(tag: &str) -> bool {
    // Only look at our own `.git`, never at a parent directory's repository.
    if !Path::new(".git").exists() {
        // A crates.io package has no repository. It is published by the release
        // workflow, and cargo marks it if it was packaged from a modified tree.
        return std::fs::read_to_string(".cargo_vcs_info.json")
            .is_ok_and(|info| !info.contains("\"dirty\": true"));
    }

    watch_sources();

    let tagged_ci_build = env::var("GITHUB_REF_TYPE").is_ok_and(|kind| kind == "tag")
        && env::var("GITHUB_REF_NAME").is_ok_and(|name| name == tag);
    let tagged_head = git(&["tag", "--points-at", "HEAD"])
        .is_some_and(|tags| tags.lines().any(|line| line == tag));
    let clean = git(&["status", "--porcelain", "--untracked-files=no"])
        .is_some_and(|changes| changes.is_empty());

    (tagged_ci_build || tagged_head) && clean
}

/// Rebuild when the sources, the checked out commit or the tags change.
fn watch_sources() {
    for path in ["src", "build.rs", "Cargo.toml", "Cargo.lock"] {
        println!("cargo:rerun-if-changed={path}");
    }
    for name in ["HEAD", "index", "refs", "packed-refs"] {
        if let Some(path) = git(&["rev-parse", "--git-path", name])
            && Path::new(&path).exists()
        {
            println!("cargo:rerun-if-changed={path}");
        }
    }
}

fn git(args: &[&str]) -> Option<String> {
    let output = Command::new("git").args(args).output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_string())
}
