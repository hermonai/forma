//! Pictures of the design, and a camera the host moves. A view belongs to whoever opened it: it
//! is no part of the design, and looking never changes the revision.
use std::f64::consts::{FRAC_PI_2, PI, TAU};

use forma_engine::view::{GridLadder, Guides, Palette};
use forma_engine::{Sel, render};
use forma_viewport::{Camera, StandardView};
use serde_json::{Value, json};

use crate::args::{count, flag, list, maybe_text, number, text, texts};
use crate::engine::{Engine, Failure, bad, missing};

const MAX_VIEWS: usize = 8;
const MIN_SIDE: usize = 16;
const MAX_SIDE: usize = 2048;
const MAX_EVENTS: usize = 1_000;
const INPUT: &[&str] = &["orbit", "pan", "zoom", "click", "select", "frame", "reveal", "named", "transform"];
const NAMED: &[&str] = &["front", "back", "left", "right", "top", "bottom", "corner"];

/// One open view.
pub(crate) struct View {
    width: u32,
    height: u32,
    camera: Camera,
    frames: u64,
    /// The last picture, with the revision and the camera it shows.
    last: Option<(u64, Camera, forma_engine::capture::Png)>,
    drag: Option<Drag>,
}

/// Bodies being dragged: how far the pointer has gone, and the undo step that shows it so far.
struct Drag {
    bodies: Vec<String>,
    dx: f64,
    dy: f64,
    shown: Option<forma_engine::StepId>,
}

pub(crate) fn capabilities(engine: &Engine) -> Value {
    json!({
        "transports": ["png"],
        "encodings": if engine.run_dir.is_some() { vec!["base64", "file"] } else { vec!["base64"] },
        "input": INPUT,
        "named": NAMED,
        "shadings": [],
        "transforms": ["move"],
        "gpu": null,
        "background": true,
        "maxViews": MAX_VIEWS,
        "maxSide": MAX_SIDE,
        "open": engine.views.len(),
    })
}

/// The camera in the contract's words: where it looks, how far off in mm, the angle from straight
/// above and the turn about the vertical, in radians.
fn told(cam: &Camera) -> Value {
    json!({"target": [cam.target.x, cam.target.y, cam.target.z], "distance": cam.distance, "theta": FRAC_PI_2 - cam.pitch, "phi": (-FRAC_PI_2 - cam.yaw).rem_euclid(TAU)})
}

/// A camera as [`told`] gives it, on top of `cam`.
fn asked(mut cam: Camera, wanted: &Value) -> Result<Camera, Failure> {
    if let Some(target) = wanted.get("target").filter(|v| !v.is_null()) {
        let at: Vec<f64> =
            target.as_array().map(Vec::as_slice).unwrap_or_default().iter().filter_map(Value::as_f64).filter(|x| x.is_finite()).collect();
        let [x, y, z] = at.as_slice() else { return Err(bad("the camera's `target` must be three numbers")) };
        cam.target.x = *x;
        cam.target.y = *y;
        cam.target.z = *z;
    }
    cam.distance = number(wanted, "distance", cam.distance)?;
    if cam.distance <= 0.0 {
        return Err(bad("the camera's `distance` must be more than 0"));
    }
    cam.pitch = (FRAC_PI_2 - number(wanted, "theta", FRAC_PI_2 - cam.pitch)?).clamp(-FRAC_PI_2, FRAC_PI_2);
    cam.yaw = (-FRAC_PI_2 - number(wanted, "phi", -FRAC_PI_2 - cam.yaw)?).rem_euclid(TAU);
    if cam.yaw > PI {
        cam.yaw -= TAU;
    }
    Ok(cam)
}

fn described(id: &str, view: &View) -> Value {
    json!({
        "id": id, "width": view.width, "height": view.height, "transport": "png", "frames": view.frames,
        "camera": told(&view.camera), "lastRevision": view.last.as_ref().map(|(revision, ..)| revision),
    })
}

fn no_view(engine: &Engine, id: &str) -> Failure {
    missing(format!("there is no view `{id}`")).with(json!({"views": engine.views.keys().collect::<Vec<_>>()}))
}

