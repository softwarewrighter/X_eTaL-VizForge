//! Timeouts, stops, several programs at once, and no growth.

use std::time::{Duration, Instant};

use vizforge_proc::{Spec, Why, start};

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
    let alive = std::process::Command::new("/bin/kill")
        .args(["-0", child.trim()])
        .output()
        .expect("kill runs");
    assert!(
        !alive.status.success(),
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
