//! The commands that run X_eTaL: `run`, `doctor` and `xetal`, and the
//! exit status of each outcome.

use std::path::PathBuf;
use std::process::{Command, Output};

/// Runs the built binary with these arguments.
fn vizforge(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_vizforge"))
        .args(args)
        .output()
        .expect("the vizforge binary runs")
}

/// A program file of this test's own, holding this source.
fn program(name: &str, source: &str) -> String {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("commands");
    std::fs::create_dir_all(&dir).expect("a directory for the test's programs");
    let file = dir.join(name);
    std::fs::write(&file, source).expect("the program is written");
    file.display().to_string()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn run_gives_a_program_its_words_and_the_host_library() {
    let file = program(
        "words.xtl",
        "\"ho:\" u_se< \"Host\"\nt_ally []ARGS\nd_isclose 2 s_elect []ARGS\n(t_ally ho:p_latform @) > 0\n",
    );
    let run = vizforge(&["run", &file, "one", "--help", ""]);
    assert_eq!(text(&run.stderr), "");
    assert_eq!(text(&run.stdout), "3\n--help\n1\n");
    assert_eq!(run.status.code(), Some(0));
}

#[test]
fn a_program_that_fails_says_where_and_exits_1() {
    let file = program("fails.xtl", "1 + 1\n\"mine\" []S_IGNAL \"went wrong\"\n");
    let run = vizforge(&["run", &file]);
    assert_eq!(run.status.code(), Some(1));
    assert_eq!(text(&run.stdout), "2\n");
    let said = text(&run.stderr);
    assert!(said.starts_with("error[mine]: went wrong\n"), "{said}");
    assert!(said.contains("fails.xtl:2:"), "{said}");
}

#[test]
fn a_program_chooses_its_exit_status() {
    let file = program("exits.xtl", "[]E_XIT 7\n");
    let run = vizforge(&["run", &file]);
    assert_eq!(run.status.code(), Some(7));
    assert_eq!(
        (text(&run.stdout), text(&run.stderr)),
        (String::new(), String::new())
    );
}

#[test]
fn a_missing_file_and_a_missing_home_are_errors() {
    let run = vizforge(&["run", "no/such/program.xtl"]);
    assert_eq!(run.status.code(), Some(1));
    assert!(text(&run.stderr).starts_with("error[io]: cannot read no/such/program.xtl"));
    let lost = Command::new(env!("CARGO_BIN_EXE_vizforge"))
        .args(["doctor"])
        .env("VIZFORGE_HOME", "/vizforge/no/such/home")
        .output()
        .expect("the vizforge binary runs");
    assert_eq!(lost.status.code(), Some(1));
    let said = text(&lost.stderr);
    assert!(
        said.starts_with("vizforge: error[home]: /vizforge/no/such/home (VIZFORGE_HOME)"),
        "{said}"
    );
}

#[test]
fn xetal_is_the_language_s_own_command_line() {
    let run = vizforge(&["xetal", "eval", "-e", "'+ r_/ r_ange 4"]);
    assert_eq!(text(&run.stdout), "10\n");
    assert_eq!(run.status.code(), Some(0));
}

/// The report has a row for each thing looked for, whatever this
/// machine has; the status is 1 exactly when something needed is not
/// there.
#[test]
fn doctor_reports_platform_ffmpeg_fonts_and_gpu() {
    let run = vizforge(&["doctor"]);
    let said = text(&run.stdout);
    let rows: Vec<&str> = said.lines().collect();
    assert_eq!(rows[0], "vizforge doctor", "{said}");
    let names: Vec<&str> = rows[1..]
        .iter()
        .filter_map(|r| r.split_whitespace().next())
        .collect();
    assert_eq!(
        names[..4],
        ["platform", "ffmpeg", "ffprobe", "fonts"],
        "{said}"
    );
    assert!(
        names[4..].iter().all(|n| *n == "gpu") && names.len() > 4,
        "{said}"
    );
    let os = std::env::consts::OS;
    assert!(rows[1].contains(&format!("ok       {os} ")), "{said}");
    let lacking = rows[2..5]
        .iter()
        .any(|r| r.contains(" missing ") || r.contains(" broken "));
    assert_eq!(run.status.code(), Some(i32::from(lacking)), "{said}");
}

#[test]
fn bytes_reach_the_disk_as_bytes_and_come_back() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("commands");
    let data = dir.join("bytes.bin");
    let given = dir.join("given.bin");
    std::fs::create_dir_all(&dir).expect("a directory for the test's files");
    std::fs::write(&given, [0xff_u8, 0x00, 0x80]).expect("bytes are written");
    let file = program(
        "bytes.xtl",
        &format!(
            "(b_yte 0 1 127 128 200 255) []B_PUT \"{}\"\ni_nt []B_GET \"{}\"\ni_nt []B_GETR (\"{}\", 1, 2)\n[]B_SIZE \"{}\"\n",
            data.display(),
            given.display(),
            given.display(),
            data.display()
        ),
    );
    let run = vizforge(&["run", &file]);
    assert_eq!(text(&run.stderr), "");
    assert_eq!(text(&run.stdout), "6\n255 0 128\n0 128\n6\n");
    assert_eq!(
        std::fs::read(&data).expect("the file is there"),
        [0, 1, 127, 128, 200, 255]
    );
}

#[test]
fn the_libraries_are_found_without_changing_the_environment() {
    // vizforge gives X_eTaL its library directories itself: it does not
    // set XETAL_PATH, so a program it starts sees the user's own or none.
    let file = program(
        "environment.xtl",
        "\"ho:\" u_se< \"Host\"\nho:e_nv? \"XETAL_PATH\"\n",
    );
    let run = Command::new(env!("CARGO_BIN_EXE_vizforge"))
        .args(["run", &file])
        .env_remove("XETAL_PATH")
        .output()
        .expect("the vizforge binary runs");
    assert_eq!(text(&run.stderr), "");
    assert_eq!(text(&run.stdout), "0\n");
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("commands/mine");
    std::fs::create_dir_all(&dir).expect("a directory of the user's libraries");
    std::fs::write(dir.join("Approx.xtl"), "l:m_ine := { x -> x + 1 }\n").expect("a library");
    let user = program("mine.xtl", "\"ap:\" u_se< \"Approx\"\nap:m_ine 41\n");
    let run = Command::new(env!("CARGO_BIN_EXE_vizforge"))
        .args(["run", &user])
        .env("XETAL_PATH", &dir)
        .output()
        .expect("the vizforge binary runs");
    assert_eq!(text(&run.stderr), "");
    assert_eq!(text(&run.stdout), "42\n", "the user's own path comes first");
}

#[test]
fn every_pinned_library_of_x_etal_libraries_can_be_imported() {
    let file = program(
        "pinned.xtl",
        "\"v:\" u_se< \"Vector3\"\n\"sc:\" u_se< \"Scene\"\nt_ally v:t_ranslation 1 2 3\n",
    );
    let run = vizforge(&["run", &file]);
    assert_eq!(text(&run.stderr), "");
    assert_eq!(text(&run.stdout), "4\n");
}
