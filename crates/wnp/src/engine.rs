//! The engine: one design, the ops of the contract over it, and what changed since the last look.
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::PathBuf;
use std::sync::Arc;

use forma_engine::doc::Document;
use forma_engine::kernel::Body;
use forma_engine::{EngineError, Sel, Session};
use serde_json::{Value, json};

use crate::args::{count, flag, list, maybe_text, text};
use crate::class::{self, Class, REPLACES_DESIGN};
use crate::view::View;
use crate::{controls, paths, proof, view};

/// Every op this engine answers.
pub(crate) const OPS: &[&str] = &[
    "hello",
    "policy.classify",
    "catalog.search",
    "catalog.describe",
    "catalog.stats",
    "state.inspect",
    "state.get",
    "state.set",
    "data.list",
    "ops.call",
    "exec.run",
    "measure.describe",
    "measure.run",
    "limits.check",
    "controls.describe",
    "controls.run",
    "controls.set",
    "view.open",
    "view.frame",
    "view.input",
    "view.list",
    "view.close",
    "events.subscribe",
    "events.unsubscribe",
    "lifecycle.info",
    "lifecycle.checkpoint",
    "lifecycle.restore",
    "lifecycle.open",
    "lifecycle.save",
    "lifecycle.save_as",
    "lifecycle.quit",
];

/// The most steps one script may have.
const MAX_STEPS: usize = 10_000;
/// The most changes one event lists; the rest are counted.
const MAX_CHANGES: usize = 2_000;
/// Events kept for a host that does not collect them.
const MAX_EVENTS: usize = 256;

/// Why a request was refused. The design is as it was before the request.
#[derive(Clone, Debug, PartialEq)]
pub struct Failure {
    /// A word programs can rely on: `WNP_…` is the contract's, `FORMA_…` is FORMA's.
    pub code: &'static str,
    /// What went wrong, for a person or a model to read.
    pub message: String,
    /// More, as data.
    pub details: Option<Value>,
}

impl Failure {
    pub(crate) fn new(code: &'static str, message: impl Into<String>) -> Self {
        Failure { code, message: message.into(), details: None }
    }
    pub(crate) fn with(mut self, details: Value) -> Self {
        self.details = Some(details);
        self
    }
}

/// Refuses the request's own arguments.
pub(crate) fn bad(message: impl Into<String>) -> Failure {
    Failure::new("WNP_BAD_ARGS", message)
}

/// What is asked for is not in the design.
pub(crate) fn missing(message: impl Into<String>) -> Failure {
    Failure::new("FORMA_NOT_FOUND", message)
}

impl From<EngineError> for Failure {
    fn from(e: EngineError) -> Self {
        let code = match &e {
            EngineError::UnknownCommand(_) => "FORMA_NOT_FOUND",
            EngineError::BadParams { .. } => "WNP_BAD_ARGS",
            EngineError::Disabled(..) => "FORMA_UNAVAILABLE",
            EngineError::FileChangedOnDisk(_) => "FORMA_FILE_CHANGED",
            _ => "FORMA_REFUSED",
        };
        Failure::new(code, e.to_string())
    }
}

/// What a request that went through gives back.
#[derive(Clone, Debug, PartialEq)]
pub struct Reply {
    pub value: Value,
    pub class: Class,
    /// The engine's revision after the request.
    pub revision: u64,
    /// The label of the undo step the request made, when it made one.
    pub undo: Option<String>,
}

/// A way back, and the file it is written to.
pub(crate) struct Checkpoint {
    pub file: String,
    pub note: Option<String>,
    /// The session's number for it.
    pub held: u64,
}

/// The design as the last request left it, to tell what the next one changes.
#[derive(Default)]
struct Seen {
    document: String,
    design_revision: u64,
    doc: Option<Arc<Document>>,
    bodies: BTreeMap<String, (Body, bool)>,
    selected: BTreeSet<String>,
    selection: Vec<Sel>,
}

