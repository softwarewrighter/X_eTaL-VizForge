//! Reading a finished run.

use vizforge_proc::Outcome;
use xetal_ext_sdk::{OwnedError, Value};

use crate::args::handle;
use crate::state::{ENDED, lock};

/// Something read from a finished run.
fn read<T>(a: &[Value], f: impl FnOnce(&Outcome) -> T) -> Result<T, OwnedError> {
    let h = handle(&a[0])?;
    let mut ended = lock(&ENDED);
    let outcome = ended.at(h, "a finished run (wait for it first)")?;
    Ok(f(outcome))
}

pub fn why(a: &[Value]) -> Result<Value, OwnedError> {
    read(a, |o| Value::Text(o.why.word().to_owned()))
}

pub fn status(a: &[Value]) -> Result<Value, OwnedError> {
    read(a, |o| Value::Int(i64::from(o.status)))
}

pub fn out(a: &[Value]) -> Result<Value, OwnedError> {
    read(a, |o| Value::Text(o.out.text()))
}

pub fn err(a: &[Value]) -> Result<Value, OwnedError> {
    read(a, |o| Value::Text(o.err.text()))
}

pub fn cut(a: &[Value]) -> Result<Value, OwnedError> {
    let lost = |c: &vizforge_proc::Capture| c.total - c.bytes.len() as u64;
    read(a, |o| {
        Value::Int((lost(&o.out) + lost(&o.err)).cast_signed())
    })
}

pub fn seconds(a: &[Value]) -> Result<Value, OwnedError> {
    read(a, |o| Value::Float(o.elapsed.as_secs_f64()))
}
