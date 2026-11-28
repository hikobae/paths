use assert_cmd::cargo::cargo_bin_cmd;
use std::env::join_paths;

fn run(entries: &[&str]) -> assert_cmd::assert::Assert {
    cargo_bin_cmd!(env!("CARGO_PKG_NAME"))
        .env("PATH", join_paths(entries).unwrap())
        .assert()
}

#[test]
fn single_path() {
    run(&["/usr/bin"]).success().stdout("/usr/bin\n");
}

#[test]
fn multiple_paths() {
    run(&["/usr/bin", "/usr/local/bin", "/home/user/bin"])
        .success()
        .stdout("/usr/bin\n/usr/local/bin\n/home/user/bin\n");
}

#[test]
fn empty_string() {
    run(&[""]).success().stdout("");
}

#[test]
fn only_separators() {
    run(&["", "", "", ""]).success().stdout("");
}

#[test]
fn trailing_separator() {
    run(&["/usr/bin", "/usr/local/bin", ""])
        .success()
        .stdout("/usr/bin\n/usr/local/bin\n");
}

#[test]
fn leading_separator() {
    run(&["", "/usr/bin", "/usr/local/bin"])
        .success()
        .stdout("/usr/bin\n/usr/local/bin\n");
}

#[test]
fn with_spaces() {
    run(&[" /usr/bin ", " /usr/local/bin "])
        .success()
        .stdout(" /usr/bin \n /usr/local/bin \n");
}

#[test]
fn path_unset() {
    cargo_bin_cmd!(env!("CARGO_PKG_NAME"))
        .env_remove("PATH")
        .assert()
        .code(1)
        .stderr("Error: PATH environment variable is not set\n");
}

#[cfg(unix)]
#[test]
fn non_utf8_path() {
    use std::os::unix::ffi::OsStrExt;
    let v = std::ffi::OsStr::from_bytes(b"/usr/\xff/bin");
    cargo_bin_cmd!(env!("CARGO_PKG_NAME"))
        .env("PATH", v)
        .assert()
        .success()
        .stdout("/usr/\u{FFFD}/bin\n");
}

#[cfg(windows)]
#[test]
fn invalid_utf16_path() {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    let v = OsString::from_wide(&[0x2f, 0x75, 0xD800, 0x2f, 0x62]); // "/u<孤立サロゲート>/b"
    cargo_bin_cmd!(env!("CARGO_PKG_NAME"))
        .env("PATH", v)
        .assert()
        .success()
        .stdout("/u\u{FFFD}/b\n");
}

#[cfg(windows)]
#[test]
fn quoted_entry_with_semicolon() {
    run(&["C:\\a;b", "C:\\c"])
        .success()
        .stdout("C:\\a;b\nC:\\c\n");
}
