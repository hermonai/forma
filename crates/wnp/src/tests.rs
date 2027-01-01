//! The engine as Wish Pro meets it: a bracket made in one request, looked at, changed, measured,
//! checked and taken back.
use forma_engine::Session;
use forma_engine_app as _;
use serde_json::{Value, json};

use crate::engine::{Engine, Failure, Reply};
use crate::paths::{Step, parse};

fn engine() -> Engine {
    Engine::new(Session::new_design("Bracket"), None)
}

fn ask(engine: &mut Engine, op: &str, args: Value) -> Reply {
    engine.call(op, &args).unwrap_or_else(|e| panic!("{op} {args}: {} {}", e.code, e.message))
}

fn refused(engine: &mut Engine, op: &str, args: Value) -> Failure {
    engine.call(op, &args).expect_err(op)
}

/// 60 × 40 × 5 with two 8 mm holes, by a parameter for its width.
fn bracket(engine: &mut Engine) -> Reply {
    let source = json!([
        {"command": "parameters.add", "params": {"name": "Width", "expression": "60 mm"}},
        {"command": "solid.box", "params": {"length": "Width", "width": 40, "height": 5, "corner": [0, 0, 0], "operation": "new", "body_name": "Bracket"}},
        {"command": "solid.hole", "params": {"position": [12, 20, 5], "direction": [0, 0, -1], "diameter": 8}},
        {"command": "solid.hole", "params": {"position": [46, 20, 5], "direction": [0, 0, -1], "diameter": 8}},
    ]);
    ask(engine, "exec.run", json!({"source": source.to_string(), "undo": "Bracket"}))
}

fn the_body(engine: &mut Engine) -> String {
    let listed = ask(engine, "data.list", json!({"idType": "bodies"})).value;
    listed["items"][0]["name"].as_str().unwrap().to_owned()
}

fn reading(measured: &Value, quantity: &str) -> f64 {
    let rows = measured["measurements"].as_array().unwrap();
    rows.iter().find(|m| m["quantity"] == quantity).unwrap()["value"].as_f64().unwrap()
}

#[test]
fn a_bracket_is_one_step_and_its_figures_are_exact() {
    let mut engine = engine();
    let made = bracket(&mut engine);
    assert_eq!(made.undo.as_deref(), Some("Bracket"));
    assert_eq!(engine.session.undo.len(), 1);
    let events = engine.take_events();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0]["data"]["revision"], made.revision);
    let kinds: Vec<&str> = events[0]["data"]["changes"].as_array().unwrap().iter().filter_map(|c| c["idType"].as_str()).collect();
    assert!(kinds.contains(&"bodies") && kinds.contains(&"features") && kinds.contains(&"parameters"), "{kinds:?}");

    let measured = ask(&mut engine, "measure.run", json!({})).value;
    let volume = 60.0 * 40.0 * 5.0 - 2.0 * std::f64::consts::PI * 16.0 * 5.0;
    assert!((reading(&measured, "volume") - volume).abs() < 1e-6, "{measured}");
    assert!((reading(&measured, "size.x") - 60.0).abs() < 1e-9);
    assert!((reading(&measured, "size.z") - 5.0).abs() < 1e-9);
    assert_eq!(reading(&measured, "bodies"), 1.0);
    assert_eq!(measured["digest"].as_str().unwrap().len(), 64);

    ask(&mut engine, "controls.run", json!({"id": "history.undo"}));
    assert_eq!(ask(&mut engine, "data.list", json!({"idType": "bodies"})).value["total"], 0);
}

#[test]
fn a_script_that_fails_changes_nothing_and_says_where() {
    let mut engine = engine();
    bracket(&mut engine);
    let (before, revision, steps) = (engine.session.doc.clone(), engine.revision, engine.session.undo.len());
    let source = json!([
        {"command": "parameters.change", "params": {"name": "Width", "expression": "80 mm"}},
        {"command": "solid.no_such_thing", "params": {}},
    ]);
    let failure = refused(&mut engine, "exec.run", json!({"source": source.to_string()}));
    assert_eq!(failure.code, "FORMA_NOT_FOUND");
    assert_eq!(failure.details.unwrap()["step"], 1);
    assert_eq!(*engine.session.doc, *before);
    assert_eq!(engine.session.undo.len(), steps);
    // Nothing is different, so there is nothing to tell either.
    let told: Vec<Value> = engine.take_events().into_iter().filter(|e| e["data"]["revision"].as_u64() > Some(revision)).collect();
    assert!(told.iter().all(|e| e["data"]["changes"].as_array().unwrap().is_empty()), "{told:?}");
}

