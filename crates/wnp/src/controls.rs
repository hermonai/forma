//! The everyday controls: the row of buttons and the property panel any design program has, said
//! as data. Wish Pro draws them; it has no line of code about FORMA.
use serde_json::{Value, json};

use crate::args::{maybe_text, text};
use crate::engine::{Engine, Failure, bad, missing};
use crate::paths;

/// What FORMA opens, reads into the design and writes, by file name ending.
const OPENS: &[&str] = &[".sc", ".scprt", ".scasm", ".step", ".stp", ".igs", ".3mf", ".stl", ".obj", ".glb", ".3dm", ".fcstd"];
const IMPORTS: &[&str] = &[".step", ".stp", ".stl", ".obj", ".3mf"];
const EXPORTS: &[&str] = &[".step", ".stl", ".3mf", ".obj", ".glb"];

/// The most fields the property panel shows of one body.
const MAX_FIELDS: usize = 40;
/// Where the next body goes: this far beside what is there, in mm.
const GAP: f64 = 10.0;

const ADD: &[(&str, &str)] = &[
    ("add.box", "Box"),
    ("add.cylinder", "Cylinder"),
    ("add.sphere", "Sphere"),
    ("add.cone", "Cone"),
    ("add.torus", "Torus"),
    ("add.wedge", "Wedge"),
];

pub(crate) fn describe(engine: &mut Engine) -> Result<Value, Failure> {
    let selected = engine.selected_bodies();
    let (any, pair) = (!selected.is_empty(), selected.len() >= 2);
    let (undo, redo) = (!engine.session.undo.is_empty(), !engine.session.redo.is_empty());
    let has_bodies = !engine.session.world_state()?.bodies.is_empty();
    let has_file = engine.session.path.is_some();
    let dirty = engine.session.is_dirty();
    let control = |id: &str, label: &str, enabled: bool| json!({"id": id, "label": label, "enabled": enabled});
    Ok(json!({
        "file": {"path": engine.session.path, "dirty": dirty, "extension": ".sc", "open": OPENS, "import": IMPORTS, "export": EXPORTS},
        "groups": [
            {"id": "file", "label": "File", "controls": [
                control("file.new", "New", true),
                control("file.open", "Open", true),
                control("file.save", "Save", has_file && dirty),
                control("file.saveAs", "Save As", true),
                control("file.import", "Import", true),
                control("file.export", "Export", has_bodies),
            ]},
            {"id": "history", "label": "History", "controls": [control("history.undo", "Undo", undo), control("history.redo", "Redo", redo)]},
            {"id": "add", "label": "Add", "menu": true, "controls": ADD.iter().map(|(id, label)| control(id, label, true)).collect::<Vec<_>>()},
            {"id": "edit", "label": "Edit", "controls": [control("edit.duplicate", "Duplicate", any), control("edit.delete", "Delete", any)]},
            {"id": "modify", "label": "Modify", "menu": true, "controls": [
                control("modify.fillet", "Fillet", any),
                control("modify.chamfer", "Chamfer", any),
                control("modify.union", "Join", pair),
                control("modify.cut", "Cut", pair),
                control("modify.intersect", "Intersect", pair),
                control("modify.mirror", "Mirror", any),
            ]},
        ],
        "selection": selection(engine, &selected)?,
    }))
}