/// One design and everything Wish Pro can ask of it.
pub struct Engine {
    pub(crate) session: Session,
    /// Where checkpoints and pictures are written; none in a web page.
    pub(crate) run_dir: Option<PathBuf>,
    pub(crate) revision: u64,
    pub(crate) views: BTreeMap<String, View>,
    pub(crate) views_opened: u64,
    pub(crate) checkpoints: Vec<Checkpoint>,
    checkpoints_taken: u64,
    seen: Seen,
    files: Vec<Value>,
    events: VecDeque<Value>,
    quitting: bool,
}

impl Engine {
    /// An engine on `session`. Checkpoints and pictures go into `run_dir`, which has to exist.
    pub fn new(session: Session, run_dir: Option<PathBuf>) -> Self {
        let mut engine = Engine {
            session,
            run_dir,
            revision: 0,
            views: BTreeMap::new(),
            views_opened: 0,
            checkpoints: Vec::new(),
            checkpoints_taken: 0,
            seen: Seen::default(),
            files: Vec::new(),
            events: VecDeque::new(),
            quitting: false,
        };
        engine.settle();
        engine.events.clear();
        engine
    }

    /// Whether the host asked the engine to end.
    pub fn quitting(&self) -> bool {
        self.quitting
    }

    /// The events since the last call of this, oldest first.
    pub fn take_events(&mut self) -> Vec<Value> {
        self.events.drain(..).collect()
    }

    /// How often the design or what is selected in it changed.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// The design as a file, as a checkpoint writes it.
    pub fn design_file(&self) -> Result<Vec<u8>, String> {
        forma_engine::io::write_design(&self.session.design()).map_err(|e| e.to_string())
    }

    /// Answers one request. A request that fails changes nothing.
    pub fn call(&mut self, op: &str, args: &Value) -> Result<Reply, Failure> {
        if !args.is_object() && !args.is_null() {
            return Err(bad("`args` must be an object"));
        }
        let class = class::op(op, args);
        let before = self.session.undo.last().map(|s| s.id);
        let value = self.answer(op, args);
        self.settle();
        let undo = self.session.undo.last().filter(|s| Some(s.id) != before && class >= Class::Mutate).map(|s| s.label.clone());
        value.map(|value| Reply { value, class, revision: self.revision, undo })
    }

    /// Which events the one who asks gets from now on; whoever carries the messages sends them.
    fn follow(&self, args: &Value, on: bool) -> Result<Value, Failure> {
        let kinds = crate::args::texts(args, "kinds", 16)?;
        if let Some(unknown) = kinds.iter().find(|kind| *kind != "state") {
            return Err(bad(format!("FORMA has no events of the kind `{unknown}`")));
        }
        Ok(json!({"subscriptions": if on { vec!["state"] } else { Vec::new() }, "revision": self.revision}))
    }

    fn answer(&mut self, op: &str, args: &Value) -> Result<Value, Failure> {
        match op {
            "hello" => Ok(self.hello()),
            "policy.classify" => Ok(json!({"class": class::op(text(args, "op")?, args.get("args").unwrap_or(&Value::Null)).word()})),
            "events.subscribe" | "events.unsubscribe" => self.follow(args, op == "events.subscribe"),
            "catalog.search" => self.search(args),
            "catalog.describe" => self.describe(args),
            "catalog.stats" => Ok(json!({"commands": forma_engine::command_specs().len()})),
            "state.inspect" => self.inspect(args),
            "state.get" => paths::get(self, args),
            "state.set" => paths::set(self, args),
            "data.list" => paths::listed(self, args),
            "ops.call" => self.call_command(args),
            "exec.run" => self.run_script(args),
            "measure.describe" => Ok(proof::describe()),
            "measure.run" => proof::measure(self, args),
            "limits.check" => proof::check(self, args),
            "controls.describe" => controls::describe(self),
            "controls.run" => controls::run(self, args),
            "controls.set" => controls::set(self, args),
            "view.open" => view::open(self, args),
            "view.frame" => view::frame(self, args),
            "view.input" => view::input(self, args),
            "view.list" => Ok(view::listed(self)),
            "view.close" => view::close(self, args),
            "lifecycle.info" => Ok(self.info()),
            "lifecycle.checkpoint" => self.checkpoint(maybe_text(args, "note")?.map(str::to_owned)),
            "lifecycle.restore" => self.restore(text(args, "file")?),
            "lifecycle.open" => self.open(text(args, "path")?),
            "lifecycle.save" => self.save(None, false),
            "lifecycle.save_as" => self.save(Some(text(args, "path")?), flag(args, "overwrite")?),
            "lifecycle.quit" => {
                self.quitting = true;
                Ok(json!({"quitting": true}))
            }
            other => Err(Failure::new("WNP_UNKNOWN_OP", format!("FORMA has no op `{other}`")).with(json!({"ops": OPS}))),
        }
    }

