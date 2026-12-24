//! Bounded, data-only acceptance checks over existing inspection replies.
//! The same evaluator runs in the CLI and the connected and headless MCP hosts.
use serde_json::{Map, Value, json};

use crate::{Backend, DesignState};

const METRICS: &[&str] = &["area_mm2", "body_count", "mass_g", "size_x_mm", "size_y_mm", "size_z_mm", "volume_mm3"];

pub(super) fn schema() -> Value {
    let mut fields = Map::new();
    for key in METRICS {
        let limit =
            if *key == "body_count" { json!({"type":"integer","minimum":0,"maximum":u32::MAX}) } else { json!({"type":"number","minimum":0}) };
        fields.insert(
            (*key).into(),
            json!({"type":"object","minProperties":1,"additionalProperties":false,
            "properties":{"min":limit,"max":limit}}),
        );
    }
    json!({"type":"object", "description":"Inclusive limits for the whole model. Sizes are world-axis spans. Use at least one min or max per metric.",
        "minProperties":1,"additionalProperties":false,"properties":fields})
}

struct Range<'a> {
    key: &'a str,
    min: Option<f64>,
    max: Option<f64>,
}

fn ranges(spec: &Value) -> Result<Vec<Range<'_>>, String> {
    let fields = spec.as_object().filter(|f| !f.is_empty()).ok_or("requirements must be a nonempty object")?;
    fields
        .iter()
        .map(|(key, bounds)| {
            if !METRICS.contains(&key.as_str()) {
                return Err(format!("Unknown requirement {key}. Choose from {}", METRICS.join(", ")));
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
        })
        .collect()
}

/// Resolve world-axis spans across all measured placements. Do not add individual lengths.
fn span(bodies: &[Value], axis: usize) -> Option<f64> {
    let mut low = f64::INFINITY;
    let mut high = f64::NEG_INFINITY;
    for b in bodies {
        let min = b["bbox"]["min"][axis].as_f64()?;
        let max = b["bbox"]["max"][axis].as_f64()?;
        if min > max {
            return None;
        }
        low = low.min(min);
        high = high.max(max);
    }
    let size = high - low;
    size.is_finite().then_some(size)
}

fn value(key: &str, m: &Value, bodies: &[Value]) -> Option<f64> {
    match key {
        "body_count" => m["body_count"].as_f64(),
        "size_x_mm" => span(bodies, 0),
        "size_y_mm" => span(bodies, 1),
        "size_z_mm" => span(bodies, 2),
        _ => {
            // Totals can omit a body with no density, no volume or a failed measurement.
            if bodies.iter().any(|b| b[key].as_f64().is_none_or(|v| v < 0.0) || (key != "area_mm2" && b["closed"] != true)) {
                return None;
            }
            m["total"][key].as_f64().filter(|v| *v >= 0.0)
        }
    }
}

fn evaluate(ranges: &[Range<'_>], m: &Value, d: &Value) -> Value {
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
    let mut status = if blockers.is_empty() && warnings == 0 { "pass" } else { "review" };
    let checks: Vec<_> = ranges
        .iter()
        .map(|r| {
            let measured = if blockers.is_empty() { value(r.key, m, bodies) } else { None };
            let margin = measured.map(|v| r.min.map(|lo| v - lo).unwrap_or(f64::INFINITY).min(r.max.map(|hi| hi - v).unwrap_or(f64::INFINITY)));
            let result = match margin {
                Some(x) if x < 0.0 => {
                    status = "fail";
                    "fail"
                }
                Some(_) => "pass",
                None => {
                    if status == "pass" {
                        status = "review";
                    }
                    "unknown"
                }
            };
            json!({"metric":r.key,"min":r.min,"max":r.max,"observed":measured,"margin":margin,"status":result})
        })
        .collect();
    json!({"schema":"forma.requirements/1","status":status,"checks":checks,"blockers":blockers,"warning_count":warnings,
    "next":match status {
        "fail"=>"Review negative margins. Propose a parameter change and check again after approval.",
        "review"=>"Inspect warnings, rebuild errors, open bodies and missing measurements before accepting.",
        _=>"Requested limits met. Review material assumptions and any untested requirements separately."
    }})
}

/// Validate a brief before opening a design or evaluating a recipe.
pub fn validate_requirements(spec: &Value) -> Result<(), String> {
    ranges(spec).map(|_| ())
}

/// Check the full replies of inspect.measure and document.inspect for a single design.
pub fn check_requirements(spec: &Value, measurements: &Value, inspection: &Value) -> Result<Value, String> {
    Ok(evaluate(&ranges(spec)?, measurements, inspection))
}

pub(super) fn run(b: &mut dyn Backend, args: &Map<String, Value>) -> Result<Value, String> {
    let parsed = ranges(args.get("requirements").ok_or("requirements is required")?)?;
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
