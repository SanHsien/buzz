//! Bash lookup for tests that run a scripted agent.
// fork patch (SanHsien/buzz): Windows finds the WSL launcher in System32 before
// anything on PATH, so a bare "bash" never reaches Git Bash there.

#[cfg(not(windows))]
pub(crate) fn path() -> String {
    "bash".into()
}

/// Git Bash, located from `git.exe` on PATH or the standard install folder.
#[cfg(windows)]
pub(crate) fn path() -> String {
    use std::path::PathBuf;

    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path)
        .filter(|dir| dir.join("git.exe").is_file())
        .filter_map(|dir| dir.parent().map(PathBuf::from))
        .chain(std::env::var_os("ProgramFiles").map(|base| PathBuf::from(base).join("Git")))
        .map(|root| root.join("bin").join("bash.exe"))
        .find(|bash| bash.is_file())
        .expect("these tests need Git for Windows")
        .to_str()
        .expect("Git Bash path is UTF-8")
        .to_owned()
}
