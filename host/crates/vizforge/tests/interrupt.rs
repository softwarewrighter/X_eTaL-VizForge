//! An interrupt of `vizforge` ends the programs it started.

use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Whether a process with this id is running. One that has ended and
/// waits to be reaped by whoever inherited it (state Z) has ended.
fn alive(pid: &str) -> bool {
    let out = Command::new("/bin/ps")
        .args(["-o", "stat=", "-p", pid])
        .stderr(Stdio::null())
        .output()
        .expect("ps runs");
    let state = String::from_utf8_lossy(&out.stdout);
    let state = state.trim();
    !state.is_empty() && !state.starts_with('Z')
}

/// Waits until `ready` gives a value, for at most ten seconds.
fn until<T>(mut ready: impl FnMut() -> Option<T>) -> T {
    let began = Instant::now();
    loop {
        if let Some(value) = ready() {
            return value;
        }
        assert!(
            began.elapsed() < Duration::from_secs(10),
            "waited ten seconds"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn a_terminated_vizforge_takes_its_programs_with_it() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("interrupt");
    std::fs::create_dir_all(&dir).expect("a directory for this test");
    let note = dir.join("child.pid");
    let _ = std::fs::remove_file(&note);
    let script = format!("echo $$ > {}; sleep 60", note.display());
    let source = format!(
        "\"ho:\" u_se< \"Host\"\nho:o_utput ho:c_ommand (\"/bin/sh\", \"-c\" \"{script}\")\n"
    );
    let file = dir.join("waits.xtl");
    std::fs::write(&file, source).expect("the program is written");
    let mut vizforge = Command::new(env!("CARGO_BIN_EXE_vizforge"))
        .arg("run")
        .arg(&file)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("vizforge starts");
    let child = until(|| {
        std::fs::read_to_string(&note)
            .ok()
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
    });
    assert!(alive(&child), "the program vizforge started is running");
    // The process is the one exec made of the first: same id.
    let ended = Command::new("/bin/kill")
        .args(["-TERM", &vizforge.id().to_string()])
        .status()
        .expect("kill runs");
    assert!(ended.success());
    let status = vizforge.wait().expect("vizforge ends");
    assert_eq!(status.code(), Some(130));
    until(|| (!alive(&child)).then_some(()));
}