    fn hello(&self) -> Value {
        json!({
            "wnp": 1,
            "bridge": format!("forma-wnp {}", env!("CARGO_PKG_VERSION")),
            "engine": {
                "id": "forma",
                "domain": "cad",
                "runtime": format!("FORMA {} ({})", env!("CARGO_PKG_VERSION"), forma_engine::io::source_commit()),
                "exec": {"language": "json"},
            },
            "capabilities": ["catalog", "state", "data", "ops", "exec", "events", "checkpoints", "policy", "view", "controls", "measure"],
            "ops": OPS,
            "events": {"kinds": ["state"]},
            "view": view::capabilities(self),
            "measure": proof::describe(),
            "units": "mm",
            "runDir": self.run_dir,
            "file": self.session.path,
            "revision": self.revision,
        })
    }

    /// Runs one command of FORMA's.
    pub(crate) fn run(&mut self, id: &str, params: &Value) -> Result<Value, Failure> {
        let none = json!({});
        Ok(self.session.execute(id, if params.is_null() { &none } else { params })?)
    }

    /// Runs `work` as one step: one entry in the undo history however many commands it takes, and
    /// the design as it was when one of them fails.
    pub(crate) fn one_step<T>(&mut self, label: Option<&str>, work: impl FnOnce(&mut Self) -> Result<T, Failure>) -> Result<T, Failure> {
        let back = self.session.held_checkpoint();
        let before = self.session.undo.last().map(|s| s.id);
        let done = match work(self) {
            Ok(done) => done,
            Err(failure) => {
                self.session.restore_checkpoint(back)?;
                return Err(failure);
            }
        };
        self.session.drop_checkpoint(back);
        let undo = &mut self.session.undo;
        // The history may have dropped its oldest steps meanwhile, so the first new one is found
        // by what came before it.
        let start = before.and_then(|id| undo.iter().position(|s| s.id == id)).map_or(0, |i| i + 1);
        let steps = undo.iter().skip(start).map(|s| s.steps).sum();
        if undo.len() > start {
            undo.truncate(start + 1);
            if let Some(step) = undo.last_mut() {
                step.steps = steps;
                if let Some(label) = label {
                    step.label = label.to_owned();
                }
            }
        }
        Ok(done)
    }

    fn search(&mut self, args: &Value) -> Result<Value, Failure> {
        let limit = count(args, "limit", 12, 50)?;
        let query = text(args, "query")?;
        let specs = forma_engine::command_specs();
        let asked = json!({"query": query, "limit": limit});
        let mut found = forma_mcp::find::find_commands(&specs, asked.as_object().unwrap_or(&serde_json::Map::new())).map_err(bad)?;
        let total = found.get("total").cloned().unwrap_or_default();
        let mut results = match found.get_mut("matches").map(Value::take) {
            Some(Value::Array(results)) => results,
            _ => Vec::new(),
        };
        for one in &mut results {
            let class = one.get("id").and_then(Value::as_str).map(|id| class::command(id, &Value::Null).word());
            one["kind"] = json!("command");
            one["class"] = json!(class);
        }
        Ok(json!({"query": query, "total": total, "results": results}))
    }

    fn describe(&mut self, args: &Value) -> Result<Value, Failure> {
        let id = text(args, "id")?;
        let mut entry = self.run("engine.describe", &json!({"command": id}))?;
        entry["kind"] = json!("command");
        entry["class"] = json!(class::command(id, &Value::Null).word());
        Ok(entry)
    }

