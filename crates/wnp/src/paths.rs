//! The design by path: `parameters["Width"].expression`, `bodies["Bracket"].volume`,
//! `features["Hole1"].diameter`, `design.units`, `selection`.
//!
//! Reading takes a path as far into an item as it goes. Writing runs the command a person would:
//! a parameter's expression is `parameters.change`, a feature's field is `timeline.edit`.
use serde_json::{Map, Value, json};

use crate::args::{count, list, maybe_text, text};
use crate::engine::{Engine, Failure, bad, missing};

/// The most paths one request reads or writes.
const MAX_PATHS: usize = 1_000;
/// The longest path, in steps.
const MAX_STEPS: usize = 32;

const ROOTS: &str = "design, parameters, bodies, features, selection";

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Step {
    Name(String),
    Index(u64),
}

/// The steps of `path`.
pub(crate) fn parse(path: &str) -> Result<Vec<Step>, Failure> {
    let wrong = |why: &str| bad(format!("`{path}`: {why}. A path looks like parameters[\"Width\"].expression or bodies[\"Bracket\"].volume"));
    let mut steps = Vec::new();
    let mut rest = path.trim();
    while !rest.is_empty() {
        if steps.len() >= MAX_STEPS {
            return Err(wrong("too many steps"));
        }
        if let Some(inside) = rest.strip_prefix('[') {
            if inside.starts_with('"') {
                let mut names = serde_json::Deserializer::from_str(inside).into_iter::<String>();
                let name = names.next().and_then(Result::ok).ok_or_else(|| wrong("a name in quotes does not end"))?;
                let after = inside.get(names.byte_offset()..).unwrap_or_default();
                rest = after.strip_prefix(']').ok_or_else(|| wrong("a `[` has no `]`"))?;
                steps.push(Step::Name(name));
            } else {
                let (number, after) = inside.split_once(']').ok_or_else(|| wrong("a `[` has no `]`"))?;
                steps.push(Step::Index(number.trim().parse().map_err(|_| wrong("names go in quotes"))?));
                rest = after;
            }
        } else {
            let dotted = if steps.is_empty() { rest } else { rest.strip_prefix('.').ok_or_else(|| wrong("steps are parted by a dot"))? };
            let end = dotted.find(['.', '[']).unwrap_or(dotted.len());
            let (name, after) = dotted.split_at(end);
            if name.is_empty() {
                return Err(wrong("a step is empty"));
            }
            steps.push(Step::Name(name.to_owned()));
            rest = after;
        }
    }
    if steps.is_empty() { Err(wrong("it is empty")) } else { Ok(steps) }
}

/// The rest of a path, inside an item already read.
fn into(path: &str, mut value: Value, steps: &[Step]) -> Result<Value, Failure> {
    for step in steps {
        let next = match (step, &mut value) {
            (Step::Name(name), Value::Object(fields)) => fields.remove(name),
            (Step::Index(at), Value::Array(items)) => usize::try_from(*at).ok().filter(|at| *at < items.len()).map(|at| items.swap_remove(at)),
            _ => None,
        };
        value = match next {
            Some(next) => next,
            None => {
                let there: Vec<&String> = value.as_object().map(|o| o.keys().collect()).unwrap_or_default();
                return Err(missing(format!("`{path}` is not in the design")).with(json!({"there": there})));
            }
        };
    }
    Ok(value)
}

/// What a body is, in the words of this contract: sizes in mm, mm² and mm³, a mass in g.
fn body(engine: &Engine, measured: &Value) -> Value {
    let name = measured["name"].as_str().unwrap_or_default();
    let corner = |which: &str, axis: usize| measured["bbox"][which][axis].as_f64();
    let along = |f: fn(f64, f64) -> f64| -> Option<Vec<f64>> { (0..3).map(|axis| Some(f(corner("min", axis)?, corner("max", axis)?))).collect() };
    json!({
        "name": name,
        "visible": engine.session.body_visible(name),
        "closed": measured["closed"],
        "size": along(|lo, hi| hi - lo),
        "center": along(|lo, hi| (lo + hi) / 2.0),
        "volume": measured["volume_mm3"],
        "area": measured["area_mm2"],
        "mass": measured["mass_g"],
        "material": measured["material"],
        "centerOfMass": measured["center_of_mass"],
        "bounds": measured["bbox"],
        "faces": measured["faces"],
        "edges": measured["edges"],
        "error": measured["error"],
    })
}