#[test]
fn a_path_reads_and_writes_what_it_names() {
    let mut engine = engine();
    bracket(&mut engine);
    assert_eq!(ask(&mut engine, "state.get", json!({"path": "parameters[\"Width\"].expression"})).value, "60 mm");
    let set = ask(&mut engine, "state.set", json!({"assignments": [{"path": "parameters[\"Width\"].expression", "value": "70 mm"}]}));
    assert_eq!(set.value["applied"][0]["value"], "70 mm");
    assert!(set.undo.is_some());
    let name = the_body(&mut engine);
    let size = ask(&mut engine, "state.get", json!({"path": format!("bodies[{}].size", json!(name))})).value;
    assert!((size[0].as_f64().unwrap() - 70.0).abs() < 1e-9, "{size}");
    let both = ask(&mut engine, "state.get", json!({"paths": ["design.units", "bodies[\"Nobody\"].size"]})).value;
    assert!(both["values"]["design.units"].is_string());
    assert_eq!(both["errors"]["bodies[\"Nobody\"].size"]["code"], "FORMA_NOT_FOUND");
    assert_eq!(refused(&mut engine, "state.set", json!({"assignments": [{"path": "bodies[\"X\"].volume", "value": 1}]})).code, "WNP_BAD_ARGS");
}

#[test]
fn paths_are_parsed_or_refused() {
    let named = |s: &str| Step::Name(s.to_owned());
    assert_eq!(parse("bodies[\"A \\\"b\\\" c\"].size[0]").unwrap(), vec![named("bodies"), named("A \"b\" c"), named("size"), Step::Index(0)]);
    assert_eq!(parse("features[3].diameter").unwrap(), vec![named("features"), Step::Index(3), named("diameter")]);
    for wrong in ["", ".", "a..b", "a[", "a[\"b]", "a[b]", "a[\"b\"", "a[-1]", "[\"a\"]b"] {
        assert!(parse(wrong).is_err(), "{wrong}");
    }
    assert!(parse(&"a.".repeat(100)).is_err());
}

#[test]
fn a_limit_is_met_missed_or_not_known() {
    let mut engine = engine();
    bracket(&mut engine);
    let mut check = |limits: Value| ask(&mut engine, "limits.check", json!({"limits": limits})).value;
    let met = check(json!([{"id": "w", "quantity": "size.x", "max": 60}, {"quantity": "volume", "max": 12, "unit": "cm³"}]));
    assert_eq!(met["status"], "met", "{met}");
    assert_eq!(met["results"][0]["id"], "w");
    let missed = check(json!([{"quantity": "size.x", "max": 5.8, "unit": "cm"}]));
    assert_eq!(missed["status"], "missed");
    assert!((missed["results"][0]["value"].as_f64().unwrap() - 60.0).abs() < 1e-9);
    assert!((missed["results"][0]["max"].as_f64().unwrap() - 58.0).abs() < 1e-9);
    let gone = check(json!([{"quantity": "volume", "of": "Nobody", "min": 1}]));
    assert_eq!(gone["status"], "unknown");
    assert!(gone["results"][0]["reason"].as_str().unwrap().contains("Nobody"));
    for wrong in [
        json!([]),
        json!([{"quantity": "strength", "min": 1}]),
        json!([{"quantity": "size.x"}]),
        json!([{"quantity": "size.x", "max": 1, "unit": "kg"}]),
        json!([{"quantity": "bodies", "of": "Bracket", "max": 1}]),
    ] {
        assert_eq!(refused(&mut engine, "limits.check", json!({"limits": wrong})).code, "WNP_BAD_ARGS");
    }
}

#[test]
fn a_design_without_bodies_has_nothing_measured() {
    let mut engine = engine();
    let measured = ask(&mut engine, "measure.run", json!({"quantities": ["mass", "size.x"]})).value;
    assert!(measured["measurements"].as_array().unwrap().iter().all(|m| m["quantity"] != "size.x"), "{measured}");
    let checked = ask(&mut engine, "limits.check", json!({"limits": [{"quantity": "size.x", "min": 0}]})).value;
    assert_ne!(checked["status"], "met", "{checked}");
}