    /// The design in short: what there is, by name, and what is wrong with it.
    fn inspect(&mut self, args: &Value) -> Result<Value, Failure> {
        let limit = count(args, "limit", 200, 2_000)?;
        let design = self.run("document.inspect", &json!({"bodies": false, "timeline": "summary"}))?;
        let bodies = paths::bodies(self, limit)?;
        let world = self.session.world_state()?;
        let parameters = design["params"].as_array().map(Vec::as_slice).unwrap_or_default();
        let timeline = design["timeline"].as_array().map(Vec::as_slice).unwrap_or_default();
        let selected = self.selected_bodies();
        let mut materials: BTreeMap<&str, usize> = BTreeMap::new();
        for body in &bodies {
            if let Some(name) = body["material"].as_str() {
                *materials.entry(name).or_default() += 1;
            }
        }
        let objects: Vec<Value> = bodies
            .iter()
            .map(|b| {
                json!({
                    "name": b["name"], "type": "BODY", "parent": null, "visible": b["visible"], "location": b["center"], "size": b["size"],
                    "faces": b["faces"], "volume": b["volume"], "closed": b["closed"], "materials": [b["material"]], "error": b["error"],
                })
            })
            .collect();
        Ok(json!({
            "scene": design["name"],
            "units": "mm",
            "displayUnits": design["units"],
            "filepath": design["path"],
            "dirty": design["dirty"],
            "selected": selected,
            "active": selected.last(),
            "objectCount": world.bodies.len(),
            "objects": objects,
            "collections": self.session.doc.components.iter().take(limit).map(|c| json!({
                "name": c.name, "objects": self.session.doc.features.iter().filter(|f| f.component == c.id).count(), "children": [],
            })).collect::<Vec<_>>(),
            "materials": materials.iter().map(|(name, users)| json!({"name": name, "users": users, "nodes": false})).collect::<Vec<_>>(),
            "parameters": parameters.iter().take(limit).map(|p| json!({
                "name": p["name"], "expression": p["expression"], "value": p["value"], "unit": p["unit"], "comment": p["comment"], "error": p["error"],
            })).collect::<Vec<_>>(),
            "timeline": timeline.iter().take(limit).collect::<Vec<_>>(),
            "revision": self.revision,
        }))
    }

    fn call_command(&mut self, args: &Value) -> Result<Value, Failure> {
        let id = text(args, "idname")?;
        let params = args.get("props").cloned().unwrap_or_else(|| json!({}));
        if !params.is_object() && !params.is_null() {
            return Err(bad("`props` must be an object"));
        }
        let name = forma_engine::find_command(id).map_or(id, |c| c.id);
        let kept = if REPLACES_DESIGN.contains(&name) { self.keep()? } else { None };
        let label = maybe_text(args, "undo")?;
        // A step that has no history of its own (an undo, a save) is not put into one.
        let mut value = if class::command(name, &params) == Class::Mutate && forma_engine::find_command(name).is_some_and(|c| c.undoable) {
            self.one_step(label, |engine| engine.run(id, &params))?
        } else {
            self.run(id, &params)?
        };
        if let (Some(kept), Some(fields)) = (kept, value.as_object_mut()) {
            fields.insert("kept".into(), json!(kept));
        }
        Ok(value)
    }

    /// A list of commands as one step: all of them, or none.
    fn run_script(&mut self, args: &Value) -> Result<Value, Failure> {
        let steps = script_steps(text(args, "source")?)?;
        if let Some((id, _)) = steps.iter().find(|(id, _)| forma_engine::find_command(id).is_some_and(|c| REPLACES_DESIGN.contains(&c.id))) {
            return Err(bad(format!("`{id}` puts another design in the place of this one, so a script can't take it back; call it on its own")));
        }
        let results = self.one_step(maybe_text(args, "undo")?, |engine| {
            let mut results = Vec::with_capacity(steps.len());
            for (at, (id, params)) in steps.iter().enumerate() {
                let done = engine.run(id, params).map_err(|e| Failure {
                    message: format!("step {} (`{id}`): {}. Nothing was changed.", at + 1, e.message.trim_end_matches('.')),
                    details: Some(json!({"step": at, "command": id})),
                    ..e
                })?;
                results.push(done);
            }
            Ok(results)
        })?;
        Ok(json!({"result": results, "stdout": "", "stderr": ""}))
    }

