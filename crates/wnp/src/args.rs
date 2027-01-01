//! Reading a request's arguments: what is missing or of the wrong kind is refused by name.
use serde_json::Value;

use crate::engine::{Failure, bad};

/// The text `key` holds, which has to be there.
pub(crate) fn text<'a>(args: &'a Value, key: &str) -> Result<&'a str, Failure> {
    args.get(key).and_then(Value::as_str).filter(|s| !s.is_empty()).ok_or_else(|| bad(format!("`{key}` must be text")))
}

/// The text `key` holds; `None` when it is left out.
pub(crate) fn maybe_text<'a>(args: &'a Value, key: &str) -> Result<Option<&'a str>, Failure> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Ok(Some(s)),
        Some(_) => Err(bad(format!("`{key}` must be text"))),
    }
}

/// Whether `key` is true; left out is false.
pub(crate) fn flag(args: &Value, key: &str) -> Result<bool, Failure> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(false),
        Some(Value::Bool(on)) => Ok(*on),
        Some(_) => Err(bad(format!("`{key}` must be true or false"))),
    }
}

/// The list `key` holds, which has to be there and at most `max` long.
pub(crate) fn list<'a>(args: &'a Value, key: &str, max: usize) -> Result<&'a [Value], Failure> {
    args.get(key)
        .and_then(Value::as_array)
        .filter(|l| l.len() <= max)
        .map(Vec::as_slice)
        .ok_or_else(|| bad(format!("`{key}` must be a list of at most {max}")))
}

/// The list of texts `key` holds; empty when it is left out.
pub(crate) fn texts(args: &Value, key: &str, max: usize) -> Result<Vec<String>, Failure> {
    if args.get(key).is_none_or(Value::is_null) {
        return Ok(Vec::new());
    }
    list(args, key, max)?.iter().map(|v| v.as_str().map(str::to_owned).ok_or_else(|| bad(format!("`{key}` must hold texts")))).collect()
}

/// The whole number `key` holds, at most `max`; `default` when it is left out.
pub(crate) fn count(args: &Value, key: &str, default: usize, max: usize) -> Result<usize, Failure> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => {
            let n = v.as_u64().ok_or_else(|| bad(format!("`{key}` must be a whole number, 0 or more")))?;
            Ok(usize::try_from(n).unwrap_or(max).min(max))
        }
    }
}

/// The number `key` holds; `default` when it is left out.
pub(crate) fn number(args: &Value, key: &str, default: f64) -> Result<f64, Failure> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => v.as_f64().filter(|x| x.is_finite()).ok_or_else(|| bad(format!("`{key}` must be a number"))),
    }
}
