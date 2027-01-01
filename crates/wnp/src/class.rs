//! What a request may do, said by the engine before it runs: Wish Pro asks the person, or
//! refuses, by this word alone. What is not known is taken for the worst.
use craft_plugin::Effect as Authority;
use forma_control::Effect;
use serde_json::Value;

use crate::engine::{OPS, script_steps};

/// The classes of the contract, from least to most consequential.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Class {
    /// Reads.
    Observe,
    /// Changes what is shown or selected, never the design.
    Present,
    /// Opens, checkpoints or goes back. What is replaced is kept in a checkpoint first.
    Lifecycle,
    /// Changes the design, in one undo step.
    Mutate,
    /// Runs code that is not a command of FORMA's own.
    Execute,
    /// Writes outside the design, or can't be taken back.
    Destructive,
}

impl Class {
    /// The contract's word for it.
    pub fn word(self) -> &'static str {
        match self {
            Class::Observe => "observe",
            Class::Present => "present",
            Class::Lifecycle => "lifecycle",
            Class::Mutate => "mutate",
            Class::Execute => "execute",
            Class::Destructive => "destructive",
        }
    }
}

/// Commands that put another design in the place of the open one.
pub(crate) const REPLACES_DESIGN: &[&str] = &["doc.open", "doc.recover", "document.close", "file.new", "file.revert_saved"];

/// Commands that hand files or data to other programs, the web or the trash.
const REACHES_OUT: &[&str] =
    &["document.close", "file.move", "file.open_in_easyprint", "file.send_to_app", "file.send_to_slicer", "file.trash", "doc.recovery_discard"];

/// What the command `id` does with `params`.
pub(crate) fn command(id: &str, params: &Value) -> Class {
    // An installed plugin's entry, or nothing at all: FORMA can't say what it does.
    let Some(spec) = forma_engine::find_command(id) else { return Class::Execute };
    if REACHES_OUT.contains(&spec.id) || forma_engine::control_pending::command_effect(spec.id, params) == Effect::WritesFile {
        return Class::Destructive;
    }
    if REPLACES_DESIGN.contains(&spec.id) || matches!(spec.id, "edit.checkpoint" | "edit.restore_checkpoint") {
        return Class::Lifecycle;
    }
    if forma_engine::control_pending::command_effect(spec.id, params) == Effect::ReadsOnly || spec.effect == Authority::Read {
        return Class::Observe;
    }
    if spec.id.starts_with("plugin.") || spec.id.starts_with("script.") {
        return Class::Execute;
    }
    if spec.id.starts_with("select.") || spec.id.starts_with("view.") {
        return Class::Present;
    }
    Class::Mutate
}

/// What the request `op` does with `args`.
pub(crate) fn op(op: &str, args: &Value) -> Class {
    let named = |key: &str| args.get(key).and_then(Value::as_str).unwrap_or_default();
    match op {
        "ops.call" => command(named("idname"), args.get("props").unwrap_or(&Value::Null)),
        "exec.run" => match script_steps(named("source")) {
            // A script is as much as the most one of its steps does.
            Ok(steps) => steps.iter().map(|(id, params)| command(id, params)).max().unwrap_or(Class::Observe),
            Err(_) => Class::Execute,
        },
        "controls.run" => match named("id") {
            "file.save" | "file.saveAs" | "file.export" => Class::Destructive,
            "file.new" | "file.open" => Class::Lifecycle,
            _ => Class::Mutate,
        },
        "state.set" | "data.create" | "data.remove" | "controls.set" => Class::Mutate,
        "view.open" | "view.input" | "view.close" => Class::Present,
        "lifecycle.checkpoint" | "lifecycle.restore" | "lifecycle.open" => Class::Lifecycle,
        known if OPS.contains(&known) && !known.starts_with("lifecycle.") => Class::Observe,
        "lifecycle.info" => Class::Observe,
        _ => Class::Destructive,
    }
}