    fn info(&self) -> Value {
        json!({
            "file": self.session.path,
            "filepath": self.session.path,
            "name": self.session.doc.name,
            "dirty": self.session.is_dirty(),
            "revision": self.revision,
            "checkpoints": self.checkpoints.iter().map(|c| json!({"file": c.file, "note": c.note})).collect::<Vec<_>>(),
        })
    }

    /// Keeps the design as it is now: in the session, to go back to, and as a file in the run
    /// folder, for another FORMA to open.
    fn checkpoint(&mut self, note: Option<String>) -> Result<Value, Failure> {
        // The run folder outlives an engine: a checkpoint never takes the name of an earlier one's.
        let folder = self.run_dir.as_ref().map(|dir| dir.join("checkpoints"));
        let named = |n: u64| format!("checkpoint-{n:03}.json");
        while folder.as_ref().is_some_and(|dir| forma_engine::io::vfs::exists(&dir.join(named(self.checkpoints_taken)).to_string_lossy())) {
            self.checkpoints_taken += 1;
        }
        let file = named(self.checkpoints_taken);
        let path = match folder {
            None => None,
            Some(dir) => {
                let bytes = forma_engine::io::write_design(&self.session.design()).map_err(|e| Failure::new("FORMA_REFUSED", e.to_string()))?;
                let path = dir.join(&file).to_string_lossy().into_owned();
                let unwritten = |e: String| Failure::new("FORMA_FILE", format!("the checkpoint was not written: {e}"));
                forma_engine::io::vfs::create_dir_all(&dir.to_string_lossy()).map_err(|e| unwritten(e.to_string()))?;
                forma_engine::io::vfs::write(&path, &bytes).map_err(|e| unwritten(e.to_string()))?;
                Some(path)
            }
        };
        self.checkpoints_taken += 1;
        let held = self.session.checkpoint();
        self.checkpoints.push(Checkpoint { file: file.clone(), note: note.clone(), held });
        let there: BTreeSet<u64> = self.session.checkpoints().collect();
        self.checkpoints.retain(|c| there.contains(&c.held));
        Ok(json!({"file": file, "path": path, "note": note}))
    }

    /// A checkpoint of a design with unsaved changes that is about to be replaced: nobody's work
    /// is lost because another design was opened.
    fn keep(&mut self) -> Result<Option<Value>, Failure> {
        if !self.session.is_dirty() {
            return Ok(None);
        }
        let name = self.session.doc.name.clone();
        self.checkpoint(Some(format!("{name}, before another design took its place"))).map(Some)
    }

    fn restore(&mut self, file: &str) -> Result<Value, Failure> {
        let held = self.checkpoints.iter().find(|c| c.file == file).map(|c| c.held);
        let held =
            held.ok_or_else(|| missing(format!("there is no checkpoint `{file}`")).with(json!({"checkpoints": self.info()["checkpoints"]})))?;
        self.run("edit.restore_checkpoint", &json!({"checkpoint": held, "keep": true}))?;
        Ok(json!({"file": file, "objects": self.session.world_state()?.bodies.len()}))
    }

    pub(crate) fn open(&mut self, path: &str) -> Result<Value, Failure> {
        let kept = self.keep()?;
        let opened = self.run("doc.open", &json!({"path": path}))?;
        self.files.push(json!({"event": "load", "filepath": path}));
        Ok(json!({"path": path, "file": path, "kept": kept, "warnings": opened["warnings"]}))
    }