/// The panel of the body picked last, or of the design's own parameters when nothing is picked.
fn selection(engine: &mut Engine, selected: &[String]) -> Result<Value, Failure> {
    let rows = paths::parameters(engine)?;
    let Some(name) = selected.last() else {
        let fields: Vec<Value> = rows.iter().filter(|r| r["source"] == "user").take(MAX_FIELDS).filter_map(|r| parameter(r, None)).collect();
        if fields.is_empty() {
            return Ok(Value::Null);
        }
        return Ok(json!({"name": engine.session.doc.name, "type": "DESIGN", "count": 0, "fields": fields}));
    };
    let body = paths::one_body(engine, name)?;
    let mut fields = vec![
        json!({"id": "name", "label": "Name", "kind": "text", "value": name}),
        json!({"id": "visible", "label": "Visible", "kind": "toggle", "value": body["visible"]}),
    ];
    if body["center"].is_array() {
        fields.push(json!({"id": "location", "label": "Center", "kind": "vector", "value": body["center"], "unit": "mm"}));
    }
    if let Some(color) = color(engine, name) {
        fields.push(json!({"id": "color", "label": "Color", "kind": "color", "value": color}));
    }
    fields.push(json!({"id": "own.material", "label": "Material", "kind": "text", "value": body["material"]}));
    // The sizes the body was made with: those of every feature that made or changed it.
    let made = engine.run("model.body_features", &json!({"body": name}))?;
    let features: Vec<&str> =
        made["bodies"][0]["features"].as_array().map(Vec::as_slice).unwrap_or_default().iter().filter_map(|f| f["name"].as_str()).collect();
    let own = rows.iter().filter(|r| r["feature"].as_str().is_some_and(|f| features.contains(&f)));
    fields.extend(own.filter_map(|r| parameter(r, r["feature"].as_str())).take(MAX_FIELDS));
    Ok(json!({"name": name, "type": "BODY", "count": selected.len(), "fields": fields}))
}

/// A row of the parameters table as a field: a plain number as a number, a formula as its text,
/// so that it is seen and not lost by a slip.
fn parameter(row: &Value, feature: Option<&str>) -> Option<Value> {
    let name = row["name"].as_str()?;
    if row["read_only"] == true {
        return None;
    }
    let what = row["input"].as_str().filter(|s| !s.is_empty()).unwrap_or(name);
    let label = feature.map_or_else(|| what.to_owned(), |feature| format!("{feature}: {what}"));
    let (unit, expression) = (row["unit"].as_str().unwrap_or_default(), row["expression"].as_str().unwrap_or_default());
    let shown = expression.strip_suffix(unit).unwrap_or(expression).trim();
    let id = format!("own.parameter.{name}");
    Some(match shown.parse::<f64>().ok().filter(|x| x.is_finite()) {
        Some(number) => json!({"id": id, "label": label, "kind": "number", "value": number, "unit": unit}),
        None => json!({"id": id, "label": label, "kind": "text", "value": expression}),
    })
}

/// The colour a body has been given, as three shares of one.
fn color(engine: &Engine, name: &str) -> Option<[f64; 3]> {
    let world = engine.session.world_state().ok()?;
    Some(world.body(name)?.body.color()?.map(f64::from))
}

/// The corner at which the next body stands clear of the others.
fn beside(engine: &Engine) -> Result<f64, Failure> {
    let world = engine.session.world_state()?;
    let right = world.bodies.iter().filter(|b| engine.session.body_visible(&b.name)).map(|b| b.mesh_bounds().max.x).filter(|x| x.is_finite());
    Ok(right.reduce(f64::max).map_or(0.0, |x| (x + GAP).ceil()))
}

pub(crate) fn run(engine: &mut Engine, args: &Value) -> Result<Value, Failure> {
    let id = text(args, "id")?;
    let path = maybe_text(args, "path")?;
    let needs_path = || path.ok_or_else(|| bad(format!("`{id}` needs a `path`")));
    match id {
        "file.new" => engine.start_new()?,
        "file.open" => engine.open(needs_path()?)?,
        "file.save" => engine.save(None, false)?,
        "file.saveAs" => engine.save(Some(needs_path()?), crate::args::flag(args, "overwrite")?)?,
        "file.export" => {
            let path = needs_path()?;
            if forma_engine::io::vfs::exists(path) && !crate::args::flag(args, "overwrite")? {
                return Err(Failure::new("FORMA_FILE_EXISTS", format!("{path} is there already; choose another name")));
            }
            engine.run("file.export", &json!({"path": path}))?;
            return Ok(json!({"done": true, "path": path}));
        }
        "file.import" => {
            let path = needs_path()?;
            let ending = path.rsplit('.').next().unwrap_or_default().to_ascii_lowercase();
            let command = if matches!(ending.as_str(), "step" | "stp") { "file.insert_step" } else { "file.insert_mesh" };
            engine.one_step(Some("Import"), |engine| engine.run(command, &json!({"path": path})))?
        }
        "history.undo" => engine.run("edit.undo", &json!({}))?,
        "history.redo" => engine.run("edit.redo", &json!({}))?,
        _ => {
            let before: Vec<String> = engine.session.world_state()?.bodies.iter().map(|b| b.name.clone()).collect();
            engine.one_step(None, |engine| change(engine, id))?;
            // What was just made is what a person wants to work on next.
            let after: Vec<String> = engine.session.world_state()?.bodies.iter().map(|b| b.name.clone()).collect();
            let made: Vec<Value> = after.iter().filter(|n| !before.contains(n)).map(|n| json!({"type": "body", "name": n})).collect();
            if !made.is_empty() {
                engine.run("select.set", &json!({"items": made}))?;
            }
            Value::Null
        }
    };
    Ok(json!({"done": true, "selected": engine.selected_bodies(), "path": engine.session.path}))
}

