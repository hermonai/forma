//! Bounded, data-only acceptance checks over existing inspection replies.
//! The same evaluator runs in the CLI and the connected and headless MCP hosts.
use cad_geom::Aabb3;
use serde_json::{Map, Value, json};
use std::collections::BTreeSet;

use crate::{Backend, DesignState};

const SHARED_METRICS: &[&str] = &["area_mm2", "mass_g", "size_x_mm", "size_y_mm", "size_z_mm", "volume_mm3"];
const MAX_BODIES: usize = 32;
const MAX_REGIONS: usize = 16;
const MAX_NAME: usize = 256;

fn metrics(body: bool) -> impl Iterator<Item = &'static str> {
    let extra = if body { "density_g_cm3" } else { "body_count" };
    SHARED_METRICS.iter().copied().chain(std::iter::once(extra))
}

fn metric_fields(body: bool) -> Map<String, Value> {
    let mut fields = Map::new();
    for key in metrics(body) {
        let limit = if key == "body_count" { json!({"type":"integer","minimum":0,"maximum":u32::MAX}) } else { json!({"type":"number","minimum":0}) };
        fields.insert(
            key.into(),
            json!({"type":"object","minProperties":1,"additionalProperties":false,
            "properties":{"min":limit,"max":limit}}),
        );
    }
    fields
}

pub(super) fn schema() -> Value {
    let mut fields = metric_fields(false);
    let mut body = metric_fields(true);
    let name = json!({"type":"string","minLength":1,"maxLength":MAX_NAME});
    body.insert("name".into(), name.clone());
    body.insert("material".into(), name.clone());
    fields.insert(
        "bodies".into(),
        json!({
            "type":"array","minItems":1,"maxItems":MAX_BODIES,
            "description":"Use exact, unique world body names from measure. Supply limits or an exact material name for each.",
            "items":{"type":"object","required":["name"],"minProperties":2,"additionalProperties":false,"properties":body}
        }),
    );
    let point = json!({"type":"array","minItems":3,"maxItems":3,"items":{"type":"number"}});
    fields.insert(
        "keep_out".into(),
        json!({
            "type":"array","minItems":1,"maxItems":MAX_REGIONS,
            "description":"Named world-axis boxes in mm. Touching or overlapping body bounds require review.",
            "items":{"type":"object","required":["name","min_mm","max_mm"],"additionalProperties":false,
            "properties":{"name":name,"min_mm":point,"max_mm":point}}
        }),
    );
    json!({"type":"object","description":"Inclusive min/max limits for the model or individual bodies. Sizes are world-axis spans.",
        "minProperties":1,"additionalProperties":false,"properties":fields})
}

struct Range<'a> {
    key: &'a str,
    min: Option<f64>,
    max: Option<f64>,
}

struct Body<'a> {
    name: &'a str,
    material: Option<&'a str>,
    limits: Vec<Range<'a>>,
}

struct Brief<'a> {
    limits: Vec<Range<'a>>,
    bodies: Vec<Body<'a>>,
    regions: Vec<(&'a str, Aabb3)>,
}

fn range<'a>(key: &'a str, bounds: &Value, body: bool) -> Result<Range<'a>, String> {
    if !metrics(body).any(|metric| metric == key) {
        return Err(format!("Unknown {}requirement {key}", if body { "body " } else { "" }));
    }
    let obj = bounds
        .as_object()
        .filter(|a| !a.is_empty() && a.keys().all(|k| matches!(k.as_str(), "min" | "max")))
        .ok_or_else(|| format!("{key} needs min or max, or both"))?;
    let limit = |name: &str| {
        obj.get(name)
            .map(|v| {
                v.as_f64()
                    .filter(|x| x.is_finite() && *x >= 0.0 && (key != "body_count" || (x.fract() == 0.0 && *x <= f64::from(u32::MAX))))
                    .ok_or_else(|| format!("Invalid {key}.{name}. Use a finite nonnegative number, a whole count for body_count"))
            })
            .transpose()
    };
    let (min, max) = (limit("min")?, limit("max")?);
    if min.zip(max).is_some_and(|(lo, hi)| lo > hi) {
        return Err(format!("{key}.min exceeds max"));
    }
    Ok(Range { key, min, max })
}

fn label(v: &Value) -> Option<&str> {
    v.as_str().filter(|s| !s.trim().is_empty() && s.chars().count() <= MAX_NAME)
}

fn named<'a>(v: &'a Value, key: &str, cap: usize) -> Result<Vec<(&'a str, &'a Value)>, String> {
    let rows = v.as_array().filter(|a| !a.is_empty() && a.len() <= cap).ok_or_else(|| format!("{key} needs 1 to {cap} entries"))?;
    let mut names = BTreeSet::new();
    rows.iter()
        .map(|row| {
            let name = label(&row["name"])
                .filter(|name| names.insert(*name))
                .ok_or_else(|| format!("{key} needs unique, nonblank names up to {MAX_NAME} characters"))?;
            Ok((name, row))
        })
        .collect()
}