pub(crate) fn open(engine: &mut Engine, args: &Value) -> Result<Value, Failure> {
    if engine.views.len() >= MAX_VIEWS {
        return Err(Failure::new("FORMA_UNAVAILABLE", format!("{MAX_VIEWS} views are open already; close one first")));
    }
    if let Some(other) = maybe_text(args, "transport")?.filter(|t| *t != "png") {
        return Err(Failure::new("FORMA_UNAVAILABLE", format!("pictures come as png, not `{other}`")).with(json!({"transports": ["png"]})));
    }
    let side = |key, default| Ok::<u32, Failure>(u32::try_from(count(args, key, default, MAX_SIDE)?.max(MIN_SIDE)).unwrap_or(u32::MAX));
    let (width, height) = (side("width", 960)?, side("height", 600)?);
    let home = match engine.session.camera {
        Some(camera) => camera,
        None => forma_engine::view::home_camera(&engine.session)?,
    };
    let camera = match args.get("camera").filter(|c| !c.is_null()) {
        Some(wanted) => asked(home, wanted)?,
        None => home,
    };
    engine.views_opened += 1;
    let id = format!("v{}", engine.views_opened);
    let view = View { width, height, camera, frames: 0, last: None, drag: None };
    let mut out = described(&id, &view);
    engine.views.insert(id, view);
    out["revision"] = json!(engine.revision);
    out["capabilities"] = capabilities(engine);
    Ok(out)
}

pub(crate) fn close(engine: &mut Engine, args: &Value) -> Result<Value, Failure> {
    let id = text(args, "view")?;
    let view = engine.views.remove(id).ok_or_else(|| no_view(engine, id))?;
    Ok(json!({"view": id, "frames": view.frames, "open": engine.views.keys().collect::<Vec<_>>()}))
}

pub(crate) fn listed(engine: &Engine) -> Value {
    json!({"views": engine.views.iter().map(|(id, view)| described(id, view)).collect::<Vec<_>>(), "capabilities": capabilities(engine)})
}

fn drawn(engine: &Engine, view: &View) -> Result<forma_engine::capture::Png, Failure> {
    let guides = Guides { grid: true, axes: true, viewport_height_px: view.height, ladder: GridLadder::DEFAULT };
    let (session, camera) = (&engine.session, &view.camera);
    let curves = forma_engine::view::world_curve_parts;
    let scene = forma_engine::view::scene_with_thread_markings(session, camera, &session.section_cuts(), curves, &Palette::DEFAULT, guides, false)?;
    forma_engine::capture::png(&scene, camera, view.width, view.height).map_err(|e| Failure::new("FORMA_RENDER", e))
}

pub(crate) fn frame(engine: &mut Engine, args: &Value) -> Result<Value, Failure> {
    let id = text(args, "view")?;
    let to_file = match maybe_text(args, "encoding")?.unwrap_or("base64") {
        "base64" => false,
        "file" if engine.run_dir.is_some() => true,
        other => return Err(bad(format!("`encoding` can't be `{other}` here"))),
    };
    let revision = engine.revision;
    // Out of the map while it is drawn: drawing reads the whole engine.
    let mut view = engine.views.remove(id).ok_or_else(|| no_view(engine, id))?;
    let started = web_time::Instant::now();
    let fresh = view.last.as_ref().is_some_and(|(at, camera, _)| *at == revision && *camera == view.camera);
    let picture = if fresh { Ok(()) } else { drawn(engine, &view).map(|png| view.last = Some((revision, view.camera, png))) };
    let took = started.elapsed().as_millis();
    if picture.is_ok() {
        view.frames += 1;
    }
    let out = picture.and_then(|()| {
        let (_, _, png) = view.last.as_ref().ok_or_else(|| Failure::new("FORMA_RENDER", "there is no picture"))?;
        let mut out = json!({
            "view": id, "revision": revision, "width": view.width, "height": view.height, "transport": "png", "bytes": png.bytes.len(),
            "rendered": !fresh, "renderer": png.renderer, "renderMs": if fresh { 0 } else { took }, "ageMs": 0,
        });
        match engine.run_dir.as_ref().filter(|_| to_file) {
            Some(dir) => {
                let name = format!("{id}-{revision}-{}.png", view.frames);
                let path = dir.join(&name);
                forma_engine::io::vfs::write(&path.to_string_lossy(), &png.bytes).map_err(|e| Failure::new("FORMA_FILE", e.to_string()))?;
                out["file"] = json!(name);
            }
            None => out["png"] = json!(forma_mcp_server::base64(&png.bytes)),
        }
        Ok(out)
    });
    engine.views.insert(id.to_owned(), view);
    out
}

