//! What can be measured, the measurements, and whether the design keeps within limits.
//!
//! The figures are the exact geometry's (`inspect.measure`) and the verdict is FORMA's own
//! acceptance check (`forma.requirements/1`): a limit is met only when its quantity was measured
//! on a design without errors, and a quantity that could not be measured is said so.
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::args::{list, maybe_text, text, texts};
use crate::engine::{Engine, Failure, bad};

/// The most limits one check takes.
const MAX_LIMITS: usize = 200;
/// The most bodies one request measures by name.
const MAX_BODIES: usize = 200;

struct Quantity {
    /// The contract's name for it, the same in every engine.
    id: &'static str,
    label: &'static str,
    unit: &'static str,
    /// FORMA's name for it, in measurements and acceptance checks.
    metric: &'static str,
    /// Of one body too, or only of the whole design.
    of_body: bool,
}

const fn quantity(id: &'static str, label: &'static str, unit: &'static str, metric: &'static str, of_body: bool) -> Quantity {
    Quantity { id, label, unit, metric, of_body }
}

const QUANTITIES: &[Quantity] = &[
    quantity("size.x", "Width (X)", "mm", "size_x_mm", true),
    quantity("size.y", "Depth (Y)", "mm", "size_y_mm", true),
    quantity("size.z", "Height (Z)", "mm", "size_z_mm", true),
    quantity("volume", "Volume", "mm³", "volume_mm3", true),
    quantity("area", "Surface area", "mm²", "area_mm2", true),
    quantity("mass", "Mass", "g", "mass_g", true),
    quantity("bodies", "Number of bodies", "", "body_count", false),
];

/// What this engine can measure.
pub(crate) fn describe() -> Value {
    json!({
        "quantities": QUANTITIES.iter().map(|q| json!({
            "id": q.id, "label": q.label, "unit": q.unit, "of": if q.of_body { vec!["design", "body"] } else { vec!["design"] },
        })).collect::<Vec<_>>(),
        "method": "exact geometry",
        "notMeasured": ["strength", "stiffness", "fatigue", "temperature", "whether it can be made"],
    })
}

/// A name for the design as it is: two designs with the same one are the same.
pub(crate) fn digest(engine: &Engine) -> Result<String, Failure> {
    let bytes = forma_engine::io::write_design(&engine.session.design()).map_err(|e| Failure::new("FORMA_REFUSED", e.to_string()))?;
    Ok(Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect())
}

fn known(id: &str) -> Result<&'static Quantity, Failure> {
    let ids: Vec<&str> = QUANTITIES.iter().map(|q| q.id).collect();
    QUANTITIES
        .iter()
        .find(|q| q.id == id)
        .ok_or_else(|| bad(format!("FORMA does not measure `{id}`. It measures {}", ids.join(", "))).with(json!({"quantities": ids})))
}

/// What the evidence of a request says about the design it was taken on.
fn about(engine: &Engine) -> Result<Value, Failure> {
    Ok(json!({
        "digest": digest(engine)?,
        "revision": engine.revision,
        "engine": {"id": "forma", "version": env!("CARGO_PKG_VERSION"), "commit": forma_engine::io::source_commit()},
        "method": "exact geometry",
    }))
}

/// The full figures of every body and the state of the timeline: what a check is made on.
fn figures(engine: &mut Engine) -> Result<(Value, Value), Failure> {
    Ok((engine.run("inspect.measure", &json!({}))?, engine.run("document.inspect", &json!({"timeline": "summary", "bodies": false}))?))
}

