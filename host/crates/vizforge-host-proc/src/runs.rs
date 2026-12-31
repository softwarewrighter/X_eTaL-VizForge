//! Starting programs and waiting for them.

use std::time::Duration;

use xetal_ext_sdk::{OwnedError, Value, float_vector};

use crate::args::{bad, failure, handle};
use crate::state::{ENDED, RUNS, SPECS, lock};

pub fn start(a: &[Value]) -> Result<Value, OwnedError> {
    let spec = lock(&SPECS).take(handle(&a[0])?, "a spec")?;
    let running = vizforge_proc::start(&spec).map_err(|e| failure(e.to_string()))?;
    Ok(Value::Int(lock(&RUNS).keep(running)))
}

/// Whether a run has finished: a finished one moves to the ended
/// table under the same handle.
fn finished(h: i64) -> Result<bool, OwnedError> {
    if lock(&ENDED).at(h, "a run").is_ok() {
        return Ok(true);
    }
    let mut runs = lock(&RUNS);
    if !runs.at(h, "a run")?.done() {
        return Ok(false);
    }
    let outcome = runs
        .take(h, "a run")?
        .wait()
        .map_err(|e| failure(e.to_string()))?;
    lock(&ENDED).put(h, outcome);
    Ok(true)
}

pub fn done(a: &[Value]) -> Result<Value, OwnedError> {
    Ok(Value::Int(i64::from(finished(handle(&a[0])?)?)))
}

pub fn any(a: &[Value]) -> Result<Value, OwnedError> {
    let (_, handles) = float_vector(&a[0])?;
    let handles: Vec<i64> = handles
        .iter()
        .map(|h| handle(&Value::Float(*h)))
        .collect::<Result<_, _>>()?;
    if handles.is_empty() {
        return Err(bad("no-runs: waiting for one of no runs would never end"));
    }
    let mut nap = Duration::from_micros(200);
    loop {
        for h in &handles {
            if finished(*h)? {
                return Ok(Value::Int(*h));
            }
        }
        std::thread::sleep(nap);
        nap = (nap * 2).min(Duration::from_millis(5));
    }
}

pub fn wait(a: &[Value]) -> Result<Value, OwnedError> {
    let h = handle(&a[0])?;
    if lock(&ENDED).at(h, "a run").is_err() {
        let running = lock(&RUNS).take(h, "a run")?;
        let outcome = running.wait().map_err(|e| failure(e.to_string()))?;
        lock(&ENDED).put(h, outcome);
    }
    Ok(Value::Int(i64::from(lock(&ENDED).at(h, "a run")?.status)))
}

pub fn stop(a: &[Value]) -> Result<Value, OwnedError> {
    let h = handle(&a[0])?;
    if lock(&ENDED).at(h, "a run").is_err() {
        lock(&RUNS).at(h, "a run")?.stop();
    }
    Ok(Value::Int(h))
}

/// Frees a finished run.
pub fn drop(a: &[Value]) -> Result<Value, OwnedError> {
    let h = handle(&a[0])?;
    lock(&ENDED).take(h, "a finished run")?;
    Ok(Value::Int(h))
}