/// The first `limit` bodies, measured.
pub(crate) fn bodies(engine: &mut Engine, limit: usize) -> Result<Vec<Value>, Failure> {
    let measured = engine.run("inspect.measure", &json!({"limit": limit.max(1)}))?;
    Ok(measured["bodies"].as_array().map(Vec::as_slice).unwrap_or_default().iter().take(limit).map(|b| body(engine, b)).collect())
}

/// One body, measured.
pub(crate) fn one_body(engine: &mut Engine, name: &str) -> Result<Value, Failure> {
    let world = engine.session.world_state()?;
    if world.body(name).is_none() {
        let there: Vec<&str> = world.bodies.iter().take(50).map(|b| b.name.as_str()).collect();
        return Err(missing(format!("there is no body `{name}`")).with(json!({"bodies": there})));
    }
    let measured = engine.run("inspect.measure", &json!({"bodies": [name]}))?;
    Ok(body(engine, &measured["bodies"][0]))
}

/// The parameters table, one row a parameter.
pub(crate) fn parameters(engine: &mut Engine) -> Result<Vec<Value>, Failure> {
    let mut listed = engine.run("parameters.list", &json!({}))?;
    match listed.get_mut("parameters").map(Value::take) {
        Some(Value::Array(rows)) => Ok(rows),
        _ => Ok(Vec::new()),
    }
}

/// How a command names the feature a step names: by its id or its name.
fn feature(step: &Step) -> Value {
    match step {
        Step::Name(name) => json!(name),
        Step::Index(id) => json!(id),
    }
}

/// A feature with the fields that can be changed beside its name and state.
fn one_feature(engine: &mut Engine, which: &Step) -> Result<Value, Failure> {
    let read = engine.run("timeline.inspect", &json!({"feature": feature(which)}))?;
    let mut all = match read.get("definition") {
        Some(Value::Object(fields)) => fields.clone(),
        _ => Map::new(),
    };
    let found = engine.session.doc.features.iter().find(|f| match which {
        Step::Name(name) => f.name == *name,
        Step::Index(id) => f.id == *id,
    });
    if let Some(f) = found {
        all.insert("id".into(), json!(f.id));
        all.insert("name".into(), json!(f.name));
        all.insert("suppressed".into(), json!(f.suppressed));
    }
    for key in ["type", "inputs", "error", "warning"] {
        // A field of the feature's own by that name wins.
        all.entry(key).or_insert_with(|| read[key].clone());
    }
    Ok(Value::Object(all))
}

fn read(engine: &mut Engine, path: &str) -> Result<Value, Failure> {
    let steps = parse(path)?;
    let (root, rest) = match steps.split_first() {
        Some((Step::Name(root), rest)) => (root.as_str(), rest),
        _ => return Err(bad(format!("`{path}`: a path starts with one of {ROOTS}"))),
    };
    match root {
        "design" => {
            let d = engine.run("document.inspect", &json!({"bodies": "names", "timeline": "summary"}))?;
            let design = json!({
                "name": d["name"], "units": d["units"], "path": d["path"], "dirty": d["dirty"], "metadata": d["metadata"],
                "bodies": d["bodies"], "timeline": d["timeline"], "parameters": d["params"],
            });
            into(path, design, rest)
        }
        "selection" => {
            let picked = engine.run("selection.get", &json!({}))?;
            into(path, picked, rest)
        }
        "parameters" => {
            let rows = parameters(engine)?;
            match rest.split_first() {
                None => Ok(Value::Array(rows)),
                Some((Step::Name(name), rest)) => {
                    let names: Vec<Value> = rows.iter().take(50).map(|r| r["name"].clone()).collect();
                    let row = rows.into_iter().find(|r| r["name"] == *name);
                    into(path, row.ok_or_else(|| missing(format!("there is no parameter `{name}`")).with(json!({"parameters": names})))?, rest)
                }
                Some((Step::Index(_), rest)) => into(path, Value::Array(rows), rest_from(&steps, rest.len() + 1)),
            }
        }
        "bodies" => match rest.split_first() {
            None => Ok(Value::Array(bodies(engine, 2_000)?)),
            Some((Step::Name(name), rest)) => into(path, one_body(engine, name)?, rest),
            Some((Step::Index(at), rest)) => {
                let world = engine.session.world_state()?;
                let name = usize::try_from(*at).ok().and_then(|at| world.bodies.get(at)).map(|b| b.name.clone());
                let name = name.ok_or_else(|| missing(format!("`{path}`: the design has {} bodies", world.bodies.len())))?;
                into(path, one_body(engine, &name)?, rest)
            }
        },
        "features" => match rest.split_first() {
            None => into(path, engine.run("document.inspect", &json!({"bodies": false, "timeline": "summary"}))?, &[Step::Name("timeline".into())]),
            Some((which, rest)) => into(path, one_feature(engine, which)?, rest),
        },
        _ => Err(bad(format!("`{path}`: a path starts with one of {ROOTS}"))),
    }
}

