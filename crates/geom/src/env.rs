//! FORMA's environment variables, read in one place.
//!
//! FORMA values take precedence, including an explicit empty value.

use std::ffi::OsString;

/// The prefix.
pub const PREFIX: &str = "FORMA_";

/// `FORMA_<name>`. `name` is the part after the prefix, e.g. `"RECOVERY_DIR"`.
pub fn var_os(name: &str) -> Option<OsString> {
    lookup(name, |k| std::env::var_os(k))
}

/// [`var_os`] as UTF-8; a value that is not valid UTF-8 counts as unset.
pub fn var(name: &str) -> Option<String> {
    var_os(name).and_then(|v| v.into_string().ok())
}

fn lookup(name: &str, get: impl Fn(&str) -> Option<OsString>) -> Option<OsString> {
    get(&format!("{PREFIX}{name}")).or_else(|| get(&format!("SOLIDCRAFT_{name}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<OsString> {
        let m: HashMap<String, OsString> = pairs.iter().map(|(k, v)| ((*k).to_string(), OsString::from(*v))).collect();
        move |k| m.get(k).cloned()
    }

    #[test]
    fn the_prefixed_variable_is_read() {
        let get = env(&[("FORMA_RECOVERY_DIR", "/new")]);
        assert_eq!(lookup("RECOVERY_DIR", get), Some(OsString::from("/new")));
    }

    #[test]
    fn the_pre_rename_prefix_is_not_read() {
        let get = env(&[("SOLVECRAFT_CONTROL_PORT", "4000")]);
        assert_eq!(lookup("CONTROL_PORT", get), None);
    }

    #[test]
    fn old_settings_work_but_never_override_an_explicit_value() {
        assert_eq!(lookup("GPU", env(&[("SOLIDCRAFT_GPU", "cpu")])), Some("cpu".into()));
        assert_eq!(lookup("GPU", env(&[("SOLIDCRAFT_GPU", "cpu"), ("FORMA_GPU", "")])), Some("".into()));
    }

    #[test]
    fn unset_is_none() {
        assert_eq!(lookup("WAYLAND", env(&[("OTHER", "1")])), None);
    }
}
