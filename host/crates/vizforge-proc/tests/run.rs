//! Running programs: arguments, streams, status, failures to start.

use std::time::Duration;

use vizforge_proc::{Outcome, Spec, StartError, Why, start};

fn run(spec: &Spec) -> Outcome {
    start(spec).expect("starts").wait().expect("finishes")
}

fn sh(script: &str) -> Spec {
    let mut spec = Spec::new("/bin/sh");
    spec.args = vec!["-c".into(), script.into()];
    spec
}

#[test]
fn arguments_arrive_as_given_empty_and_unicode() {
    let mut spec = Spec::new("/usr/bin/printf");
    spec.args = [
        "[%s][%s][%s][%s]",
        "",
        "a b",
        "caf\u{e9} \u{1f600}",
        "$HOME;*",
    ]
    .map(String::from)
    .to_vec();
    let o = run(&spec);
    assert_eq!(o.why, Why::Exit);
    assert_eq!(o.status, 0);
    assert_eq!(o.out.text(), "[][a b][caf\u{e9} \u{1f600}][$HOME;*]");
    assert_eq!(o.err.text(), "");
}

#[test]
fn a_missing_program_and_a_missing_directory_are_named() {
    let missing = Spec::new("vizforge-no-such-program");
    assert_eq!(
        start(&missing).err(),
        Some(StartError::NoProgram("vizforge-no-such-program".into()))
    );
    let mut nowhere = Spec::new("/bin/echo");
    nowhere.dir = Some("/vizforge/no/such/dir".into());
    assert_eq!(
        start(&nowhere).err(),
        Some(StartError::NoDirectory("/vizforge/no/such/dir".into()))
    );
}

#[test]
fn status_directory_environment_and_input() {
    let mut spec =
        sh("read line; echo \"$line $VF_A ${VF_B-unset} $(pwd)\"; echo oops >&2; exit 7");
    spec.dir = Some("/usr".into());
    spec.env = vec![
        ("VF_A".into(), Some("set".into())),
        ("VF_B".into(), Some("set".into())),
        ("VF_B".into(), None),
    ];
    spec.input = Some("hello\n".into());
    let o = run(&spec);
    assert_eq!((o.why, o.status), (Why::Exit, 7));
    assert_eq!(o.out.text(), "hello set unset /usr\n");
    assert_eq!(o.err.text(), "oops\n");
}

#[test]
fn large_output_on_both_streams_does_not_stall() {
    let script =
        "i=0; while [ $i -lt 4000 ]; do printf '%0512d' 0; printf '%0512d' 0 >&2; i=$((i+1)); done";
    let o = run(&sh(script));
    assert_eq!(o.status, 0);
    assert_eq!(o.out.total, 4000 * 512);
    assert_eq!(o.err.total, 4000 * 512);
    assert!(!o.out.cut() && !o.err.cut());
}

#[test]
fn output_is_kept_to_the_bound_and_counted_beyond_it() {
    let mut spec = sh("i=0; while [ $i -lt 100 ]; do printf '%01000d' 0; i=$((i+1)); done");
    spec.bound = 2500;
    let o = run(&spec);
    assert_eq!(o.out.bytes.len(), 2500);
    assert_eq!(o.out.total, 100_000);
    assert!(o.out.cut());
}

#[test]
fn a_signal_is_a_negative_status() {
    let o = run(&sh("kill -9 $$"));
    assert_eq!((o.why, o.status), (Why::Signal, -9));
    assert!(o.elapsed < Duration::from_secs(5));
}