    /// Puts an empty design in the place of the open one.
    pub(crate) fn start_new(&mut self) -> Result<Value, Failure> {
        let kept = self.keep()?;
        self.run("file.new", &json!({}))?;
        self.files.push(json!({"event": "load", "filepath": null}));
        Ok(json!({"kept": kept}))
    }

    /// Writes the design to its own file, or to `path`. A file that is there already and is not
    /// this design's is left alone unless `overwrite` says so.
    pub(crate) fn save(&mut self, path: Option<&str>, overwrite: bool) -> Result<Value, Failure> {
        let own = self.session.path.clone();
        if let Some(path) = path
            && !overwrite
            && own.as_deref().is_none_or(|own| !forma_engine::io::vfs::same_file(own, path))
            && forma_engine::io::vfs::exists(path)
        {
            return Err(Failure::new("FORMA_FILE_EXISTS", format!("{path} is there already; choose another name, or say `overwrite`")));
        }
        match path {
            Some(path) => self.run("file.save_as", &json!({"path": path}))?,
            None if own.is_none() => return Err(bad("the design has no file yet; give it one with lifecycle.save_as")),
            None => self.run("file.save", &json!({}))?,
        };
        let path = self.session.path.clone();
        self.files.push(json!({"event": "save", "filepath": path}));
        Ok(json!({"path": path}))
    }

    /// The bodies that are selected, whole or by a face or an edge, in the order they were picked.
    pub(crate) fn selected_bodies(&self) -> Vec<String> {
        let mut names: Vec<String> = Vec::new();
        for picked in self.session.selected_items().unwrap_or_default() {
            if let Sel::Body { name: body } | Sel::Face { body, .. } | Sel::Edge { body, .. } = picked
                && !names.contains(&body)
            {
                names.push(body);
            }
        }
        names
    }

    /// Compares the design with the last look at it. What changed moves the revision on and
    /// becomes one event.
    fn settle(&mut self) {
        let design_revision = self.session.design_revision();
        let selection = self.session.selected_items().unwrap_or_default();
        let same_design = self.seen.document == self.session.document_id && self.seen.design_revision == design_revision;
        if same_design && self.seen.selection == selection && self.files.is_empty() {
            return;
        }
        let mut changes: Vec<(&str, String, Vec<&str>)> = Vec::new();
        if !same_design {
            self.compare(&mut changes);
        }
        let selected: BTreeSet<String> = self.selected_bodies().into_iter().collect();
        if selection != self.seen.selection {
            for name in selected.symmetric_difference(&self.seen.selected) {
                match changes.iter_mut().find(|(kind, n, _)| *kind == "bodies" && n == name) {
                    Some((_, _, how)) => how.push("select"),
                    None => changes.push(("bodies", name.clone(), vec!["select"])),
                }
            }
        }
        self.seen.document.clone_from(&self.session.document_id);
        self.seen.design_revision = design_revision;
        self.seen.doc = Some(self.session.doc.clone());
        self.seen.selected = selected;
        self.seen.selection = selection;
        self.revision += 1;
        let overflow = changes.len().saturating_sub(MAX_CHANGES);
        let changes: Vec<Value> =
            changes.into_iter().take(MAX_CHANGES).map(|(id_type, name, kind)| json!({"idType": id_type, "name": name, "kind": kind})).collect();
        let files = std::mem::take(&mut self.files);
        if self.events.len() >= MAX_EVENTS {
            self.events.pop_front();
        }
        self.events.push_back(json!({"event": "state/delta", "data": {
            "revision": self.revision, "changes": changes, "overflow": overflow, "file": files, "coalescedMs": 0,
        }}));
    }

