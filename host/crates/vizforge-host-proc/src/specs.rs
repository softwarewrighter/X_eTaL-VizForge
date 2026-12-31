//! Filling a spec: each setter takes the spec's handle on the left and
//! gives it back.

use std::time::Duration;

use vizforge_proc::Spec;
use xetal_ext_sdk::{OwnedError, Value, float_vector, number, text};

use crate::args::{bad, handle};
use crate::state::{SPECS, lock};

pub fn spec(a: &[Value]) -> Result<Value, OwnedError> {
    let program = text(&a[0])?;
    if program.is_empty() || program.contains('\0') {
        return Err(bad(
            "bad-program: a program's name is not empty and holds no NUL",
        ));
    }
    Ok(Value::Int(lock(&SPECS).keep(Spec::new(program))))
}

/// The arguments arrive joined; until `lengths` cuts them they are one
/// argument.
pub fn args(a: &[Value]) -> Result<Value, OwnedError> {
    let (h, joined) = (handle(&a[0])?, text(&a[1])?);
    if joined.contains('\0') {
        return Err(bad("bad-argument: an argument holds no NUL"));
    }
    lock(&SPECS).at(h, "a spec")?.args = vec![joined];
    Ok(Value::Int(h))
}

pub fn lengths(a: &[Value]) -> Result<Value, OwnedError> {
    let (h, (_, lengths)) = (handle(&a[0])?, float_vector(&a[1])?);
    let mut specs = lock(&SPECS);
    let spec = specs.at(h, "a spec")?;
    let joined: Vec<char> = spec.args.concat().chars().collect();
    let mut cut = Vec::with_capacity(lengths.len());
    let mut at = 0usize;
    for length in lengths {
        let n = if length >= 0.0 && length.fract() == 0.0 {
            length as usize
        } else {
            usize::MAX
        };
        let end = at.checked_add(n).filter(|e| *e <= joined.len());
        let end = end.ok_or_else(|| {
            bad("bad-lengths: the lengths are not whole numbers that add up to the text")
        })?;
        cut.push(joined[at..end].iter().collect::<String>());
        at = end;
    }
    if at != joined.len() {
        return Err(bad("bad-lengths: the lengths do not add up to the text"));
    }
    spec.args = cut;
    Ok(Value::Int(h))
}

pub fn dir(a: &[Value]) -> Result<Value, OwnedError> {
    let (h, dir) = (handle(&a[0])?, text(&a[1])?);
    lock(&SPECS).at(h, "a spec")?.dir = Some(dir.into());
    Ok(Value::Int(h))
}

pub fn input(a: &[Value]) -> Result<Value, OwnedError> {
    let (h, input) = (handle(&a[0])?, text(&a[1])?);
    lock(&SPECS).at(h, "a spec")?.input = Some(input);
    Ok(Value::Int(h))
}

pub fn timeout(a: &[Value]) -> Result<Value, OwnedError> {
    let (h, seconds) = (handle(&a[0])?, number(&a[1])?);
    if !(seconds > 0.0 && seconds <= 1.0e9) {
        return Err(bad(format!(
            "bad-timeout: a timeout is seconds above 0, got {seconds}"
        )));
    }
    lock(&SPECS).at(h, "a spec")?.timeout = Some(Duration::from_secs_f64(seconds));
    Ok(Value::Int(h))
}

pub fn bound(a: &[Value]) -> Result<Value, OwnedError> {
    let (h, bytes) = (handle(&a[0])?, number(&a[1])?);
    if !((0.0..=4.0e9).contains(&bytes) && bytes.fract() == 0.0) {
        return Err(bad(format!(
            "bad-bound: a bound is a whole number of bytes, got {bytes}"
        )));
    }
    let bytes = bytes as usize;
    lock(&SPECS).at(h, "a spec")?.bound = bytes;
    Ok(Value::Int(h))
}
