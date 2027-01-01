//! The worker's side of the messages.
use std::path::PathBuf;
use std::sync::Arc;

use forma_engine::Session;
use forma_engine::io::vfs;
use forma_wnp::{Engine, MAX_FRAME};
use js_sys::{Array, JsString, Object, Reflect, Uint8Array};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{DedicatedWorkerGlobalScope, MessageEvent};

/// The most files one request brings.
const MAX_FILES: u32 = 64;
/// The longest side of a picture, as for the other renderers.
const MAX_SIDE: u32 = 8192;

pub(crate) fn start() {
    let Ok(scope) = js_sys::global().dyn_into::<DedicatedWorkerGlobalScope>() else { return };
    forma_engine_app::install();
    forma_engine::capture::install(Arc::new(|scene, camera, width, height| {
        if !(1..=MAX_SIDE).contains(&width) || !(1..=MAX_SIDE).contains(&height) {
            return Err(format!("a picture is 1 to {MAX_SIDE} pixels a side, not {width} × {height}"));
        }
        let canvas = forma_viewport::render(scene, camera, width as usize, height as usize);
        Ok(forma_engine::capture::Picture { rgba: canvas.rgba, renderer: "cpu" })
    }));
    let mut engine: Option<Engine> = None;
    let mut last: Option<String> = None;
    let page = scope.clone();
    let receive = Closure::<dyn FnMut(MessageEvent)>::new(move |event: MessageEvent| {
        let sent = match &mut engine {
            Some(engine) => {
                request(engine, last.as_deref(), &event.data()).and_then(|(answer, files)| page.post_message_with_transfer(&answer, &files))
            }
            None => field(&event.data(), "run").map(|run| {
                last = field(&event.data(), "last").ok().and_then(|path| path.as_string());
                engine = Some(Engine::new(Session::new_design("Untitled"), run.as_string().map(PathBuf::from)));
            }),
        };
        // A message that is not the page's own kind has no one to answer: the worker says so and ends.
        if sent.is_err() {
            let _ = page.post_message(&JsValue::from_str("ended"));
            page.close();
        }
    });
    scope.set_onmessage(Some(receive.into_js_value().unchecked_ref()));
    if scope.post_message(&JsValue::from_str("ready")).is_err() {
        scope.close();
    }
}

fn field(of: &JsValue, name: &str) -> Result<JsValue, JsValue> {
    Reflect::get(of, &JsValue::from_str(name))
}

fn request(engine: &mut Engine, last: Option<&str>, data: &JsValue) -> Result<(JsValue, JsValue), JsValue> {
    let text: JsString = field(data, "request")?.dyn_into()?;
    if text.length() as usize > MAX_FRAME {
        return Err(JsValue::NULL);
    }
    let brought: Array = field(data, "files")?.dyn_into()?;
    for file in brought.iter().take(MAX_FILES as usize) {
        let file: Array = file.dyn_into()?;
        let path = file.get(0).as_string().ok_or(JsValue::NULL)?;
        vfs::insert(&path, file.get(1).dyn_into::<Uint8Array>()?.to_vec());
    }
    let message = serde_json::from_str(&String::from(text)).unwrap_or_default();
    let before = engine.revision();
    let answer = forma_wnp::answer(engine, &message);
    let events: Array = engine.take_events().iter().map(|event| JsValue::from_str(&event.to_string())).collect();
    let (files, moved) = (Array::new(), Array::new());
    // A tab can be closed at any moment; the page goes on with this design.
    let now = last.filter(|_| engine.revision() != before).and_then(|path| Some((path.to_owned(), engine.design_file().ok()?)));
    for (path, bytes) in vfs::take_writes().into_iter().chain(now) {
        let bytes = Uint8Array::from(bytes.as_slice());
        moved.push(&bytes.buffer());
        files.push(&Array::of2(&JsValue::from_str(&path), &bytes));
    }
    let out = Object::new();
    for (name, value) in [("answer", JsValue::from_str(&answer.to_string())), ("events", events.into()), ("files", files.into())] {
        Reflect::set(&out, &JsValue::from_str(name), &value)?;
    }
    Ok((out.into(), moved.into()))
}