#[test]
fn the_controls_make_and_change_a_part() {
    let mut engine = engine();
    ask(&mut engine, "controls.run", json!({"id": "add.box"}));
    let shown = ask(&mut engine, "controls.describe", json!({})).value;
    // The file commands follow from `file`; Wish Pro shows them in a menu of its own.
    assert!(shown["groups"].as_array().unwrap().iter().all(|group| group["id"] != "file"), "{shown}");
    let fields = shown["selection"]["fields"].as_array().unwrap();
    assert!(fields.iter().any(|f| f["id"].as_str().unwrap().starts_with("own.parameter.") && f["value"] == 20.0), "{fields:?}");
    let length = fields
        .iter()
        .find(|f| f["id"].as_str().unwrap().starts_with("own.parameter.") && f["label"].as_str().unwrap().to_lowercase().contains("length"));
    let field = length.unwrap()["id"].as_str().unwrap().to_owned();
    ask(&mut engine, "controls.set", json!({"field": field, "value": 60}));
    let measured = ask(&mut engine, "measure.run", json!({"quantities": ["size.x"]})).value;
    assert!((reading(&measured, "size.x") - 60.0).abs() < 1e-9, "{measured}");

    for id in ["add.cylinder", "add.sphere", "add.cone", "add.torus", "add.wedge"] {
        let was = engine.session.undo.len();
        ask(&mut engine, "controls.run", json!({"id": id}));
        assert_eq!(engine.session.undo.len(), was + 1, "{id}");
    }
    assert_eq!(ask(&mut engine, "data.list", json!({"idType": "bodies"})).value["total"], 6);
    ask(&mut engine, "controls.run", json!({"id": "edit.duplicate"}));
    assert_eq!(ask(&mut engine, "data.list", json!({"idType": "bodies"})).value["total"], 7);
    ask(&mut engine, "controls.run", json!({"id": "edit.delete"}));
    assert_eq!(ask(&mut engine, "data.list", json!({"idType": "bodies"})).value["total"], 6);
    assert_eq!(refused(&mut engine, "controls.run", json!({"id": "modify.union"})).code, "WNP_BAD_ARGS");
    assert_eq!(refused(&mut engine, "controls.run", json!({"id": "nothing"})).code, "WNP_BAD_ARGS");
}

#[test]
fn bodies_are_rounded_joined_cut_and_mirrored() {
    for (id, smaller) in [("modify.fillet", true), ("modify.chamfer", true)] {
        let mut engine = engine();
        ask(&mut engine, "controls.run", json!({"id": "add.box"}));
        ask(&mut engine, "controls.run", json!({"id": id}));
        let volume = reading(&ask(&mut engine, "measure.run", json!({"quantities": ["volume"]})).value, "volume");
        assert_eq!(volume < 8000.0, smaller, "{id}: {volume}");
    }
    for (id, volume) in [("modify.union", 12_000.0), ("modify.cut", 4_000.0), ("modify.intersect", 4_000.0)] {
        let mut engine = engine();
        for x in [0, 10] {
            ask(
                &mut engine,
                "ops.call",
                json!({"idname": "solid.box", "props": {"length": 20, "width": 20, "height": 20, "corner": [x, 0, 0], "operation": "new"}}),
            );
        }
        let names: Vec<Value> =
            ask(&mut engine, "data.list", json!({"idType": "bodies"})).value["items"].as_array().unwrap().iter().map(|b| b["name"].clone()).collect();
        let view = ask(&mut engine, "view.open", json!({"width": 64, "height": 64})).value["id"].clone();
        ask(&mut engine, "view.input", json!({"view": view, "events": [{"type": "select", "objects": names}]}));
        ask(&mut engine, "controls.run", json!({"id": id}));
        let got = reading(&ask(&mut engine, "measure.run", json!({"quantities": ["volume"]})).value, "volume");
        assert!((got - volume).abs() < 1e-6, "{id}: {got}");
    }
    let mut engine = engine();
    ask(&mut engine, "controls.run", json!({"id": "add.cylinder"}));
    ask(&mut engine, "controls.run", json!({"id": "modify.mirror"}));
    assert_eq!(ask(&mut engine, "data.list", json!({"idType": "bodies"})).value["total"], 2);
}

