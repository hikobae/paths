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

#[cfg(test)]
mod tests {
    use std::env::join_paths;

    use super::*;

    #[test]
    fn test_parse_paths_single_path() {
        let result = parse_paths(OsStr::new("/usr/bin"));
        assert_eq!(result, vec![PathBuf::from("/usr/bin")]);
    }

    #[test]
    fn test_parse_paths_multiple_paths() {
        let paths = join_paths(["/usr/bin", "/usr/local/bin", "/home/user/bin"]).unwrap();
        let result = parse_paths(&paths);
        assert_eq!(
            result,
            vec![
                PathBuf::from("/usr/bin"),
                PathBuf::from("/usr/local/bin"),
                PathBuf::from("/home/user/bin")
            ]
        );
    }

    #[test]
    fn test_parse_paths_empty_string() {
        let result = parse_paths(OsStr::new(""));
        assert_eq!(result, Vec::<PathBuf>::new());
    }

    #[test]
    fn test_parse_paths_only_separators() {
        let paths = join_paths(["", "", "", ""]).unwrap();
        let result = parse_paths(&paths);
        assert_eq!(result, Vec::<PathBuf>::new());
    }

    #[test]
    fn test_parse_paths_trailing_separator() {
        let paths = join_paths(["/usr/bin", "/usr/local/bin", ""]).unwrap();
        let result = parse_paths(&paths);
        assert_eq!(
            result,
            vec![PathBuf::from("/usr/bin"), PathBuf::from("/usr/local/bin")]
        );
    }

    #[test]
    fn test_parse_paths_leading_separator() {
        let paths = join_paths(["", "/usr/bin", "/usr/local/bin"]).unwrap();
        let result = parse_paths(&paths);
        assert_eq!(
            result,
            vec![PathBuf::from("/usr/bin"), PathBuf::from("/usr/local/bin")]
        );
    }

    #[test]
    fn test_parse_paths_with_spaces() {
        let paths = join_paths([" /usr/bin ", " /usr/local/bin "]).unwrap();
        let result = parse_paths(&paths);
        assert_eq!(
            result,
            vec![
                PathBuf::from(" /usr/bin "),
                PathBuf::from(" /usr/local/bin ")
            ]
        );
    }
}
