//! Records the git commit of the build for the provenance record of `run`.

fn main() {
    let git = |args: &[&str]| {
        std::process::Command::new("git")
            .args(args)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
    };
    let commit = git(&["describe", "--always", "--dirty", "--abbrev=40"]);
    println!(
        "cargo:rustc-env=GIT_COMMIT={}",
        commit.as_deref().unwrap_or("unknown")
    );
    let head = git(&["symbolic-ref", "-q", "HEAD"]).unwrap_or_default();
    for p in ["HEAD", "index", &head] {
        if let Some(p) = git(&["rev-parse", "--git-path", p]).filter(|_| !p.is_empty()) {
            println!("cargo:rerun-if-changed={p}");
        }
    }
    println!("cargo:rerun-if-changed=src");
}
