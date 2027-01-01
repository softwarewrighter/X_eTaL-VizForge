//! Timeouts, stops, several programs at once, and no growth.

use std::time::{Duration, Instant};

use vizforge_proc::{Spec, Why, start};

/// Whether a process with this id is still running. One that has ended
/// and waits to be reaped by whoever inherited it (state Z) has ended:
/// how soon it is reaped is the init process's business, not ours.
fn running(pid: &str) -> bool {
    let out = std::process::Command::new("/bin/ps")
        .args(["-o", "stat=", "-p", pid])
        .output()
        .expect("ps runs");
    let state = String::from_utf8_lossy(&out.stdout);
    let state = state.trim();
    !state.is_empty() && !state.starts_with('Z')
}

fn sh(script: &str) -> Spec {
    let mut spec = Spec::new("/bin/sh");
    spec.args = vec!["-c".into(), script.into()];
    spec
}

#[test]
fn a_timeout_ends_the_program_and_what_it_started() {
    let mut spec = sh("sleep 30 & echo $!; wait");
    spec.timeout = Some(Duration::from_millis(300));
    let began = Instant::now();
    let o = start(&spec).expect("starts").wait().expect("finishes");
    assert_eq!(o.why, Why::Timeout);
    assert!(o.status < 0, "status {}", o.status);
    let child = o.out.text();
    assert!(
        !running(child.trim()),
        "the program it started, {child}, is still running"
    );
    assert!(
        began.elapsed() < Duration::from_secs(5),
        "{:?}",
        began.elapsed()
    );
}

#[test]
fn a_timeout_holds_even_when_nobody_waits() {
    let mut spec = sh("sleep 30");
    spec.timeout = Some(Duration::from_millis(200));
    let mut running = start(&spec).expect("starts");
    std::thread::sleep(Duration::from_millis(1500));
    assert!(running.done());
}

#[test]
fn a_program_that_ignores_sigterm_is_killed() {
    let mut spec = sh("trap '' TERM; sleep 30");
    spec.timeout = Some(Duration::from_millis(100));
    let began = Instant::now();
    let o = start(&spec).expect("starts").wait().expect("finishes");
    assert_eq!((o.why, o.status), (Why::Timeout, -9));
    assert!(began.elapsed() < Duration::from_secs(5));
}

#[test]
fn a_stop_ends_a_running_program() {
    let mut running = start(&sh("sleep 30")).expect("starts");
    assert!(!running.done());
    running.stop();
    let o = running.wait().expect("finishes");
    assert_eq!(o.why, Why::Stopped);
}

#[test]
fn several_run_at_once() {
    let began = Instant::now();
    let all: Vec<_> = (0..8)
        .map(|i| start(&sh(&format!("sleep 0.5; echo {i}"))).expect("starts"))
        .collect();
    let said: Vec<String> = all
        .into_iter()
        .map(|r| r.wait().expect("finishes").out.text())
        .collect();
    assert_eq!(said.join(""), "0\n1\n2\n3\n4\n5\n6\n7\n");
    assert!(
        began.elapsed() < Duration::from_secs(3),
        "{:?}",
        began.elapsed()
    );
}