pub(crate) fn input(engine: &mut Engine, args: &Value) -> Result<Value, Failure> {
    let id = text(args, "view")?;
    let events = list(args, "events", MAX_EVENTS)?;
    // Everything is read before anything moves.
    if let Some(unknown) = events.iter().find(|e| !e["type"].as_str().is_some_and(|t| INPUT.contains(&t))) {
        return Err(bad(format!("a view does not know the event `{}`", unknown["type"].as_str().unwrap_or_default())).with(json!({"input": INPUT})));
    }
    let mut view = engine.views.remove(id).ok_or_else(|| no_view(engine, id))?;
    let mut hit = None;
    let mut revealed = Value::Null;
    let mut done = Ok(());
    for (at, event) in events.iter().enumerate() {
        // A drag is shown once for all of its steps that arrive together.
        let more = events.get(at + 1).is_some_and(|next| next["type"] == "transform");
        done = one(engine, &mut view, event, more, &mut hit, &mut revealed);
        if done.is_err() {
            break;
        }
    }
    let camera = told(&view.camera);
    engine.views.insert(id.to_owned(), view);
    done?;
    let selected = engine.selected_bodies();
    let mut out = json!({"view": id, "applied": events.len(), "camera": camera, "selected": selected, "active": selected.last()});
    if let Some(hit) = hit {
        out["hit"] = hit;
    }
    if !revealed.is_null() {
        out["revealed"] = revealed;
    }
    Ok(out)
}

fn one(engine: &mut Engine, view: &mut View, event: &Value, more: bool, hit: &mut Option<Value>, revealed: &mut Value) -> Result<(), Failure> {
    let (dx, dy) = (number(event, "dx", 0.0)?, number(event, "dy", 0.0)?);
    match event["type"].as_str().unwrap_or_default() {
        "orbit" => view.camera.orbit(dx, dy),
        "pan" => view.camera.pan(dx, dy, f64::from(view.height)),
        "zoom" => view.camera.zoom_at(cad_geom::det::powf(0.9, number(event, "delta", 0.0)?.clamp(-50.0, 50.0)), None),
        "named" => {
            let name = text(event, "name")?;
            let side = if name == "corner" { Some(StandardView::Iso) } else { StandardView::parse(name) };
            view.camera.set_view(side.ok_or_else(|| bad(format!("there is no view from `{name}`")).with(json!({"named": NAMED})))?);
        }
        "frame" => {
            let selected = engine.selected_bodies();
            look_at(engine, view, &selected)?;
        }
        "reveal" => {
            let names = texts(event, "objects", 2_000)?;
            look_at(engine, view, &names)?;
            *revealed = json!({"revealed": true});
        }
        "select" => {
            let items: Vec<Value> = texts(event, "objects", 2_000)?.iter().map(|name| json!({"type": "body", "name": name})).collect();
            engine.run("select.set", &json!({"items": items}))?;
        }
        "click" => *hit = Some(click(engine, view, event)?),
        "transform" => drag(engine, view, event, dx, dy, more)?,
        _ => {}
    }
    Ok(())
}

/// Frames the bodies `names`, or everything shown when there are none.
fn look_at(engine: &Engine, view: &mut View, names: &[String]) -> Result<(), Failure> {
    let world = engine.session.world_state()?;
    let mut all = None;
    for name in names {
        let body = world.body(name).ok_or_else(|| missing(format!("there is no body `{name}`")))?.mesh_bounds();
        all = Some(all.map_or(body, |sofar: forma_engine::geom::Aabb3| sofar.union(&body)));
    }
    let bounds = match all {
        Some(bounds) => bounds,
        None => forma_engine::view::bounds(&engine.session)?,
    };
    view.camera.fit_aspect(&render::view_bounds(&bounds), f64::from(view.width) / f64::from(view.height));
    Ok(())
}