#[test]
fn a_view_shows_picks_and_moves() {
    // What a picture shows is the renderer's business, and tested with it: a grey one will do.
    forma_engine::capture::install(std::sync::Arc::new(|_, _, w, h| {
        Ok(forma_engine::capture::Picture { rgba: vec![128; w as usize * h as usize * 4], renderer: "cpu" })
    }));
    let mut engine = engine();
    bracket(&mut engine);
    let name = the_body(&mut engine);
    let opened = ask(&mut engine, "view.open", json!({"width": 240, "height": 160})).value;
    let view = opened["id"].clone();
    let look = json!([{"type": "named", "name": "top"}, {"type": "frame"}]);
    let seen = ask(&mut engine, "view.input", json!({"view": view, "events": look}));
    assert!(seen.value["camera"]["theta"].as_f64().unwrap().abs() < 1e-6, "{:?}", seen.value);
    let revision = engine.revision;
    let first = ask(&mut engine, "view.frame", json!({"view": view})).value;
    assert!(first["png"].as_str().unwrap().starts_with("iVBOR"));
    assert_eq!(first["rendered"], true);
    assert_eq!(ask(&mut engine, "view.frame", json!({"view": view})).value["rendered"], false);
    assert_eq!(engine.revision, revision, "looking is not a change");

    let hit = ask(&mut engine, "view.input", json!({"view": view, "events": [{"type": "click", "x": 120, "y": 80}]})).value;
    assert_eq!(hit["hit"]["object"], json!(name));
    assert_eq!(hit["selected"], json!([name]));
    let steps = engine.session.undo.len();
    let drag = |dx: i32, done: bool| json!({"type": "transform", "mode": "move", "dx": dx, "dy": 0, "done": done});
    ask(&mut engine, "view.input", json!({"view": view, "events": [drag(10, false)]}));
    ask(&mut engine, "view.input", json!({"view": view, "events": [drag(10, false)]}));
    ask(&mut engine, "view.input", json!({"view": view, "events": [drag(0, true)]}));
    assert_eq!(engine.session.undo.len(), steps + 1, "a drag is one step");
    let center = ask(&mut engine, "state.get", json!({"path": format!("bodies[{}].center", json!(name))})).value;
    assert!(center[0].as_f64().unwrap() > 30.5, "{center}");
    let missed = ask(&mut engine, "view.input", json!({"view": view, "events": [{"type": "click", "x": 1, "y": 1}]})).value;
    assert_eq!((&missed["hit"], &missed["selected"]), (&Value::Null, &json!([])));
    ask(&mut engine, "view.close", json!({"view": view}));
    assert_eq!(refused(&mut engine, "view.frame", json!({"view": view})).code, "FORMA_NOT_FOUND");
}

#[test]
fn a_checkpoint_goes_back_and_an_unsaved_design_is_kept() {
    let folder = tempfile::tempdir().unwrap();
    let mut engine = Engine::new(Session::new_design("Bracket"), Some(folder.path().to_owned()));
    bracket(&mut engine);
    let kept = ask(&mut engine, "lifecycle.checkpoint", json!({"note": "good"})).value;
    assert!(folder.path().join("checkpoints").join(kept["file"].as_str().unwrap()).is_file());
    ask(&mut engine, "state.set", json!({"assignments": [{"path": "parameters[\"Width\"].expression", "value": "58 mm"}]}));
    ask(&mut engine, "lifecycle.restore", json!({"file": kept["file"]}));
    assert_eq!(ask(&mut engine, "state.get", json!({"path": "parameters[\"Width\"].expression"})).value, "60 mm");

    let file = folder.path().join("bracket.sc").to_string_lossy().into_owned();
    ask(&mut engine, "lifecycle.save_as", json!({"path": file}));
    assert_eq!(ask(&mut engine, "lifecycle.info", json!({})).value["dirty"], false);
    ask(&mut engine, "controls.run", json!({"id": "add.box"}));
    ask(&mut engine, "controls.run", json!({"id": "file.new"}));
    let left = ask(&mut engine, "lifecycle.info", json!({})).value;
    let note = left["checkpoints"].as_array().unwrap().last().unwrap()["note"].as_str().unwrap().to_owned();
    assert!(note.contains("before another design"), "{note}");
    ask(&mut engine, "lifecycle.open", json!({"path": file}));
    let measured = ask(&mut engine, "measure.run", json!({"quantities": ["size.x"]})).value;
    assert!((reading(&measured, "size.x") - 60.0).abs() < 1e-9);
    ask(&mut engine, "controls.run", json!({"id": "file.new"}));
    assert_eq!(refused(&mut engine, "lifecycle.save_as", json!({"path": file})).code, "FORMA_FILE_EXISTS");
}

#[test]
fn the_catalog_says_what_a_command_takes_and_does() {
    let mut engine = engine();
    let hello = ask(&mut engine, "hello", json!({})).value;
    assert_eq!((&hello["wnp"], &hello["engine"]["id"]), (&json!(1), &json!("forma")));
    let found = ask(&mut engine, "catalog.search", json!({"query": "hole", "limit": 5})).value;
    assert!(found["results"].as_array().unwrap().iter().any(|r| r["id"] == "solid.hole" && r["class"] == "mutate"), "{found}");
    let told = ask(&mut engine, "catalog.describe", json!({"id": "solid.box"})).value;
    assert_eq!(told["class"], "mutate");
    assert_eq!(refused(&mut engine, "catalog.describe", json!({"id": "no.such"})).code, "FORMA_NOT_FOUND");
    let unknown = refused(&mut engine, "sing", json!({}));
    assert_eq!(unknown.code, "WNP_UNKNOWN_OP");
    assert_eq!(refused(&mut engine, "hello", json!([1])).code, "WNP_BAD_ARGS");
    let seen = ask(&mut engine, "state.inspect", json!({})).value;
    assert_eq!(seen["objectCount"], 0);
}

