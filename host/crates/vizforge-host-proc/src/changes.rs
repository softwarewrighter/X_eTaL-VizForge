//! Changes to the environment of a spec's program, applied in the
//! order they were made.

use xetal_ext_sdk::{OwnedError, Value, text};

use crate::args::{bad, handle};
use crate::state::{SPECS, lock};

pub fn set(a: &[Value]) -> Result<Value, OwnedError> {
    let (h, pair) = (handle(&a[0])?, text(&a[1])?);
    let (key, value) = pair
        .split_once('=')
        .filter(|(k, v)| !k.is_empty() && !k.contains('\0') && !v.contains('\0'))
        .ok_or_else(|| bad(format!("bad-name: {pair:?} is not NAME=value")))?;
    let change = (key.to_owned(), Some(value.to_owned()));
    lock(&SPECS).at(h, "a spec")?.env.push(change);
    Ok(Value::Int(h))
}

pub fn unset(a: &[Value]) -> Result<Value, OwnedError> {
    let (h, name) = (handle(&a[0])?, text(&a[1])?);
    if name.is_empty() || name.contains(['=', '\0']) {
        return Err(bad(format!(
            "bad-name: {name:?} is not the name of an environment variable"
        )));
    }
    lock(&SPECS).at(h, "a spec")?.env.push((name, None));
    Ok(Value::Int(h))
}