    fn compare(&mut self, changes: &mut Vec<(&'static str, String, Vec<&'static str>)>) {
        let world = self.session.world_state().ok();
        let now: BTreeMap<String, (Body, bool)> =
            world.iter().flat_map(|w| &w.bodies).map(|b| (b.name.clone(), (b.body.clone(), self.session.body_visible(&b.name)))).collect();
        for (name, (body, shown)) in &now {
            let how = match self.seen.bodies.get(name) {
                None => vec!["add"],
                Some((old, was_shown)) => {
                    let mut how = Vec::new();
                    if !body.same_shape(old) {
                        how.push("geometry");
                    } else if !body.same(old) {
                        how.push("shading");
                    }
                    if shown != was_shown {
                        how.push("set");
                    }
                    how
                }
            };
            if !how.is_empty() {
                changes.push(("bodies", name.clone(), how));
            }
        }
        changes.extend(self.seen.bodies.keys().filter(|name| !now.contains_key(*name)).map(|name| ("bodies", name.clone(), vec!["remove"])));
        self.seen.bodies = now;

        let (doc, before) = (&self.session.doc, self.seen.doc.take());
        let none = Vec::new();
        let old: BTreeMap<u64, _> = before.as_ref().map_or(&none, |d| &d.features).iter().map(|f| (f.id, f)).collect();
        for f in &doc.features {
            match old.get(&f.id) {
                None => changes.push(("features", f.name.clone(), vec!["add"])),
                Some(was) if *was != f => changes.push(("features", f.name.clone(), vec!["set"])),
                Some(_) => {}
            }
        }
        let there: BTreeSet<u64> = doc.features.iter().map(|f| f.id).collect();
        changes.extend(old.values().filter(|f| !there.contains(&f.id)).map(|f| ("features", f.name.clone(), vec!["remove"])));

        let no_params = Vec::new();
        let old: BTreeMap<&str, _> = before.as_ref().map_or(&no_params, |d| &d.params).iter().map(|p| (p.name.as_str(), p)).collect();
        for p in &doc.params {
            match old.get(p.name.as_str()) {
                None => changes.push(("parameters", p.name.clone(), vec!["add"])),
                Some(was) if *was != p => changes.push(("parameters", p.name.clone(), vec!["set"])),
                Some(_) => {}
            }
        }
        let there: BTreeSet<&str> = doc.params.iter().map(|p| p.name.as_str()).collect();
        changes.extend(old.keys().filter(|name| !there.contains(*name)).map(|name| ("parameters", (*name).to_owned(), vec!["remove"])));
    }
}

/// The answer to one request, as the contract writes both: `{id, op, args}`, and `{id, ok}` with
/// `result` or `error`.
pub fn answer(engine: &mut Engine, message: &Value) -> Value {
    let id = &message["id"];
    let Some(op) = message["op"].as_str().filter(|_| id.is_number()) else {
        return told(id, Err(Failure::new("WNP_BAD_FRAME", "a request has a number `id` and an `op`")), 0);
    };
    let started = web_time::Instant::now();
    let reply = engine.call(op, message.get("args").unwrap_or(&Value::Null));
    told(id, reply, started.elapsed().as_millis())
}

pub(crate) fn told(id: &Value, reply: Result<Reply, Failure>, took: u128) -> Value {
    match reply {
        Ok(reply) => {
            let mut result = json!({"value": reply.value, "class": reply.class.word(), "revision": reply.revision, "elapsedMs": took});
            if let Some(undo) = reply.undo {
                result["undo"] = json!(undo);
            }
            json!({"id": id, "ok": true, "result": result})
        }
        Err(f) => json!({"id": id, "ok": false, "error": {"code": f.code, "message": f.message, "details": f.details}}),
    }
}

/// The commands a script names, each with its parameters: a JSON list of `{command, params}`, or
/// an object whose `commands` is that list.
pub(crate) fn script_steps(source: &str) -> Result<Vec<(String, Value)>, Failure> {
    let script: Value = serde_json::from_str(source).map_err(|e| bad(format!("`source` must be a JSON list of {{command, params}}: {e}")))?;
    let steps = if script.is_array() { json!({"commands": script}) } else { script };
    list(&steps, "commands", MAX_STEPS)?
        .iter()
        .enumerate()
        .map(|(at, step)| {
            let id = step.get("command").and_then(Value::as_str).ok_or_else(|| bad(format!("step {} has no `command`", at + 1)))?;
            Ok((id.to_owned(), step.get("params").cloned().unwrap_or_else(|| json!({}))))
        })
        .collect()
}