fn bounds(lo: &Value, hi: &Value) -> Option<Aabb3> {
    let point = |v: &Value| {
        let [x, y, z] = v.as_array()?.as_slice() else { return None };
        Some([x.as_f64()?, y.as_f64()?, z.as_f64()?].into())
    };
    let region = Aabb3 { min: point(lo)?, max: point(hi)? };
    (!region.is_empty()).then_some(region)
}

fn parse(spec: &Value) -> Result<Brief<'_>, String> {
    let fields = spec.as_object().filter(|f| !f.is_empty()).ok_or("requirements must be a nonempty object")?;
    let mut brief = Brief { limits: Vec::new(), bodies: Vec::new(), regions: Vec::new() };
    for (key, value) in fields {
        match key.as_str() {
            "bodies" => {
                for (name, row) in named(value, key, MAX_BODIES)? {
                    let mut body = Body { name, material: None, limits: Vec::new() };
                    for (field, v) in row.as_object().ok_or("Invalid body")? {
                        match field.as_str() {
                            "name" => {}
                            "material" => {
                                body.material =
                                    Some(label(v).ok_or_else(|| format!("{name} needs a nonblank material name up to {MAX_NAME} characters"))?)
                            }
                            _ => body.limits.push(range(field, v, true)?),
                        }
                    }
                    if body.material.is_none() && body.limits.is_empty() {
                        return Err(format!("Supply a material or limits for {name}"));
                    }
                    brief.bodies.push(body);
                }
            }
            "keep_out" => {
                for (name, row) in named(value, key, MAX_REGIONS)? {
                    let region = bounds(&row["min_mm"], &row["max_mm"])
                        .filter(|b| row.as_object().is_some_and(|m| m.len() == 3) && b.min.x < b.max.x && b.min.y < b.max.y && b.min.z < b.max.z)
                        .ok_or_else(|| format!("Keep-out {name} needs only name, min_mm and max_mm, with three increasing coordinate pairs"))?;
                    brief.regions.push((name, region));
                }
            }
            _ => brief.limits.push(range(key, value, false)?),
        }
    }
    Ok(brief)
}

fn body_box(b: &Value) -> Option<Aabb3> {
    bounds(&b["bbox"]["min"], &b["bbox"]["max"])
}

/// Whole-model spans use the union of measured world bounds. Each occurrence counts once.
fn value(key: &str, m: Option<&Value>, bodies: &[Value]) -> Option<f64> {
    match key {
        "body_count" => m?["body_count"].as_f64(),
        "size_x_mm" | "size_y_mm" | "size_z_mm" => {
            let bbox = bodies.iter().try_fold(Aabb3::EMPTY, |a, b| Some(a.union(&body_box(b)?)))?;
            let size = bbox.size();
            let span = match key {
                "size_x_mm" => size.x,
                "size_y_mm" => size.y,
                _ => size.z,
            };
            (!bbox.is_empty() && span.is_finite()).then_some(span)
        }
        _ => {
            // Totals can omit a body with no density, no volume or a failed measurement.
            if bodies.iter().any(|b| b[key].as_f64().is_none_or(|v| v < 0.0) || (key != "area_mm2" && b["closed"] != true)) {
                return None;
            }
            let source = match m {
                Some(model) => &model["total"],
                None => bodies.first()?,
            };
            source[key].as_f64().filter(|v| *v >= 0.0)
        }
    }
}

// A measured failure takes precedence over a separate unresolved check.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Status {
    Pass,
    Review,
    Fail,
}

impl Status {
    fn text(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Review => "review",
            Self::Fail => "fail",
        }
    }
}