/// A click selects the body under the pointer. A click on a body that is selected already goes
/// one deeper, to the edge or the face there. With `extend` it joins what is selected, or leaves.
fn click(engine: &mut Engine, view: &View, event: &Value) -> Result<Value, Failure> {
    let (x, y) = (number(event, "x", 0.0)?, number(event, "y", 0.0)?);
    let (from, along) = view.camera.ray(x, y, f64::from(view.width), f64::from(view.height));
    let ray = json!({"origin": [from.x, from.y, from.z], "dir": [along.x, along.y, along.z]});
    let picked = engine.run("view.pick", &json!({"rays": [ray]}))?;
    let met = &picked["hits"][0];
    let extend = flag(event, "extend")?;
    let mut items = engine.session.selected_items()?;
    let Some(body) = met["body"].as_str().map(str::to_owned) else {
        if !extend {
            engine.run("select.clear", &json!({}))?;
        }
        return Ok(Value::Null);
    };
    let whole = Sel::Body { name: body.clone() };
    let part = |kind: &str| json!({"type": kind, "body": body, "index": met[kind], "point": met["point"]});
    let mut set: Vec<Value> = Vec::new();
    if extend {
        let was = items.len();
        items.retain(|item| *item != whole);
        set.extend(items.iter().filter_map(|item| serde_json::to_value(item).ok()));
        if items.len() == was {
            set.push(json!({"type": "body", "name": body}));
        }
    } else if engine.selected_bodies().contains(&body) && met["face"].is_u64() {
        set.push(if met["edge"].is_u64() { part("edge") } else { part("face") });
    } else {
        set.push(json!({"type": "body", "name": body}));
    }
    engine.run("select.set", &json!({"items": set}))?;
    Ok(json!({"object": body, "location": met["point"], "pixel": [x, y], "face": met["face"], "edge": met["edge"]}))
}

/// Moves the selected bodies with the pointer, in the plane of the picture. The whole drag is one
/// Move in the timeline: each step takes back the one before.
fn drag(engine: &mut Engine, view: &mut View, event: &Value, dx: f64, dy: f64, more: bool) -> Result<(), Failure> {
    if let Some(mode) = maybe_text(event, "mode")?.filter(|mode| *mode != "move") {
        return Err(bad(format!("FORMA moves by a drag; to `{mode}`, set the size or the angle itself")).with(json!({"transforms": ["move"]})));
    }
    let mut going = match view.drag.take() {
        Some(going) => going,
        None => {
            let bodies = engine.selected_bodies();
            if bodies.is_empty() {
                return Err(bad("select a body first"));
            }
            Drag { bodies, dx: 0.0, dy: 0.0, shown: None }
        }
    };
    going.dx += dx;
    going.dy += dy;
    let done = flag(event, "done")?;
    if done || !more {
        // Where the camera would look after a pan the other way is how far the bodies go.
        let mut moved = view.camera;
        moved.pan(-going.dx, -going.dy, f64::from(view.height));
        let way = moved.target - view.camera.target;
        // To a hundredth of a millimetre: what the timeline keeps is a number a person can read.
        let by = [way.x, way.y, way.z].map(|mm| (mm * 100.0).round() / 100.0 + 0.0);
        let shown = going.shown.take();
        if shown.is_some() && shown == engine.session.undo.last().map(|step| step.id) {
            engine.run("edit.undo", &json!({}))?;
        }
        if by.iter().any(|mm| *mm != 0.0) {
            let bodies = going.bodies.clone();
            engine.one_step(None, |engine| engine.run("solid.move", &json!({"bodies": bodies, "translate": by})))?;
            going.shown = engine.session.undo.last().map(|step| step.id);
        }
    }
    if !done {
        view.drag = Some(going);
    }
    Ok(())
}