/// A command on the design, or on what is selected in it.
fn change(engine: &mut Engine, id: &str) -> Result<Value, Failure> {
    if id.starts_with("add.") {
        let x = beside(engine)?;
        // Each stands on the ground, clear of the last, at a size that is easy to grab.
        return match id {
            "add.box" => engine.run("solid.box", &json!({"length": 20, "width": 20, "height": 20, "corner": [x, -10, 0], "operation": "new"})),
            "add.cylinder" => engine.run("solid.cylinder", &json!({"radius": 10, "height": 20, "base": [x + 10.0, 0, 0], "operation": "new"})),
            "add.sphere" => engine.run("solid.sphere", &json!({"radius": 10, "center": [x + 10.0, 0, 10], "operation": "new"})),
            "add.cone" => engine.run("solid.cone", &json!({"radius": 10, "height": 20, "base": [x + 10.0, 0, 0], "operation": "new"})),
            "add.torus" => engine.run("solid.torus", &json!({"major": 10, "minor": 4, "center": [x + 14.0, 0, 4], "operation": "new"})),
            "add.wedge" => engine.run(
                "solid.wedge",
                &json!({"length": 20, "width": 20, "height": 20, "top_x_min": 5, "top_x_max": 15, "top_z_min": 0, "top_z_max": 20,
                    "corner": [x, -10, 0], "operation": "new"}),
            ),
            _ => Err(no_control(id)),
        };
    }
    let selected = engine.selected_bodies();
    if selected.is_empty() {
        return Err(bad("select a body first"));
    }
    match id {
        "edit.delete" => {
            let items: Vec<Value> = selected.iter().map(|name| json!({"type": "body", "name": name})).collect();
            engine.run("selection.delete", &json!({"items": items}))
        }
        "edit.duplicate" => {
            let bounds = selected.iter().filter_map(|name| Some(engine.session.world_state().ok()?.body(name)?.mesh_bounds()));
            let left = bounds.map(|b| b.min.x).fold(f64::INFINITY, f64::min);
            let by = beside(engine)? - left;
            engine.run("solid.move", &json!({"bodies": selected, "translate": [by, 0, 0], "copy": true}))
        }
        "modify.fillet" | "modify.chamfer" => round(engine, id == "modify.fillet"),
        "modify.union" | "modify.cut" | "modify.intersect" => {
            let (target, tools) = selected.split_first().filter(|(_, tools)| !tools.is_empty()).ok_or_else(|| bad("select two bodies or more"))?;
            let operation = match id {
                "modify.union" => "join",
                "modify.cut" => "cut",
                _ => "intersect",
            };
            engine.run("solid.combine", &json!({"target": target, "tools": tools, "operation": operation}))
        }
        "modify.mirror" => engine.run("solid.mirror", &json!({"bodies": selected, "plane": "YZ"})),
        _ => Err(no_control(id)),
    }
}

