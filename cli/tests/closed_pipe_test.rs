//! `straymark status | head -1` must not panic (#458).
#![cfg(unix)]

use std::os::unix::process::ExitStatusExt;
use std::process::{Command, Stdio};

#[test]
fn a_closed_pipe_ends_the_cli_without_a_panic() {
    let dir = tempfile::TempDir::new().unwrap();
    std::fs::create_dir_all(dir.path().join(".straymark")).unwrap();

    for args in [&["about"][..], &["status"], &["validate"], &["metrics"]] {
        let mut child = Command::new(env!("CARGO_BIN_EXE_straymark"))
            .args(args)
            .current_dir(dir.path())
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        drop(child.stdout.take());
        let output = child.wait_with_output().unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);

        assert!(!stderr.contains("panicked"), "{args:?}: {stderr}");
        assert_ne!(output.status.code(), Some(101), "{args:?}");
        if let Some(signal) = output.status.signal() {
            assert_eq!(signal, 13, "{args:?}: only SIGPIPE is expected");
        }
    }
}
