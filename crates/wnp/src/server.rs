//! The engine on a Unix socket: one thread reads each connection, and the thread that called
//! [`serve`] answers, one request after another, because there is one design.
use std::collections::BTreeMap;
use std::io::{BufReader, Error, ErrorKind, Result};
use std::os::unix::fs::{FileTypeExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::time::Duration;

use serde_json::{Value, json};

use crate::engine::{Engine, Failure, Reply};
use crate::frame::{self, MAX_FRAME};

/// The environment variable a host hands the token in.
pub const TOKEN_ENV: &str = "WISH_ENGINE_TOKEN";

/// The longest first message: a greeting has a token and little else.
const MAX_HELLO: usize = 64 * 1024;
/// How long a connection may take to greet, and an answer to be taken.
const PATIENCE: Duration = Duration::from_secs(10);
const MAX_CONNECTIONS: usize = 16;
/// Requests read ahead of the one being answered.
const QUEUE: usize = 64;

enum Event {
    Joined(u64, UnixStream),
    Asked(u64, Value),
    Left(u64),
}

struct Peer {
    stream: UnixStream,
    welcome: bool,
    follows: bool,
}

/// Answers on the socket `path` until the host ends it. Only a host that knows `token` gets an
/// answer; the socket is the user's own, and is removed at the end.
pub fn serve(engine: &mut Engine, path: &Path, token: &str) -> Result<()> {
    if token.is_empty() {
        return Err(Error::new(ErrorKind::InvalidInput, "the token is empty"));
    }
    // A socket a stopped engine left behind is in the way; anything else there is not ours.
    match std::fs::symlink_metadata(path) {
        Ok(there) if there.file_type().is_socket() && UnixStream::connect(path).is_err() => std::fs::remove_file(path)?,
        Ok(_) => return Err(Error::new(ErrorKind::AlreadyExists, format!("{} is in use", path.display()))),
        Err(_) => {}
    }
    let listener = UnixListener::bind(path)?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    let (send, asked) = sync_channel(QUEUE);
    std::thread::Builder::new().name("wnp-accept".into()).spawn(move || accept(&listener, &send))?;
    answer(engine, &asked, token);
    std::fs::remove_file(path)
}

fn accept(listener: &UnixListener, send: &SyncSender<Event>) {
    for (id, stream) in (0u64..).zip(listener.incoming()) {
        let Ok(stream) = stream else { continue };
        let send = send.clone();
        // A connection that can't be read, or has no thread to be read on, is closed by its drop.
        let _ = std::thread::Builder::new().name("wnp-read".into()).spawn(move || read(id, stream, &send));
    }
}

fn read(id: u64, stream: UnixStream, send: &SyncSender<Event>) {
    let Ok(answers) = stream.try_clone() else { return };
    if stream.set_read_timeout(Some(PATIENCE)).is_err() || answers.set_write_timeout(Some(PATIENCE)).is_err() {
        return;
    }
    if send.send(Event::Joined(id, answers)).is_err() {
        return;
    }
    let mut from = BufReader::new(&stream);
    let mut most = MAX_HELLO;
    while let Ok(Some(message)) = frame::read(&mut from, most) {
        if most == MAX_HELLO {
            most = MAX_FRAME;
            // Greeted: from here a host may be silent for as long as it likes.
            if stream.set_read_timeout(None).is_err() {
                break;
            }
        }
        if send.send(Event::Asked(id, message)).is_err() {
            return;
        }
    }
    let _ = send.send(Event::Left(id));
}

fn answer(engine: &mut Engine, events: &Receiver<Event>, token: &str) {
    let mut peers: BTreeMap<u64, Peer> = BTreeMap::new();
    while let Ok(event) = events.recv() {
        match event {
            Event::Joined(id, stream) if peers.len() < MAX_CONNECTIONS => {
                peers.insert(id, Peer { stream, welcome: false, follows: false });
            }
            Event::Joined(_, stream) => close(&stream),
            Event::Left(id) => {
                peers.remove(&id);
            }
            Event::Asked(id, message) => {
                let Some(peer) = peers.get_mut(&id) else { continue };
                let (answer, stays) = one(engine, peer, &message, token);
                if frame::write(&mut peer.stream, &answer).is_err() || !stays {
                    close(&peer.stream);
                    peers.remove(&id);
                }
                for event in engine.take_events() {
                    peers.retain(|_, peer| {
                        let there = !peer.follows || frame::write(&mut peer.stream, &event).is_ok();
                        if !there {
                            close(&peer.stream);
                        }
                        there
                    });
                }
                if engine.quitting() {
                    return;
                }
            }
        }
    }
}

fn close(stream: &UnixStream) {
    let _ = stream.shutdown(std::net::Shutdown::Both);
}

/// The answer to `message`, and whether the connection stays open.
fn one(engine: &mut Engine, peer: &mut Peer, message: &Value, token: &str) -> (Value, bool) {
    let none = json!({});
    let (id, args) = (&message["id"], message.get("args").unwrap_or(&none));
    let refused = |f: Failure| json!({"id": id, "ok": false, "error": {"code": f.code, "message": f.message, "details": f.details}});
    let Some(op) = message["op"].as_str().filter(|_| id.is_number()) else {
        return (refused(Failure::new("WNP_BAD_FRAME", "a request has a number `id` and an `op`")), peer.welcome);
    };
    if op == "hello" {
        peer.welcome = args["token"].as_str().is_some_and(|given| forma_control::auth::tokens_match(given, token));
    }
    if !peer.welcome {
        return (refused(Failure::new("WNP_UNAUTHORIZED", "say hello with the token first")), false);
    }
    let started = std::time::Instant::now();
    let reply = match op {
        "events.subscribe" | "events.unsubscribe" => follow(engine, peer, args, op == "events.subscribe"),
        _ => engine.call(op, args),
    };
    let answer = match reply {
        Ok(reply) => {
            let mut result =
                json!({"value": reply.value, "class": reply.class.word(), "revision": reply.revision, "elapsedMs": started.elapsed().as_millis()});
            if let Some(undo) = reply.undo {
                result["undo"] = json!(undo);
            }
            json!({"id": id, "ok": true, "result": result})
        }
        Err(failure) => refused(failure),
    };
    (answer, true)
}

fn follow(engine: &mut Engine, peer: &mut Peer, args: &Value, on: bool) -> std::result::Result<Reply, Failure> {
    let kinds = crate::args::texts(args, "kinds", 16)?;
    if let Some(unknown) = kinds.iter().find(|kind| *kind != "state") {
        return Err(crate::engine::bad(format!("FORMA has no events of the kind `{unknown}`")));
    }
    peer.follows = on;
    let mut reply = engine.call("lifecycle.info", &Value::Null)?;
    reply.value = json!({"subscriptions": if on { vec!["state"] } else { Vec::new() }, "revision": reply.revision});
    Ok(reply)
}
