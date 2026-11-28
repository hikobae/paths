use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::{env, ffi::OsStr};

/// PATH environment variable をプラットフォーム固有の区切り文字で分割して Vec<PathBuf> を返す
///
/// # Arguments
/// * `path_var` - PATH 環境変数の値
///
/// # Returns
/// 分割されたパスの Vec。空文字は除外
fn parse_paths(path_var: &OsStr) -> Vec<PathBuf> {
    env::split_paths(path_var)
        .filter(|p| !p.as_os_str().is_empty())
        .collect()
}

fn main() -> ExitCode {
    let Some(path_var) = env::var_os("PATH") else {
        eprintln!("Error: PATH environment variable is not set");
        return ExitCode::FAILURE;
    };

    let mut out = io::stdout().lock();
    for p in parse_paths(&path_var) {
        if let Err(e) = writeln!(out, "{}", p.display()) {
            return if e.kind() == io::ErrorKind::BrokenPipe {
                ExitCode::SUCCESS
            } else {
                eprintln!("Error: {e}");
                ExitCode::FAILURE
            };
        }
    }
    ExitCode::SUCCESS
}
