//! Command line client for Apex, installed as both `apex` and `apx`.

use std::process::ExitCode;

/// The line printed to identify this build.
pub fn version_line() -> String {
    format!("apex {}", env!("CARGO_PKG_VERSION"))
}

/// Entry point shared by the `apex` and `apx` binaries.
pub fn run() -> ExitCode {
    println!(
        "{} (pre-release, nothing is implemented yet)",
        version_line()
    );
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_line_names_the_tool_and_version() {
        let line = version_line();
        assert!(line.starts_with("apex "));
        assert!(line.contains(env!("CARGO_PKG_VERSION")));
    }
}