/// The last `n` of `steps`.
fn rest_from(steps: &[Step], n: usize) -> &[Step] {
    steps.get(steps.len().saturating_sub(n)..).unwrap_or_default()
}

pub(crate) fn get(engine: &mut Engine, args: &Value) -> Result<Value, Failure> {
    if args.get("paths").is_none_or(Value::is_null) {
        return read(engine, text(args, "path")?);
    }
    let (mut values, mut errors) = (Map::new(), Map::new());
    for path in list(args, "paths", MAX_PATHS)? {
        let path = path.as_str().ok_or_else(|| bad("`paths` must hold texts"))?;
        match read(engine, path) {
            Ok(value) => values.insert(path.to_owned(), value),
            Err(e) => errors.insert(path.to_owned(), json!({"code": e.code, "message": e.message})),
        };
    }
    Ok(json!({"values": values, "errors": errors}))
}

/// Runs the command that gives what `path` names the value `value`. Gives back the path to read
/// it at afterwards: a renamed item is found under its new name.
fn write(engine: &mut Engine, path: &str, value: &Value) -> Result<String, Failure> {
    let steps = parse(path)?;
    let here = path.to_owned();
    let as_text = || value.as_str().map(str::to_owned).ok_or_else(|| bad(format!("`{path}` takes text")));
    let as_switch = || value.as_bool().ok_or_else(|| bad(format!("`{path}` takes true or false")));
    let quoted = |name: &str| Value::from(name).to_string();
    let can = |fields: &str| bad(format!("`{path}` can't be set. Here these can: {fields}"));
    match steps.as_slice() {
        [Step::Name(root), Step::Name(field)] if root == "design" => match field.as_str() {
            "units" => engine.run("document.units", &json!({"units": as_text()?})).map(|_| here),
            _ => Err(can("design.units")),
        },
        [Step::Name(root)] if root == "selection" => {
            if !value.is_array() {
                return Err(bad("`selection` takes a list, as selection.get gives it"));
            }
            engine.run("select.set", &json!({"items": value})).map(|_| here)
        }
        [Step::Name(root), Step::Name(name), field @ ..] if root == "parameters" => {
            let known = parameters(engine)?.iter().any(|r| r["name"] == *name);
            match field {
                [] if !known => engine.run("parameters.add", &json!({"name": name, "expression": value})).map(|_| here),
                [Step::Name(field)] if !known && matches!(field.as_str(), "expression" | "value") => {
                    engine.run("parameters.add", &json!({"name": name, "expression": value})).map(|_| here)
                }
                _ if !known => Err(missing(format!("there is no parameter `{name}`; set its expression to add it"))),
                [] => engine.run("parameters.change", &json!({"name": name, "expression": value})).map(|_| here),
                [Step::Name(field)] => match field.as_str() {
                    "expression" | "value" => engine.run("parameters.change", &json!({"name": name, "expression": value})).map(|_| here),
                    "unit" | "comment" => engine.run("parameters.change", &json!({"name": name, field: value})).map(|_| here),
                    "favorite" => engine.run("parameters.favorite", &json!({"name": name, "favorite": as_switch()?})).map(|_| here),
                    "name" => {
                        let new = as_text()?;
                        engine.run("parameters.rename", &json!({"name": name, "new_name": new}))?;
                        Ok(format!("parameters[{}].name", quoted(&new)))
                    }
                    _ => Err(can("expression, value, unit, comment, favorite, name")),
                },
                _ => Err(can("expression, value, unit, comment, favorite, name")),
            }
        }
        [Step::Name(root), Step::Name(name), Step::Name(field)] if root == "bodies" => match field.as_str() {
            "name" => {
                let new = as_text()?;
                engine.run("body.rename", &json!({"body": name, "name": new}))?;
                Ok(format!("bodies[{}].name", quoted(&new)))
            }
            "visible" => engine.run("browser.visibility", &json!({"items": [name], "visible": as_switch()?})).map(|_| here),
            "material" => engine.run("material.assign", &json!({"bodies": [name], "material": as_text()?})).map(|_| here),
            "color" => {
                engine.run("appearance.assign", &json!({"bodies": [name], "color": value}))?;
                Ok(format!("bodies[{}]", quoted(name)))
            }
            _ => Err(can("name, visible, material, color. A body's size is changed through its features and parameters")),
        },
        [Step::Name(root), which, Step::Name(field)] if root == "features" && field == "name" => {
            let new = as_text()?;
            engine.run("timeline.rename", &json!({"feature": feature(which), "name": new}))?;
            Ok(match which {
                Step::Name(_) => format!("features[{}].name", quoted(&new)),
                Step::Index(_) => here,
            })
        }
        [Step::Name(root), which, Step::Name(field)] if root == "features" && field == "suppressed" => {
            engine.run("timeline.suppress", &json!({"feature": feature(which), "suppressed": as_switch()?})).map(|_| here)
        }
        [Step::Name(root), which, fields @ ..] if root == "features" && !fields.is_empty() => {
            let dotted: Vec<&str> = fields
                .iter()
                .map(|s| match s {
                    Step::Name(name) => Ok(name.as_str()),
                    Step::Index(_) => Err(bad(format!("`{path}`: set the whole list, not one entry of it"))),
                })
                .collect::<Result<_, _>>()?;
            let mut set = Map::new();
            set.insert(dotted.join("."), value.clone());
            engine.run("timeline.edit", &json!({"feature": feature(which), "set": set})).map(|_| here)
        }
        _ => Err(can("design.units, parameters[\"…\"], bodies[\"…\"].name, features[\"…\"].<field>, selection")),
    }
}