fn numeric(limits: &[Range<'_>], read: impl Fn(&str) -> Option<f64>) -> (Status, Vec<Value>) {
    let mut status = Status::Pass;
    let checks = limits
        .iter()
        .map(|r| {
            let measured = read(r.key);
            let margin = measured.map(|v| r.min.map(|lo| v - lo).unwrap_or(f64::INFINITY).min(r.max.map(|hi| hi - v).unwrap_or(f64::INFINITY)));
            let result = match margin {
                Some(x) if x < 0.0 => {
                    status = Status::Fail;
                    "fail"
                }
                Some(_) => "pass",
                None => {
                    status = status.max(Status::Review);
                    "unknown"
                }
            };
            json!({"metric":r.key,"min":r.min,"max":r.max,"observed":measured,"margin":margin,"status":result})
        })
        .collect();
    (status, checks)
}

fn check_body(rule: &Body<'_>, bodies: &[Value], reliable: bool) -> (Status, Value) {
    let mut matches = bodies.iter().filter(|b| b["name"] == rule.name);
    let first = matches.next();
    let count = usize::from(first.is_some()) + matches.count();
    let body = first.filter(|_| reliable && count == 1);
    let (mut status, checks) = numeric(&rule.limits, |key| value(key, None, std::slice::from_ref(body?)));
    let material = rule.material.map(|expected| {
        let observed = body.and_then(|b| label(&b["material"]));
        let result = match observed {
            Some(v) if v == expected => Status::Pass,
            Some(_) => Status::Fail,
            None => Status::Review,
        };
        status = status.max(result);
        json!({"expected":expected,"observed":observed,"status":result.text()})
    });
    (status, json!({"name":rule.name,"matches":count,"status":status.text(),"checks":checks,"material":material}))
}

/// Bounds can prove separation. A shared point between bounds alone cannot prove a collision.
fn screen(name: &str, region: &Aabb3, bodies: &[Value], reliable: bool) -> (Status, Value) {
    let mut hits = Vec::new();
    let mut count = 0;
    let mut missing = 0;
    for b in bodies {
        match body_box(b) {
            None => missing += 1,
            Some(bounds) if region.meets(&bounds) => {
                count += 1;
                if hits.len() < 8 {
                    hits.push(label(&b["name"]));
                }
            }
            _ => {}
        }
    }
    let status = if reliable && missing == 0 && count == 0 { Status::Pass } else { Status::Review };
    (
        status,
        json!({"name":name,"min_mm":<[f64;3]>::from(region.min),"max_mm":<[f64;3]>::from(region.max),
        "status":status.text(),"overlap_count":count,"overlapping_bounds":hits,"missing_bounds":missing}),
    )
}

fn evaluate(brief: &Brief<'_>, m: &Value, d: &Value) -> Value {
    let bodies = m["bodies"].as_array().map(Vec::as_slice).unwrap_or_default();
    let mut blockers = Vec::new();
    if bodies.is_empty() {
        blockers.push("no measured bodies");
    }
    if m["body_count"].as_u64() != u64::try_from(bodies.len()).ok()
        || m["truncated"] == true
        || m["warnings"].as_array().is_some_and(|w| !w.is_empty())
        || bodies.iter().any(|b| !b["error"].is_null())
        || m["unmeasured_bodies"].as_array().is_some_and(|b| !b.is_empty())
    {
        blockers.push("incomplete or warned measurements");
    }
    let mut warnings = 0usize;
    for key in ["timeline", "params"] {
        if let Some(items) = d[key].as_array() {
            if items.iter().any(|item| !item["error"].is_null()) {
                blockers.push(key);
            }
            warnings += items.iter().filter(|item| !item["warning"].is_null()).count();
        } else {
            blockers.push(key);
        }
    }
    if !d["newer_file"].is_null() {
        blockers.push("newer file version");
    }
    let reliable = blockers.is_empty();
    let (mut status, checks) = numeric(&brief.limits, |key| if reliable { value(key, Some(m), bodies) } else { None });
    if !reliable || warnings > 0 {
        status = status.max(Status::Review);
    }
    let mut out = json!({"schema":"forma.requirements/1","checks":checks,"blockers":blockers,"warning_count":warnings});
    if !brief.bodies.is_empty() {
        let mut rows = Vec::new();
        for rule in &brief.bodies {
            let (result, row) = check_body(rule, bodies, reliable);
            status = status.max(result);
            rows.push(row);
        }
        out["bodies"] = Value::Array(rows);
    }
    if !brief.regions.is_empty() {
        let mut rows = Vec::new();
        for (name, region) in &brief.regions {
            let (result, row) = screen(name, region, bodies, reliable);
            status = status.max(result);
            rows.push(row);
        }
        out["keep_out"] = Value::Array(rows);
    }
    out["status"] = json!(status.text());
    out["next"] = json!(match status {
        Status::Fail => "Review negative margins and material mismatches. Propose a change and check again after approval.",
        Status::Review => "Check body names, missing data, warnings and overlapping keep-out bounds. Resolve each unknown before accepting.",
        Status::Pass => "Requested limits met. Review material assumptions and any untested requirements separately.",
    });
    out
}

/// Validate a brief before opening a design or evaluating a recipe.
pub fn validate_requirements(spec: &Value) -> Result<(), String> {
    parse(spec).map(|_| ())
}

/// Check the full replies of inspect.measure and document.inspect for a single design.
pub fn check_requirements(spec: &Value, measurements: &Value, inspection: &Value) -> Result<Value, String> {
    Ok(evaluate(&parse(spec)?, measurements, inspection))
}

pub(super) fn run(b: &mut dyn Backend, args: &Map<String, Value>) -> Result<Value, String> {
    let parsed = parse(args.get("requirements").ok_or("requirements is required")?)?;
    let state = |b: &mut dyn Backend| {
        DesignState::from_revision_reply(&b.call("document.revision", json!({}))?).ok_or_else(|| "Document identity or revision missing".to_owned())
    };
    let before = state(b)?;
    let m = crate::tools::exec(b, "inspect.measure", json!({}))?;
    let d = b.call("document.inspect", json!({"timeline":"summary","bodies":false}))?;
    let after = state(b)?;
    if before.document_id != after.document_id || before.revision != after.revision {
        return Err("Design changed during the check. Inspect the current revision and retry.".to_owned());
    }
    let mut out = evaluate(&parsed, &m, &d);
    out["document_id"] = json!(before.document_id);
    out["revision"] = json!(before.revision);
    Ok(out)
}
