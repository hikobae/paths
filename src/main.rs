use std::env;
use std::io::{self, Write};
use std::process::ExitCode;

fn main() -> ExitCode {
    let Some(path_var) = env::var_os("PATH") else {
        eprintln!("Error: PATH environment variable is not set");
        return ExitCode::FAILURE;
    };

    let mut out = io::stdout().lock();

    // 空要素は表示しない
    for p in env::split_paths(&path_var).filter(|p| !p.as_os_str().is_empty()) {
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
