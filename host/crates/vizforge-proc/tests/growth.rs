//! A thousand launches leave nothing behind. Alone in this file, so
//! that no other test's programs are counted with its own.

use vizforge_proc::{Spec, live, start};

/// This process's open file descriptors.
fn open_files() -> usize {
    std::fs::read_dir("/dev/fd").map_or(0, Iterator::count)
}

#[test]
fn a_thousand_launches_leave_nothing_behind() {
    let mut spec = Spec::new("/bin/sh");
    spec.args = vec!["-c".into(), "echo out; echo err >&2".into()];
    let launch = || {
        let o = start(&spec).expect("starts").wait().expect("finishes");
        assert_eq!(o.status, 0);
    };
    (0..100).for_each(|_| launch());
    let before = open_files();
    (0..1000).for_each(|_| launch());
    assert_eq!(open_files(), before);
    assert_eq!(live(), 0);
}