/// Rounds or bevels the edges picked, those around the faces picked, or every edge of the bodies
/// picked whole, by a size that suits the smallest of them.
fn round(engine: &mut Engine, fillet: bool) -> Result<Value, Failure> {
    use forma_engine::Sel;
    let (mut edges, mut smallest) = (Vec::new(), f64::INFINITY);
    for item in engine.session.selected_items()? {
        let name = match &item {
            Sel::Body { name } | Sel::Edge { body: name, .. } | Sel::Face { body: name, .. } => name.clone(),
            _ => continue,
        };
        let size = paths::one_body(engine, &name)?;
        smallest = size["size"].as_array().map(Vec::as_slice).unwrap_or_default().iter().filter_map(Value::as_f64).fold(smallest, f64::min);
        if let Sel::Edge { index, .. } = item {
            edges.push(json!({"body": name, "index": index}));
            continue;
        }
        let face = if let Sel::Face { index, .. } = item { Some(index) } else { None };
        let listed = engine.run("model.edges", &json!({"body": name}))?;
        let of_face =
            |edge: &Value| face.is_none_or(|face| edge["faces"].as_array().is_some_and(|f| f.iter().any(|f| f.as_u64() == u64::try_from(face).ok())));
        let all = listed["edges"].as_array().map(Vec::as_slice).unwrap_or_default();
        edges.extend(
            all.iter()
                .enumerate()
                .filter(|(_, edge)| of_face(edge))
                .map(|(at, edge)| json!({"body": name, "index": edge["index"].as_u64().unwrap_or(at as u64)})),
        );
    }
    if edges.is_empty() {
        return Err(bad("there is no edge to round there"));
    }
    let size = ((smallest / 10.0) * 10.0).round() / 10.0;
    let size = if size.is_finite() { size.clamp(0.1, 2.0) } else { 1.0 };
    if fillet {
        engine.run("solid.fillet", &json!({"edges": edges, "radius": size}))
    } else {
        engine.run("solid.chamfer", &json!({"edges": edges, "distance": size}))
    }
}

fn no_control(id: &str) -> Failure {
    missing(format!("FORMA has no control `{id}`"))
}

pub(crate) fn set(engine: &mut Engine, args: &Value) -> Result<Value, Failure> {
    let field = text(args, "field")?;
    let value = args.get("value").cloned().ok_or_else(|| bad("`value` is missing"))?;
    if let Some(name) = field.strip_prefix("own.parameter.") {
        let changed = json!({"name": name, "expression": value});
        engine.one_step(None, |engine| engine.run("parameters.change", &changed))?;
        return Ok(json!({"field": field, "value": value}));
    }
    let name = engine.selected_bodies().pop().ok_or_else(|| bad("select a body first"))?;
    let at = |part: &str| format!("bodies[{}].{part}", Value::from(name.as_str()));
    let assign = |path: String, value: &Value| json!({"assignments": [{"path": path, "value": value}]});
    match field {
        "name" | "visible" => {
            paths::set(engine, &assign(at(field), &value))?;
        }
        "own.material" => {
            paths::set(engine, &assign(at("material"), &value))?;
        }
        "color" => {
            let shares: Vec<f64> = value.as_array().map(Vec::as_slice).unwrap_or_default().iter().filter_map(Value::as_f64).collect();
            let [r, g, b, ..] = shares.as_slice() else { return Err(bad("a colour is three numbers from 0 to 1")) };
            let color = [*r, *g, *b].map(|c| (c.clamp(0.0, 1.0) * 255.0).round());
            paths::set(engine, &assign(at("color"), &json!(color)))?;
        }
        "location" => {
            let to: Vec<f64> =
                value.as_array().map(Vec::as_slice).unwrap_or_default().iter().filter_map(Value::as_f64).filter(|x| x.is_finite()).collect();
            let is = paths::one_body(engine, &name)?;
            let from: Vec<f64> = is["center"].as_array().map(Vec::as_slice).unwrap_or_default().iter().filter_map(Value::as_f64).collect();
            if to.len() != 3 || from.len() != 3 {
                return Err(bad("a place is three numbers, in mm"));
            }
            let by: Vec<f64> = to.iter().zip(&from).map(|(to, from)| to - from).collect();
            if by.iter().any(|mm| *mm != 0.0) {
                engine.one_step(None, |engine| engine.run("solid.move", &json!({"bodies": [name], "translate": by})))?;
            }
        }
        _ => return Err(missing(format!("the panel has no field `{field}`"))),
    }
    Ok(json!({"field": field, "value": value}))
}