/// How an alternative is made: another FORMA opens the checkpoint, builds and measures there, and
/// the open design does not change until one is chosen.
#[test]
fn an_alternative_is_made_in_another_engine_from_a_checkpoint() {
    let (here, there) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let mut open = Engine::new(Session::new_design("Bracket"), Some(here.path().to_owned()));
    bracket(&mut open);
    let digest = |engine: &mut Engine| ask(engine, "measure.run", json!({"quantities": ["size.x"]})).value["digest"].clone();
    let before = digest(&mut open);
    let kept = ask(&mut open, "lifecycle.checkpoint", json!({})).value;

    let mut copy = Engine::new(Session::new_design("Untitled"), Some(there.path().to_owned()));
    let narrower = json!([{"command": "parameters.change", "params": {"name": "Width", "expression": "58 mm"}}]).to_string();
    let limits = json!({"limits": [{"id": "w", "quantity": "size.x", "min": 60, "max": 60}]});
    for (source, status, margin) in [(None, "met", 0.0), (Some(&narrower), "missed", -2.0)] {
        ask(&mut copy, "lifecycle.open", json!({"path": kept["path"]}));
        assert_eq!(digest(&mut copy), before, "the copy is the same design");
        if let Some(source) = source {
            ask(&mut copy, "exec.run", json!({"source": source}));
        }
        let checked = ask(&mut copy, "limits.check", limits.clone()).value;
        assert_eq!(checked["status"], status, "{checked}");
        assert!((checked["results"][0]["margin"].as_f64().unwrap() - margin).abs() < 1e-9, "{checked}");
    }
    assert_eq!(digest(&mut open), before);
    ask(&mut open, "exec.run", json!({"source": narrower, "undo": "Narrower"}));
    assert_eq!(digest(&mut open), digest(&mut copy), "what is chosen is what was measured");
}

#[cfg(unix)]
#[test]
fn a_host_talks_to_it_over_a_socket() {
    use std::os::unix::net::UnixStream;

    use crate::frame;

    let folder = tempfile::tempdir().unwrap();
    let socket = folder.path().join("forma.sock");
    let at = socket.clone();
    let server = std::thread::spawn(move || crate::serve(&mut engine(), &at, "secret"));
    let join = || {
        for _ in 0..500 {
            if let Ok(stream) = UnixStream::connect(&socket) {
                return stream;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("no socket");
    };
    let tell = |stream: &mut UnixStream, id: u64, op: &str, args: Value| {
        frame::write(stream, &json!({"id": id, "op": op, "args": args})).unwrap();
        frame::read(stream, crate::MAX_FRAME).unwrap()
    };

    for (op, args) in [("hello", json!({"token": "guess"})), ("lifecycle.info", json!({}))] {
        let mut stranger = join();
        let answer = tell(&mut stranger, 1, op, args).unwrap();
        assert_eq!(answer["error"]["code"], "WNP_UNAUTHORIZED");
        assert!(!matches!(frame::read(&mut stranger, crate::MAX_FRAME), Ok(Some(_))), "the connection is closed");
    }

    let (mut host, mut watcher) = (join(), join());
    assert_eq!(tell(&mut host, 1, "hello", json!({"token": "secret"})).unwrap()["result"]["value"]["engine"]["id"], "forma");
    tell(&mut watcher, 1, "hello", json!({"token": "secret"}));
    assert_eq!(tell(&mut watcher, 2, "events.subscribe", json!({"kinds": ["state"]})).unwrap()["ok"], true);
    let made = tell(&mut host, 2, "ops.call", json!({"idname": "solid.box", "props": {"length": 10, "width": 10, "height": 10}})).unwrap();
    assert_eq!((&made["id"], &made["result"]["class"]), (&json!(2), &json!("mutate")), "{made}");
    let event = frame::read(&mut watcher, crate::MAX_FRAME).unwrap().unwrap();
    assert_eq!((&event["event"], &event["data"]["revision"]), (&json!("state/delta"), &made["result"]["revision"]));
    assert_eq!(tell(&mut host, 3, "sing", json!({})).unwrap()["error"]["code"], "WNP_UNKNOWN_OP");
    tell(&mut host, 4, "lifecycle.quit", json!({}));
    server.join().unwrap().unwrap();
    assert!(!socket.exists());
}