pub(crate) fn set(engine: &mut Engine, args: &Value) -> Result<Value, Failure> {
    let assignments = list(args, "assignments", MAX_PATHS)?;
    if assignments.is_empty() {
        return Err(bad("`assignments` is empty"));
    }
    let label = maybe_text(args, "undo")?;
    let written = engine.one_step(label, |engine| {
        let mut written = Vec::with_capacity(assignments.len());
        for one in assignments {
            let path = text(one, "path")?;
            let value = one.get("value").ok_or_else(|| bad(format!("`{path}` has no `value`")))?;
            written.push((path.to_owned(), write(engine, path, value)?));
        }
        Ok(written)
    })?;
    // Read back once everything is in place, so that each value is the one the design has now.
    let applied: Vec<Value> = written
        .into_iter()
        .map(|(path, now)| {
            let value = read(engine, &now).unwrap_or(Value::Null);
            json!({"path": path, "value": value})
        })
        .collect();
    Ok(json!({"applied": applied}))
}

pub(crate) fn listed(engine: &mut Engine, args: &Value) -> Result<Value, Failure> {
    let (limit, offset) = (count(args, "limit", 200, 2_000)?, count(args, "offset", 0, usize::MAX)?);
    let part = maybe_text(args, "nameContains")?.map(str::to_lowercase);
    let kind = text(args, "idType")?;
    let rows: Vec<Value> = match kind {
        "bodies" | "objects" => engine.session.world_state()?.bodies.iter().map(|b| json!({"name": b.name, "type": "Body"})).collect(),
        "features" => engine.session.doc.features.iter().map(|f| json!({"name": f.name, "type": f.kind.type_name(), "id": f.id})).collect(),
        "parameters" => parameters(engine)?.iter().map(|p| json!({"name": p["name"], "type": p["source"], "expression": p["expression"]})).collect(),
        "components" => engine.session.doc.components.iter().map(|c| json!({"name": c.name, "type": "Component", "id": c.id})).collect(),
        other => {
            return Err(missing(format!("FORMA has no list of `{other}`")).with(json!({"lists": ["bodies", "features", "parameters", "components"]})));
        }
    };
    let rows: Vec<Value> =
        rows.into_iter().filter(|r| part.as_ref().is_none_or(|part| r["name"].as_str().is_some_and(|n| n.to_lowercase().contains(part)))).collect();
    Ok(json!({"total": rows.len(), "items": rows.into_iter().skip(offset).take(limit).collect::<Vec<_>>()}))
}