/// The reading of each (quantity, body), through the same evaluation a check uses: a limit no
/// design misses stands in for the question.
fn read(engine: &mut Engine, asked: &[(&'static Quantity, Option<String>)]) -> Result<(Vec<Value>, Value), Failure> {
    let wanted: Vec<Wanted> = asked.iter().map(|(quantity, of)| Wanted { quantity, of: of.clone(), min: Some(0.0), max: None }).collect();
    let (measured, state) = figures(engine)?;
    check_all(&wanted, &measured, &state)
}

struct Wanted {
    quantity: &'static Quantity,
    of: Option<String>,
    min: Option<f64>,
    max: Option<f64>,
}

/// FORMA's answer to each of `wanted`, in their order, and what stands in the way of trusting any.
fn check_all(wanted: &[Wanted], measured: &Value, state: &Value) -> Result<(Vec<Value>, Value), Failure> {
    let mut rows = Vec::with_capacity(wanted.len());
    let mut blockers = json!([]);
    // One limit at a time: the same quantity may be asked about twice, with other bounds.
    for one in wanted {
        let mut range = serde_json::Map::new();
        for (key, bound) in [("min", one.min), ("max", one.max)] {
            if let Some(bound) = bound {
                let whole = one.quantity.metric == "body_count" && bound.fract() == 0.0 && (0.0..=f64::from(u32::MAX)).contains(&bound);
                range.insert(key.into(), if whole { json!(bound as u32) } else { json!(bound) });
            }
        }
        let spec = match &one.of {
            None => json!({one.quantity.metric: range}),
            Some(body) => json!({"bodies": [{"name": body, one.quantity.metric: range}]}),
        };
        let report = forma_mcp::check_requirements(&spec, measured, state).map_err(bad)?;
        let row = if one.of.is_some() { &report["bodies"][0]["checks"][0] } else { &report["checks"][0] };
        rows.push(row.clone());
        blockers = report["blockers"].clone();
    }
    Ok((rows, blockers))
}

fn no_body(engine: &Engine, name: &str) -> Option<String> {
    let world = engine.session.world_state().ok()?;
    world.body(name).is_none().then(|| format!("there is no body `{name}`"))
}

pub(crate) fn measure(engine: &mut Engine, args: &Value) -> Result<Value, Failure> {
    let ids = texts(args, "quantities", QUANTITIES.len())?;
    let quantities: Vec<&'static Quantity> =
        if ids.is_empty() { QUANTITIES.iter().collect() } else { ids.iter().map(|id| known(id)).collect::<Result<_, _>>()? };
    let of = texts(args, "of", MAX_BODIES)?;
    let asked: Vec<(&'static Quantity, Option<String>)> = if of.is_empty() {
        quantities.iter().map(|q| (*q, None)).collect()
    } else {
        of.iter().flat_map(|body| quantities.iter().filter(|q| q.of_body).map(|q| (*q, Some(body.clone())))).collect()
    };
    let (rows, blockers) = read(engine, &asked)?;
    let (mut measurements, mut unmeasured) = (Vec::new(), Vec::new());
    for ((quantity, of), row) in asked.iter().zip(&rows) {
        if row["observed"].is_number() {
            measurements.push(json!({"quantity": quantity.id, "label": quantity.label, "of": of, "value": row["observed"], "unit": quantity.unit}));
        } else {
            let gone = of.as_deref().and_then(|name| no_body(engine, name));
            unmeasured.push(json!({"quantity": quantity.id, "of": of, "reason": gone.unwrap_or_else(|| why_not(&blockers))}));
        }
    }
    let mut out = about(engine)?;
    out["measurements"] = json!(measurements);
    out["notMeasured"] = json!(unmeasured);
    Ok(out)
}

fn why_not(blockers: &Value) -> String {
    match blockers.as_array().map(|b| b.iter().filter_map(Value::as_str).collect::<Vec<_>>()).filter(|b| !b.is_empty()) {
        Some(blockers) => format!("the design has to be put right first: {}", blockers.join(", ")),
        None => "FORMA could not measure it: it needs closed bodies, each with a material".into(),
    }
}

/// `value` in `unit`, in the unit FORMA measures `quantity` in. Another unit is never guessed at.
fn in_own_unit(quantity: &Quantity, unit: Option<&str>, value: f64) -> Result<f64, Failure> {
    let factor = match (quantity.unit, unit.unwrap_or(quantity.unit)) {
        (own, given) if own == given => 1.0,
        ("mm", "cm") => 10.0,
        ("mm", "m") => 1_000.0,
        ("mm", "in") => 25.4,
        ("mm²", "mm2" | "mm^2") | ("mm³", "mm3" | "mm^3") => 1.0,
        ("mm²", "cm²" | "cm2" | "cm^2") => 100.0,
        ("mm³", "cm³" | "cm3" | "cm^3") => 1_000.0,
        ("g", "kg") => 1_000.0,
        (own, given) => {
            return Err(bad(format!("{} is measured in {}, not in `{given}`", quantity.label, if own.is_empty() { "whole numbers" } else { own })));
        }
    };
    Ok(value * factor)
}

pub(crate) fn check(engine: &mut Engine, args: &Value) -> Result<Value, Failure> {
    let limits = list(args, "limits", MAX_LIMITS)?;
    if limits.is_empty() {
        return Err(bad("`limits` is empty: there is nothing to check"));
    }
    let wanted = limits
        .iter()
        .map(|limit| {
            let quantity = known(text(limit, "quantity")?)?;
            let of = maybe_text(limit, "of")?.map(str::to_owned);
            if of.is_some() && !quantity.of_body {
                return Err(bad(format!("{} is of the whole design, not of one body", quantity.label)));
            }
            let unit = maybe_text(limit, "unit")?;
            let bound = |key: &str| match limit.get(key) {
                None | Some(Value::Null) => Ok(None),
                Some(v) => v
                    .as_f64()
                    .filter(|x| x.is_finite())
                    .ok_or_else(|| bad(format!("`{key}` of {} must be a number", quantity.label)))
                    .and_then(|x| in_own_unit(quantity, unit, x))
                    .map(Some),
            };
            let (min, max) = (bound("min")?, bound("max")?);
            if min.is_none() && max.is_none() {
                return Err(bad(format!("the limit on {} needs `min` or `max`", quantity.label)));
            }
            Ok(Wanted { quantity, of, min, max })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let (measured, state) = figures(engine)?;
    let (rows, blockers) = check_all(&wanted, &measured, &state)?;
    let blocked = blockers.as_array().is_some_and(|b| !b.is_empty());
    let mut worst = "met";
    let results: Vec<Value> = limits
        .iter()
        .zip(&wanted)
        .zip(&rows)
        .map(|((limit, one), row)| {
            let status = match row["status"].as_str() {
                Some("pass") if !blocked => "met",
                Some("fail") => "missed",
                _ => "unknown",
            };
            worst = match (worst, status) {
                ("missed", _) | (_, "missed") => "missed",
                ("unknown", _) | (_, "unknown") => "unknown",
                _ => "met",
            };
            let gone = one.of.as_deref().and_then(|name| no_body(engine, name));
            json!({
                "id": limit["id"], "name": limit["name"], "quantity": one.quantity.id, "label": one.quantity.label, "of": one.of,
                "unit": one.quantity.unit, "min": one.min, "max": one.max, "value": row["observed"], "margin": row["margin"], "status": status,
                "reason": (status == "unknown").then(|| gone.unwrap_or_else(|| why_not(&blockers))),
            })
        })
        .collect();
    let mut out = about(engine)?;
    out["status"] = json!(worst);
    out["results"] = json!(results);
    out["blockers"] = blockers;
    Ok(out)
}
