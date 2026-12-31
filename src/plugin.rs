use crate::thread_table::{self, Profile, ThreadRecord, CLEARANCES, PITCHES};
use craft::plugin::{
    commands, control, log,
    types::{FieldFailure, PluginError},
};
use serde_json::{json, Value};
use wit_bindgen::generate;

generate!({ path: "wit", world: "command-plugin" });

const MAX_LENGTH_MM: f64 = 2000.0;

fn invalid(field: &str, reason: impl Into<String>) -> PluginError {
    PluginError::InvalidInput(FieldFailure {
        field: field.to_owned(),
        reason: reason.into(),
    })
}

/// Every feature name already in the design, so a new run never repeats one:
/// SolidCraft refuses a feature whose name is already taken.
fn existing_feature_names() -> std::collections::HashSet<String> {
    let mut names = std::collections::HashSet::new();
    match run("timeline.inspect", json!({"features": "all"})) {
        Ok(value) => {
            // The reply is one summary `{document_id, features, …}`; some hosts wrap
            // it in an array per component, so accept both shapes.
            let summaries: Vec<&Value> = match &value {
                Value::Array(items) => items.iter().collect(),
                other => vec![other],
            };
            for summary in summaries {
                if let Some(features) = summary.get("features").and_then(Value::as_array) {
                    for feature in features {
                        if let Some(name) = feature.get("name").and_then(Value::as_str) {
                            names.insert(name.to_owned());
                        }
                    }
                }
            }
        }
        Err(err) => log::log(
            log::Level::Warn,
            &format!("3D Print Threads: could not read the existing feature names: {err:?}"),
        ),
    }
    names
}

/// The name stem for this run's features, folder and body: the thread designation
/// (`M10x1.5`), or `M10x1.5 #2`, `#3`… when the design already has features whose
/// names start with it (for example a rod threaded M10x1.5 earlier).
fn unique_stem(name: &str, existing: &std::collections::HashSet<String>) -> String {
    let taken = |candidate: &str| {
        let prefix = format!("{candidate} ");
        existing
            .iter()
            .any(|other| other == candidate || other.starts_with(&prefix))
    };
    if !taken(name) {
        return name.to_owned();
    }
    for index in 2..=9999 {
        let candidate = format!("{name} #{index}");
        if !taken(&candidate) {
            return candidate;
        }
    }
    format!("{name} #{}", existing.len() + 2)
}

fn run(command: &str, args: Value) -> Result<Value, PluginError> {
    if control::cancelled() {
        return Err(PluginError::Cancelled);
    }
    let output = commands::run(command, &args.to_string())?;
    serde_json::from_str(&output).map_err(|e| {
        PluginError::Trap(format!(
            "SolidCraft returned invalid JSON for {command}: {e}"
        ))
    })
}

fn number_from(value: &Value, field: &str) -> Result<f64, PluginError> {
    match value {
        Value::Number(n) => n
            .as_f64()
            .ok_or_else(|| invalid(field, "must be a number")),
        Value::String(s) => s
            .trim()
            .parse::<f64>()
            .map_err(|_| invalid(field, format!("'{s}' is not a number"))),
        _ => Err(invalid(field, "must be a number")),
    }
}

fn get_number(params: &Value, field: &str, default: Option<f64>) -> Result<f64, PluginError> {
    match params.get(field) {
        None | Some(Value::Null) => default.ok_or_else(|| invalid(field, "is required")),
        Some(value) => {
            let number = number_from(value, field)?;
            if !number.is_finite() {
                return Err(invalid(field, "must be a finite number"));
            }
            Ok(number)
        }
    }
}

fn get_optional_number(params: &Value, field: &str) -> Result<Option<f64>, PluginError> {
    match params.get(field) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) if text.trim().is_empty() => Ok(None),
        Some(value) => {
            let number = number_from(value, field)?;
            if !number.is_finite() {
                return Err(invalid(field, "must be a finite number"));
            }
            Ok(Some(number))
        }
    }
}

fn get_bool(params: &Value, field: &str, default: bool) -> Result<bool, PluginError> {
    match params.get(field) {
        None | Some(Value::Null) => Ok(default),
        Some(Value::Bool(value)) => Ok(*value),
        Some(Value::String(text)) => match text.trim().to_ascii_lowercase().as_str() {
            "true" => Ok(true),
            "false" => Ok(false),
            _ => Err(invalid(field, "must be true or false")),
        },
        Some(_) => Err(invalid(field, "must be true or false")),
    }
}

fn get_hand(params: &Value) -> Result<bool, PluginError> {
    match params.get("hand") {
        None | Some(Value::Null) => Ok(false),
        Some(Value::String(text)) => match text.trim().to_ascii_lowercase().as_str() {
            "right" | "rh" => Ok(false),
            "left" | "lh" => Ok(true),
            _ => Err(invalid("hand", "must be right or left")),
        },
        Some(_) => Err(invalid("hand", "must be right or left")),
    }
}

fn get_shape(params: &Value) -> Result<&'static str, PluginError> {
    match params.get("shape") {
        None | Some(Value::Null) => Ok("hex"),
        Some(Value::String(text)) => match text.trim().to_ascii_lowercase().as_str() {
            "hex" | "hexagon" | "hex nut" => Ok("hex"),
            "round" | "round nut" | "cylinder" => Ok("round"),
            _ => Err(invalid("shape", "must be Hex or Round")),
        },
        Some(_) => Err(invalid("shape", "must be Hex or Round")),
    }
}

struct ThreadChoice {
    record: &'static ThreadRecord,
    clearance: f64,
    class_index: usize,
}

impl ThreadChoice {
    fn class_label(&self) -> &'static str {
        if self.class_index == 0 {
            "Clearance:0,2"
        } else {
            "Clearance:0,4"
        }
    }
}

fn resolve_thread(params: &Value) -> Result<ThreadChoice, PluginError> {
    let diameter = get_number(params, "diameter", None)?;
    if (diameter.fract()).abs() > 1e-6 {
        return Err(invalid(
            "diameter",
            "must be a whole number of millimetres from 6 to 100 (M6 to M100)",
        ));
    }
    if !(thread_table::MIN_SIZE as f64..=thread_table::MAX_SIZE as f64).contains(&diameter) {
        return Err(invalid(
            "diameter",
            "must be from 6 to 100 mm (the thread tables cover M6 to M100)",
        ));
    }
    let size = diameter.round() as u32;

    let pitch = get_number(params, "pitch", Some(1.5))?;
    if !PITCHES.iter().any(|p| (p - pitch).abs() < 1e-9) {
        return Err(invalid(
            "pitch",
            "must be one of 1.0, 1.5, 2.0, 2.5 or 3.0 mm (the pitches the XML tables list)",
        ));
    }
    let pitch = PITCHES
        .iter()
        .copied()
        .find(|p| (p - pitch).abs() < 1e-9)
        .unwrap();

    let clearance = get_number(params, "clearance", Some(0.2))?;
    let class_index = thread_table::clearance_index(clearance).ok_or_else(|| {
        invalid(
            "clearance",
            "must be 0.2 or 0.4 mm (the XML classes Clearance:0,2 and Clearance:0,4)",
        )
    })?;

    let record = thread_table::lookup(size, pitch).ok_or_else(|| {
        invalid(
            "diameter",
            format!("the tables have no row for M{size}x{pitch}"),
        )
    })?;
    Ok(ThreadChoice {
        record,
        clearance: CLEARANCES[class_index],
        class_index,
    })
}

fn designation(record: &ThreadRecord) -> String {
    format!("M{}x{:.1}", record.size, record.pitch)
}

fn validate_length(
    field: &str,
    value: f64,
    pitch: f64,
    name: &str,
) -> Result<(), PluginError> {
    if value <= 0.0 || value > MAX_LENGTH_MM {
        return Err(invalid(
            field,
            format!("must be greater than 0 and at most {MAX_LENGTH_MM} mm"),
        ));
    }
    if value < pitch - 1e-9 {
        return Err(invalid(
            field,
            format!("must be at least one pitch ({pitch} mm) for {name}"),
        ));
    }
    Ok(())
}

/// Where the part lies: unit axis plus two perpendicular unit directions `u` and `v`,
/// with `u x v = axis`, and the point `origin` on the axis at axial position 0.
/// `u` is the radial direction used by the groove's axial sketch.
#[derive(Clone, Copy)]
struct Frame {
    name: &'static str,
    axis: [f64; 3],
    u: [f64; 3],
    v: [f64; 3],
    origin: [f64; 3],
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

impl Frame {
    fn parse(axis_param: Option<&Value>) -> Result<Frame, PluginError> {
        let axis = match axis_param {
            None | Some(Value::Null) => "Z",
            Some(Value::String(text)) => text.trim(),
            Some(_) => return Err(invalid("axis", "must be Z, X or Y")),
        };
        match axis.to_ascii_uppercase().as_str() {
            "Z" => Ok(Frame {
                name: "Z",
                axis: [0.0, 0.0, 1.0],
                u: [1.0, 0.0, 0.0],
                v: [0.0, 1.0, 0.0],
                origin: [0.0, 0.0, 0.0],
            }),
            "X" => Ok(Frame {
                name: "X",
                axis: [1.0, 0.0, 0.0],
                u: [0.0, 1.0, 0.0],
                v: [0.0, 0.0, 1.0],
                origin: [0.0, 0.0, 0.0],
            }),
            "Y" => Ok(Frame {
                name: "Y",
                axis: [0.0, 1.0, 0.0],
                u: [0.0, 0.0, 1.0],
                v: [1.0, 0.0, 0.0],
                origin: [0.0, 0.0, 0.0],
            }),
            _ => Err(invalid("axis", "must be Z, X or Y")),
        }
    }

    /// A frame on an existing cylinder face: `origin` is a point on the face's axis
    /// and `direction` its axis direction. The axis is turned to its positive
    /// orientation (the sign of its largest component is made positive) so "start" and
    /// "length" always run from the low-coordinate end; handedness does not depend on
    /// the axis sign because `u x v = axis` is kept right-handed.
    fn from_axis(origin: [f64; 3], direction: [f64; 3]) -> Result<Frame, PluginError> {
        let axis = unit_axis(direction)?;
        let name = if axis[0].abs() > 0.999 {
            "X"
        } else if axis[1].abs() > 0.999 {
            "Y"
        } else if axis[2].abs() > 0.999 {
            "Z"
        } else {
            "face"
        };
        // Prefer world X as the radial sketch direction unless the axis is nearly along it.
        let seed = if axis[0].abs() > 0.9 {
            [0.0, 1.0, 0.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        let share = dot(seed, axis);
        let mut u = [
            seed[0] - axis[0] * share,
            seed[1] - axis[1] * share,
            seed[2] - axis[2] * share,
        ];
        let ulen = dot(u, u).sqrt();
        u = [u[0] / ulen, u[1] / ulen, u[2] / ulen];
        let v = cross(axis, u);
        Ok(Frame {
            name,
            axis,
            u,
            v,
            origin,
        })
    }

    /// A point `s` mm along the axis and `r` mm out along `u`.
    fn p(&self, s: f64, r: f64) -> [f64; 3] {
        [
            self.origin[0] + self.axis[0] * s + self.u[0] * r,
            self.origin[1] + self.axis[1] * s + self.u[1] * r,
            self.origin[2] + self.axis[2] * s + self.u[2] * r,
        ]
    }
}

/// The groove's closed outline in the axial half-plane as (radius, axial) points,
/// centred on axial position 0. Flanks are 45 degrees and cross the pitch radius where
/// groove and tooth are each half a pitch wide (a 90 degree included angle). Crest and
/// root are flats at the class's major and minor diameters. The outline caps at 49% of a
/// pitch on each side so neighbouring turns never touch, and reaches past the surface so
/// the cut clears it. `blank_radius` is the surface the groove is cut into (an existing
/// shaft); the outline always reaches `clear` past it, so a shaft thicker than the
/// table's major radius still gets a full-depth cut (its crest is its own surface).
fn groove_points(
    record: &ThreadRecord,
    profile: Profile,
    internal: bool,
    blank_radius: Option<f64>,
) -> Vec<[f64; 2]> {
    let pitch = record.pitch;
    let rp = profile.pitch_dia / 2.0;
    let rmaj = profile.major / 2.0;
    let rmin = profile.minor / 2.0;
    let cap = pitch / 2.0 - 0.01 * pitch;
    let clear = 0.25 * pitch + 0.2;

    if !internal {
        // External thread: the groove opens outward from the root at the minor radius.
        let u_root = rmin;
        let half_root = pitch / 4.0 + (u_root - rp);
        let u_cap = rp - pitch / 4.0 + cap;
        let u_far = blank_radius.unwrap_or(rmaj).max(rmaj) + clear;
        let capped = u_cap < u_far;
        let half_far = if capped {
            cap
        } else {
            pitch / 4.0 + (u_far - rp)
        };
        let mut points = vec![[u_root, -half_root]];
        if capped {
            points.push([u_cap, -cap]);
        }
        points.push([u_far, -half_far]);
        points.push([u_far, half_far]);
        if capped {
            points.push([u_cap, cap]);
        }
        points.push([u_root, half_root]);
        points
    } else {
        // Internal thread: the groove is the screw's tooth space, opening inward from
        // the root at the major radius.
        let u_root = rmaj;
        let half_root = pitch / 4.0 - (u_root - rp);
        let u_cap = rp + pitch / 4.0 - cap;
        let u_far = (rmin - clear).max(0.25 * rmin);
        let capped = u_cap > u_far;
        let half_far = if capped {
            cap
        } else {
            pitch / 4.0 - (u_far - rp)
        };
        let mut points = vec![[u_root, -half_root]];
        if capped {
            points.push([u_cap, -cap]);
        }
        points.push([u_far, -half_far]);
        points.push([u_far, half_far]);
        if capped {
            points.push([u_cap, cap]);
        }
        points.push([u_root, half_root]);
        points
    }
}

struct Builder {
    features: Vec<u64>,
    label: String,
}

impl Builder {
    fn new(label: String) -> Self {
        Self {
            features: Vec::new(),
            label,
        }
    }

    fn call(&mut self, command: &str, args: Value) -> Result<Value, PluginError> {
        let reply = run(command, args)?;
        if let Some(id) = reply.get("feature").and_then(Value::as_u64) {
            self.features.push(id);
        }
        Ok(reply)
    }

    fn new_sketch(&mut self, args: Value) -> Result<u64, PluginError> {
        let reply = run("sketch.create", args)?;
        let id = reply
            .get("sketch")
            .and_then(Value::as_u64)
            .ok_or_else(|| PluginError::Trap("sketch.create did not return a sketch id".to_owned()))?;
        self.features.push(id);
        Ok(id)
    }

    fn finish_sketch(&mut self) -> Result<(), PluginError> {
        run("sketch.finish", json!({}))?;
        Ok(())
    }

    /// Hide the construction sketch once the coil has taken its outline, so the part
    /// is not shown with a floating profile. The sketch stays in the timeline.
    fn hide_sketch(&self, sketch: u64, name: &str) {
        let args = json!({"items": [sketch], "visible": false});
        if let Err(err) = run("browser.visibility", args) {
            log::log(
                log::Level::Warn,
                &format!(
                    "3D Print Threads: the {name} thread profile sketch could not be hidden: {err:?}"
                ),
            );
        }
    }

    /// Put every feature this run made into one timeline folder. If the host refuses
    /// (for example because the features are no longer one contiguous run), the built
    /// geometry is kept and only the folder is skipped.
    fn group(self) {
        if self.features.is_empty() {
            return;
        }
        let args = json!({"name": self.label, "features": self.features});
        if let Err(err) = run("timeline.group", args) {
            log::log(
                log::Level::Warn,
                &format!(
                    "3D Print Threads: the features were built but could not be grouped into one timeline folder: {err:?}"
                ),
            );
        }
    }
}

fn created_body(reply: &Value) -> Result<String, PluginError> {
    reply
        .get("created_bodies")
        .and_then(Value::as_array)
        .and_then(|bodies| bodies.first())
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| PluginError::Trap("SolidCraft did not report the body it created".to_owned()))
}

/// Sketch the groove outline and sweep it as a coil, trim the coil to the part's
/// length, and cut it from `body`. `length` is the threaded length along the axis
/// starting at the frame origin; the groove runs one pitch past each end.
/// `blank_radius` is the existing surface radius when threading an existing body.
fn cut_groove(
    builder: &mut Builder,
    frame: Frame,
    record: &ThreadRecord,
    profile: Profile,
    internal: bool,
    body: &str,
    length: f64,
    name: &str,
    left_hand: bool,
    blank_radius: Option<f64>,
) -> Result<(), PluginError> {
    let pitch = record.pitch;
    let points = groove_points(record, profile, internal, blank_radius);
    let r_big = points
        .iter()
        .map(|point| point[0])
        .fold(f64::NEG_INFINITY, f64::max)
        + 1.0;
    let start = -pitch;
    let turns = length / pitch + 2.0;

    let sketch = builder.new_sketch(json!({
        "plane": {"origin": frame.p(start, 0.0), "x_dir": frame.u, "y_dir": frame.axis},
        "project_edges": false,
        "name": format!("{name} thread profile")
    }))?;
    run(
        "sketch.line",
        json!({
            "sketch": sketch,
            "points": points,
            "closed": true,
            "infer": false
        }),
    )?;
    builder.finish_sketch()?;

    let coil = builder.call(
        "solid.coil",
        json!({
            "sketch": sketch,
            "base": frame.p(start, 0.0),
            "axis": frame.axis,
            "pitch": pitch,
            "revolutions": turns,
            "clockwise": left_hand,
            "operation": "new",
            "body_name": format!("{name} groove tool"),
            "name": format!("{name} coil")
        }),
    )?;
    let tool = created_body(&coil)?;
    builder.hide_sketch(sketch, name);

    builder.call(
        "solid.cylinder",
        json!({
            "radius": r_big,
            "height": length,
            "base": frame.p(0.0, 0.0),
            "axis": frame.axis,
            "operation": "intersect",
            "targets": [&tool],
            "name": format!("{name} trim")
        }),
    )?;

    builder.call(
        "solid.combine",
        json!({
            "target": body,
            "tools": [&tool],
            "operation": "cut",
            "name": format!("{name} thread")
        }),
    )?;
    Ok(())
}

/// Fill a widening chamfer cone at the end of a threaded hole back to a cylindrical
/// blank so the straight thread can run through it to the mouth face. The cone opens
/// away from the picked face (a countersunk hole mouth): joining a cylinder of the
/// cone's mouth radius (reaching 0.2 mm into the surrounding material) over the cone's
/// axial band turns the cone into solid material, which the bore cut and the coil
/// groove then thread exactly like the rest of the hole. `high` selects the cone past
/// the face's high end (otherwise the low end); `span_start` is the face axial
/// coordinate where the frame origin sits. Returns the length of cone filled.
fn fill_chamfer_cone(
    builder: &mut Builder,
    frame: &Frame,
    face: &CylinderFace,
    high: bool,
    cone: ChamferCone,
    span_start: f64,
    name: &str,
) -> Result<f64, PluginError> {
    let extent = cone.extent;
    if extent <= 0.0 {
        return Ok(0.0);
    }
    // Frame axial position of the cone's junction circle with the picked face.
    let z_junction = if high { face.height } else { 0.0 } - span_start;
    let z_mouth = if high {
        z_junction + extent
    } else {
        z_junction - extent
    };
    let r_mouth = face.radius + cone.tan_half * extent;
    let base = frame.p(z_junction.min(z_mouth), 0.0);
    let label = if high { "high" } else { "low" };
    builder.call(
        "solid.cylinder",
        json!({
            "radius": r_mouth + 0.2,
            "height": extent,
            "base": base,
            "axis": frame.axis,
            "operation": "join",
            "targets": [&face.body],
            "name": format!("{name} chamfer fill {label}")
        }),
    )?;
    Ok(extent)
}

/// Hex nut widths across flats for the standard sizes from M6 to M100
/// (ISO 4032-style); other sizes interpolate between the neighbours and round.
fn auto_across_flats(size: u32) -> f64 {
    const TABLE: [(u32, f64); 30] = [
        (6, 10.0),
        (8, 13.0),
        (10, 16.0),
        (12, 18.0),
        (14, 21.0),
        (16, 24.0),
        (18, 27.0),
        (20, 30.0),
        (22, 34.0),
        (24, 36.0),
        (27, 41.0),
        (30, 46.0),
        (33, 50.0),
        (36, 55.0),
        (39, 60.0),
        (42, 65.0),
        (45, 70.0),
        (48, 75.0),
        (52, 80.0),
        (56, 85.0),
        (60, 90.0),
        (64, 95.0),
        (68, 100.0),
        (72, 105.0),
        (76, 110.0),
        (80, 115.0),
        (85, 120.0),
        (90, 125.0),
        (95, 130.0),
        (100, 135.0),
    ];
    for pair in TABLE.windows(2) {
        let (size0, value0) = pair[0];
        let (size1, value1) = pair[1];
        if size == size0 {
            return value0;
        }
        if size > size0 && size < size1 {
            let share = (size - size0) as f64 / (size1 - size0) as f64;
            return (value0 + (value1 - value0) * share).round();
        }
    }
    135.0
}

fn build_rod(params: &Value) -> Result<Value, PluginError> {
    let choice = resolve_thread(params)?;
    let record = choice.record;
    let profile = record.ext[choice.class_index];
    let pitch = record.pitch;
    let thread = designation(record);
    let name = unique_stem(&thread, &existing_feature_names());

    let length = get_number(params, "length", Some(30.0))?;
    validate_length("length", length, pitch, &thread)?;
    let frame = Frame::parse(params.get("axis"))?;
    let left_hand = get_hand(params)?;
    let chamfer = get_bool(params, "chamfer_ends", true)?;

    let label = format!("{} rod {:.1}", name, choice.clearance);
    let mut builder = Builder::new(label.clone());

    let blank = builder.call(
        "solid.cylinder",
        json!({
            "radius": profile.major / 2.0,
            "height": length,
            "base": [0.0, 0.0, 0.0],
            "axis": frame.axis,
            "operation": "new",
            "body_name": label,
            "name": format!("{name} blank")
        }),
    )?;
    let body = created_body(&blank)?;

    if chamfer {
        let rmaj = profile.major / 2.0;
        builder.call(
            "solid.chamfer",
            json!({
                "edges": [frame.p(0.0, rmaj), frame.p(length, rmaj)],
                "distance": thread_table::lead_chamfer(pitch),
                "tangent_chain": false,
                "body": &body,
                "name": format!("{name} chamfer")
            }),
        )?;
    }

    cut_groove(
        &mut builder,
        frame,
        record,
        profile,
        false,
        &body,
        length,
        &name,
        left_hand,
        None,
    )?;
    builder.group();

    Ok(json!({
        "designation": thread,
        "feature_prefix": name,
        "type": "external",
        "class": choice.class_label(),
        "clearance": choice.clearance,
        "diameter": record.size,
        "pitch": pitch,
        "major_diameter": profile.major,
        "pitch_diameter": profile.pitch_dia,
        "minor_diameter": profile.minor,
        "thread_length": length,
        "hand": if left_hand { "left" } else { "right" },
        "axis": frame.name,
        "body": body
    }))
}

fn build_nut(params: &Value) -> Result<Value, PluginError> {
    let choice = resolve_thread(params)?;
    let record = choice.record;
    let profile = record.int[choice.class_index];
    let pitch = record.pitch;
    let thread = designation(record);
    let name = unique_stem(&thread, &existing_feature_names());

    let height = get_number(params, "height", Some(8.0))?;
    validate_length("height", height, pitch, &thread)?;
    let shape = get_shape(params)?;
    let frame = Frame::parse(params.get("axis"))?;
    let left_hand = get_hand(params)?;
    let chamfer = get_bool(params, "chamfer_mouth", true)?;

    let rmaj = profile.major / 2.0;
    let rmin = profile.minor / 2.0;
    // At least 1 mm of wall at the flats (hex) or at the outside diameter (round).
    let min_outer = 2.0 * (rmaj + 1.0);

    let label = format!("{} {} nut {:.1}", name, shape, choice.clearance);
    let mut builder = Builder::new(label.clone());
    let mut across_flats_out: Option<f64> = None;
    let mut outer_diameter_out: Option<f64> = None;

    let body = if shape == "hex" {
        let across_flats = match get_optional_number(params, "across_flats")? {
            Some(value) if value > 0.0 => value,
            Some(_) => {
                return Err(invalid(
                    "across_flats",
                    "must be greater than 0 mm; leave it empty for the automatic size",
                ))
            }
            None => auto_across_flats(record.size),
        };
        if across_flats < min_outer - 1e-9 {
            return Err(invalid(
                "across_flats",
                format!(
                    "{across_flats} mm leaves less than 1 mm of wall around the thread; use at least {min_outer:.1} mm for {thread}"
                ),
            ));
        }
        across_flats_out = Some(across_flats);

        let sketch = builder.new_sketch(json!({
            "plane": {"origin": [0.0, 0.0, 0.0], "x_dir": frame.u, "y_dir": frame.v},
            "project_edges": false,
            "name": format!("{name} hex")
        }))?;
        run(
            "sketch.polygon.inscribed",
            json!({
                "sketch": sketch,
                "center": [0.0, 0.0],
                "radius": across_flats / 3.0_f64.sqrt(),
                "sides": 6,
                "angle": 0.0
            }),
        )?;
        builder.finish_sketch()?;
        let hex = builder.call(
            "solid.extrude",
            json!({
                "sketch": sketch,
                "distance": height,
                "operation": "new",
                "body_name": label,
                "name": format!("{name} hex")
            }),
        )?;
        created_body(&hex)?
    } else {
        let outer_diameter = match get_optional_number(params, "outer_diameter")? {
            Some(value) if value > 0.0 => value,
            Some(_) => {
                return Err(invalid(
                    "outer_diameter",
                    "must be greater than 0 mm; leave it empty for diameter + 6 mm",
                ))
            }
            None => record.size as f64 + 6.0,
        };
        if outer_diameter < min_outer - 1e-9 {
            return Err(invalid(
                "outer_diameter",
                format!(
                    "{outer_diameter} mm leaves less than 1 mm of wall around the thread; use at least {min_outer:.1} mm for {thread}"
                ),
            ));
        }
        outer_diameter_out = Some(outer_diameter);
        let round = builder.call(
            "solid.cylinder",
            json!({
                "radius": outer_diameter / 2.0,
                "height": height,
                "base": [0.0, 0.0, 0.0],
                "axis": frame.axis,
                "operation": "new",
                "body_name": label,
                "name": format!("{name} round blank")
            }),
        )?;
        created_body(&round)?
    };

    // Bore at the internal minor diameter; the coil groove then cuts the thread into it.
    builder.call(
        "solid.cylinder",
        json!({
            "radius": rmin,
            "height": height + 0.1,
            "base": frame.p(-0.05, 0.0),
            "axis": frame.axis,
            "operation": "cut",
            "targets": [&body],
            "name": format!("{name} bore")
        }),
    )?;

    if chamfer {
        builder.call(
            "solid.chamfer",
            json!({
                "edges": [frame.p(0.0, rmin), frame.p(height, rmin)],
                "distance": thread_table::lead_chamfer(pitch),
                "tangent_chain": false,
                "body": &body,
                "name": format!("{name} chamfer")
            }),
        )?;
    }

    cut_groove(
        &mut builder,
        frame,
        record,
        profile,
        true,
        &body,
        height,
        &name,
        left_hand,
        None,
    )?;
    builder.group();

    Ok(json!({
        "designation": thread,
        "feature_prefix": name,
        "type": "internal",
        "shape": shape,
        "class": choice.class_label(),
        "clearance": choice.clearance,
        "diameter": record.size,
        "pitch": pitch,
        "major_diameter": profile.major,
        "pitch_diameter": profile.pitch_dia,
        "minor_diameter": profile.minor,
        "tap_drill": record.tap_drill,
        "height": height,
        "across_flats": across_flats_out,
        "outer_diameter": outer_diameter_out,
        "hand": if left_hand { "left" } else { "right" },
        "axis": frame.name,
        "body": body
    }))
}

/// Unit axis with its sign turned so the largest component is positive.
fn unit_axis(direction: [f64; 3]) -> Result<[f64; 3], PluginError> {
    let length = dot(direction, direction).sqrt();
    if !length.is_finite() || length < 1e-9 {
        return Err(invalid(
            "face",
            "the picked face has no axis direction; pick a round shaft or hole",
        ));
    }
    let mut axis = [
        direction[0] / length,
        direction[1] / length,
        direction[2] / length,
    ];
    let mut largest = 0;
    for i in 1..3 {
        if axis[i].abs() > axis[largest].abs() {
            largest = i;
        }
    }
    if axis[largest] < 0.0 {
        axis = [-axis[0], -axis[1], -axis[2]];
    }
    Ok(axis)
}

fn value_point(value: &Value) -> Option<[f64; 3]> {
    let items = value.as_array()?;
    if items.len() != 3 {
        return None;
    }
    Some([
        items[0].as_f64()?,
        items[1].as_f64()?,
        items[2].as_f64()?,
    ])
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn scale(a: [f64; 3], k: f64) -> [f64; 3] {
    [a[0] * k, a[1] * k, a[2] * k]
}

fn norm(a: [f64; 3]) -> f64 {
    dot(a, a).sqrt()
}

/// One picked face from the dialog's selection field, as the app sends it:
/// `{"type": "face", "body": "Body1", "index": 3, "point": [x, y, z]}`.
struct PickRef {
    body: String,
    index: Option<u64>,
    point: Option<[f64; 3]>,
}

fn parse_face_pick(params: &Value) -> Result<PickRef, PluginError> {
    let item = match params.get("face") {
        Some(Value::Array(items)) => match items.first() {
            Some(first) => first,
            None => {
                return Err(invalid(
                    "face",
                    "pick the round face to thread (a shaft's side or a hole's wall)",
                ))
            }
        },
        Some(value @ Value::Object(_)) => value,
        _ => {
            return Err(invalid(
                "face",
                "pick the round face to thread (a shaft's side or a hole's wall)",
            ))
        }
    };
    let body = item
        .get("body")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| {
            invalid(
                "face",
                "the pick names no body; click the round side of a shaft or the wall of a hole in the viewport",
            )
        })?;
    Ok(PickRef {
        body,
        index: item.get("index").and_then(Value::as_u64),
        point: item.get("point").and_then(value_point),
    })
}

/// A chamfer cone continuing a cylindrical face past one of its ends.
#[derive(Clone, Copy, Default)]
struct ChamferCone {
    /// Axial length of the cone (0 = no cone).
    extent: f64,
    /// Tangent of the cone's half angle: radius gained per mm of axial run.
    tan_half: f64,
    /// True when the cone opens away from the face (a hole-mouth chamfer: the radius
    /// grows as the cone leaves the face); false when it narrows (a shaft-tip chamfer).
    widening: bool,
}

/// A cylindrical face of an existing body: where its axis is and how far it runs.
struct CylinderFace {
    body: String,
    index: u64,
    /// Unit axis, sign turned to its positive orientation.
    axis: [f64; 3],
    /// A point on the axis (the cylinder's own origin).
    origin: [f64; 3],
    radius: f64,
    /// Axial length of the face.
    height: f64,
    /// Axial position of the face's low end, measured from `origin` along `axis`.
    axial_start: f64,
    /// Axial length of a chamfer cone continuing the face past its low end (0 = none).
    chamfer_low: f64,
    /// Axial length of a chamfer cone continuing the face past its high end (0 = none).
    chamfer_high: f64,
    /// The chamfer cone at the low end, when one continues the face there.
    cone_low: ChamferCone,
    /// The chamfer cone at the high end, when one continues the face there.
    cone_high: ChamferCone,
    /// True when the face's low end is a free (convex) end: the body stops there at
    /// a square end face (a shaft tip, a hole mouth). False when the material widens
    /// past the end (a shaft standing on a base, a counterbore floor, a blind hole's
    /// floor), where the corner is concave.
    free_low: bool,
    /// True when the face's high end is a free (convex) end.
    free_high: bool,
}

fn resolve_cylinder_face(params: &Value) -> Result<CylinderFace, PluginError> {
    let pick = parse_face_pick(params)?;
    let reply = run("model.faces", json!({ "body": pick.body }))?;
    let faces: &Vec<Value> = if let Some(list) = reply.get("faces").and_then(Value::as_array) {
        list
    } else if let Some(first) = reply.as_array().and_then(|rows| rows.first()) {
        first
            .get("faces")
            .and_then(Value::as_array)
            .ok_or_else(|| PluginError::Trap("model.faces returned no faces list".to_owned()))?
    } else {
        return Err(PluginError::Trap(
            "model.faces returned an unexpected reply".to_owned(),
        ));
    };

    let mut chosen: Option<&Value> = None;
    if let Some(index) = pick.index {
        chosen = faces
            .iter()
            .find(|face| face.get("index").and_then(Value::as_u64) == Some(index));
    }
    if chosen.is_none() {
        if let Some(point) = pick.point {
            let mut best = f64::INFINITY;
            for face in faces {
                let target = face
                    .get("point")
                    .and_then(value_point)
                    .or_else(|| face.get("centroid").and_then(value_point));
                if let Some(target) = target {
                    let distance = norm(sub(target, point));
                    if distance < best {
                        best = distance;
                        chosen = Some(face);
                    }
                }
            }
        }
    }
    if chosen.is_none() && pick.index.is_none() && pick.point.is_none() {
        // No identifier at all: accept the body's only cylindrical face.
        let cylinders: Vec<&Value> = faces
            .iter()
            .filter(|face| face.get("cylinder").is_some_and(Value::is_object))
            .collect();
        if cylinders.len() == 1 {
            chosen = Some(cylinders[0]);
        }
    }
    let face = chosen.ok_or_else(|| {
        invalid(
            "face",
            format!(
                "the picked face was not found on body '{}'; pick the round side of a shaft or the wall of a hole",
                pick.body
            ),
        )
    })?;

    let cylinder = face
        .get("cylinder")
        .filter(|cyl| cyl.is_object())
        .ok_or_else(|| {
            invalid(
                "face",
                "the picked face is not round; pick the cylindrical side of a shaft or the wall of a hole",
            )
        })?;
    let radius = cylinder
        .get("radius")
        .and_then(Value::as_f64)
        .filter(|value| *value > 0.0 && value.is_finite())
        .ok_or_else(|| {
            invalid(
                "face",
                "the picked face has no usable radius; pick the cylindrical side of a shaft or the wall of a hole",
            )
        })?;
    let axis_raw = cylinder
        .get("axis")
        .and_then(value_point)
        .ok_or_else(|| PluginError::Trap("model.faces gave no cylinder axis".to_owned()))?;
    let origin = cylinder
        .get("origin")
        .and_then(value_point)
        .ok_or_else(|| PluginError::Trap("model.faces gave no cylinder origin".to_owned()))?;
    let axis = unit_axis(axis_raw)?;
    let centroid = face
        .get("centroid")
        .and_then(value_point)
        .ok_or_else(|| PluginError::Trap("model.faces gave no face centroid".to_owned()))?;
    let area = face
        .get("area")
        .and_then(Value::as_f64)
        .filter(|value| *value > 0.0)
        .ok_or_else(|| PluginError::Trap("model.faces gave no face area".to_owned()))?;

    // A full cylindrical face has its centroid on the axis and its area = 2 pi r h.
    let offset = sub(centroid, origin);
    let axial = dot(offset, axis);
    let radial = sub(offset, scale(axis, axial));
    if norm(radial) > 0.02 * radius + 1e-4 {
        return Err(invalid(
            "face",
            "the picked face is not a full round face; pick the whole side of a shaft or the whole wall of a hole",
        ));
    }
    let height = area / (2.0 * std::f64::consts::PI * radius);
    if !height.is_finite() || height <= 0.0 {
        return Err(invalid(
            "face",
            "the picked face has no measurable length; pick the whole side of a shaft or the whole wall of a hole",
        ));
    }
    let index = face.get("index").and_then(Value::as_u64).unwrap_or(0);
    let axial_start = axial - height / 2.0;
    let (cone_low, cone_high) = adjacent_chamfer_extensions(
        faces,
        origin,
        axis,
        radius,
        axial_start,
        axial_start + height,
    );
    let (free_low, free_high) = free_face_ends(faces, origin, axis, axial_start, axial_start + height);
    Ok(CylinderFace {
        body: pick.body,
        index,
        axis,
        origin,
        radius,
        height,
        axial_start,
        chamfer_low: cone_low.extent,
        chamfer_high: cone_high.extent,
        cone_low,
        cone_high,
        free_low,
        free_high,
    })
}

/// Which ends of a cylindrical face are free (convex) ends. The end of the face is
/// free when a planar face of the body lies in the end plane, square to the axis, and
/// faces the same way the face runs out (outward): a shaft tip's end cap, the rim of a
/// hole's mouth. Turning a chamfer there cuts a lead-in cone out of the solid's own
/// corner. Where the material widens past the end instead (a shaft standing on a
/// base, a blind hole's floor, a counterbore floor) the plane at the end faces back
/// toward the face: the corner is concave, and chamfering it would cut a flared skirt
/// into the surrounding face instead of a lead-in.
fn free_face_ends(
    faces: &[Value],
    origin: [f64; 3],
    axis: [f64; 3],
    lo: f64,
    hi: f64,
) -> (bool, bool) {
    let mut low = false;
    let mut high = false;
    let axial_tol = 1e-3;
    for face in faces {
        if face.get("surface_type").and_then(Value::as_str) != Some("plane") {
            continue;
        }
        let Some(normal) = face.get("plane_normal").and_then(value_point) else {
            continue;
        };
        let normal_len = dot(normal, normal).sqrt();
        if !normal_len.is_finite() || normal_len < 1e-9 {
            continue;
        }
        let n = scale(normal, 1.0 / normal_len);
        let facing = dot(n, axis);
        if facing.abs() < 1.0 - 1e-6 {
            continue; // the plane is not square to the axis
        }
        let Some(centroid) = face.get("centroid").and_then(value_point) else {
            continue;
        };
        let t = dot(sub(centroid, origin), axis);
        // Low end: the face runs out toward -axis, so a free end cap faces -axis.
        if (t - lo).abs() <= axial_tol && facing <= -1.0 + 1e-6 {
            low = true;
        }
        // High end: the face runs out toward +axis, so a free end cap faces +axis.
        if (t - hi).abs() <= axial_tol && facing >= 1.0 - 1e-6 {
            high = true;
        }
    }
    (low, high)
}

/// The chamfer cones that continue a cylindrical face past its ends. A cone counts
/// when it is coaxial with the face, meets it at the face's end circle and opens away
/// from the face: a shaft chamfer narrows outward, a hole-mouth chamfer widens
/// outward. Threading then runs through the cone so the groove is cut into the
/// chamfer, as on a real thread.
fn adjacent_chamfer_extensions(
    faces: &[Value],
    origin: [f64; 3],
    axis: [f64; 3],
    radius: f64,
    lo: f64,
    hi: f64,
) -> (ChamferCone, ChamferCone) {
    let mut low = ChamferCone::default();
    let mut high = ChamferCone::default();
    let radial_tol = 1e-3 * radius + 1e-3;
    let axial_tol = 2e-2;
    for face in faces {
        let Some(cone) = face.get("cone").filter(|value| value.is_object()) else {
            continue;
        };
        let Some(apex) = cone.get("apex").and_then(value_point) else {
            continue;
        };
        let Some(cone_axis) = cone.get("axis").and_then(value_point) else {
            continue;
        };
        let Some(half_angle) = cone.get("half_angle_deg").and_then(Value::as_f64) else {
            continue;
        };
        let cone_length = dot(cone_axis, cone_axis).sqrt();
        if !cone_length.is_finite() || cone_length < 1e-9 {
            continue;
        }
        if (dot(cone_axis, axis) / cone_length).abs() < 1.0 - 1e-6 {
            continue; // the cone is not coaxial with the face
        }
        let from_origin = sub(apex, origin);
        let apex_t = dot(from_origin, axis);
        let apex_radial = sub(from_origin, scale(axis, apex_t));
        if norm(apex_radial) > radial_tol {
            continue; // the apex is off the face axis
        }
        let half = half_angle.to_radians();
        let (tan, sin) = (half.tan(), half.sin());
        if !tan.is_finite() || !sin.is_finite() || tan.abs() < 1e-6 {
            continue;
        }
        let Some(area) = face.get("area").and_then(Value::as_f64) else {
            continue;
        };
        let Some(centroid) = face.get("centroid").and_then(value_point) else {
            continue;
        };
        let centroid_t = dot(sub(centroid, origin), axis);
        // The cone's lateral area gives its far radius: r1^2 - r2^2 = area sin / pi
        // for a narrowing cone, r2^2 - r1^2 = ... for a widening one.
        let delta = area.abs() * sin.abs() / std::f64::consts::PI;
        let r_at = |t: f64| (t - apex_t).abs() * tan.abs();
        for (end, outward) in [(lo, -1.0_f64), (hi, 1.0_f64)] {
            if (r_at(end) - radius).abs() > radial_tol {
                continue; // the cone does not meet the face at this end circle
            }
            // Narrowing outward: the apex lies beyond the end, at end + outward * e.
            // Widening outward: the apex lies inside the face, at end - outward * e.
            // Where the apex of a cone meeting this end circle at the face radius sits:
            // beyond the end for a narrowing cone, inside the face for a widening one.
            let apex_narrowing = end + outward * radius / tan.abs();
            let apex_widening = end - outward * radius / tan.abs();
            let narrowing_r2 = radius * radius - delta;
            let widening_r2 = radius * radius + delta;
            let mut extent = 0.0_f64;
            let mut widening = false;
            if narrowing_r2 > 0.0 && (apex_t - apex_narrowing).abs() <= axial_tol {
                let r2 = narrowing_r2.sqrt();
                let e = (radius - r2) / tan.abs();
                if e > 0.02 {
                    extent = e;
                }
            }
            if extent == 0.0 && widening_r2 > 0.0 && (apex_t - apex_widening).abs() <= axial_tol {
                let r2 = widening_r2.sqrt();
                let e = (r2 - radius) / tan.abs();
                if e > 0.02 {
                    extent = e;
                    widening = true;
                }
            }
            if extent == 0.0 {
                continue;
            }
            let band = (centroid_t - end) * outward;
            if band < -axial_tol || band > extent + axial_tol {
                continue; // the cone face is not on the outer side of this end
            }
            let cone = ChamferCone {
                extent,
                tan_half: tan.abs(),
                widening,
            };
            if outward > 0.0 && high.extent == 0.0 {
                high = cone;
            } else if outward < 0.0 && low.extent == 0.0 {
                low = cone;
            }
        }
    }
    (low, high)
}

/// Where the thread runs on the picked face: `start` (mm from the face's low end) and
/// `length` (mm). Without `length` the thread runs to the face's far end.
fn thread_span(
    params: &Value,
    face_height: f64,
    pitch: f64,
    name: &str,
) -> Result<(f64, f64), PluginError> {
    let start = get_number(params, "start", Some(0.0))?;
    if start < 0.0 {
        return Err(invalid(
            "start",
            "must be 0 or more: it is the distance from the near end of the face to the start of the thread",
        ));
    }
    if start >= face_height - 1e-9 {
        return Err(invalid(
            "start",
            format!(
                "{start} mm is at or past the far end of the picked face, which is {face_height:.2} mm long"
            ),
        ));
    }
    let length = match get_optional_number(params, "length")? {
        Some(value) => value,
        None => face_height - start,
    };
    validate_length("length", length, pitch, name)?;
    if start + length > face_height + 1e-6 {
        return Err(invalid(
            "length",
            format!(
                "{length} mm starting {start} mm in runs past the far end of the picked face, which is {face_height:.2} mm long (at most {:.2} mm from that start)",
                face_height - start
            ),
        ));
    }
    // Snap to the face's own length when it ends where the face ends (avoids a
    // sub-micron step between the face end and the chamfer edge point).
    let length = if (start + length - face_height).abs() <= 1e-6 {
        face_height - start
    } else {
        length
    };
    Ok((start, length))
}

/// Frame on the picked face with axial position 0 at `offset` mm from the face's low
/// end (the point where the thread starts).
fn face_frame(face: &CylinderFace, offset: f64) -> Result<Frame, PluginError> {
    let origin = add(face.origin, scale(face.axis, face.axial_start + offset));
    Frame::from_axis(origin, face.axis)
}

/// Stretch the threaded span over the chamfer cones continuing the face at the ends
/// it reaches: returns (span start, span length, low extension, high extension).
/// A span that stops short of an end (a `start` or `length` the user set) is left as is.
fn extend_over_chamfers(face: &CylinderFace, start: f64, length: f64) -> (f64, f64, f64, f64) {
    let over_low = if start <= 1e-6 { face.chamfer_low } else { 0.0 };
    let over_high = if start + length >= face.height - 1e-6 {
        face.chamfer_high
    } else {
        0.0
    };
    (
        start - over_low,
        length + over_low + over_high,
        over_low,
        over_high,
    )
}

/// End chamfers at the ends of the threaded span that coincide with the ends of the
/// picked face (the only places where a round edge exists on the existing body). An
/// end is chamfered only when it is a free (convex) end of the face; returns whether
/// the low and the high end were chamfered.
fn chamfer_span_ends(
    builder: &mut Builder,
    frame: &Frame,
    face: &CylinderFace,
    start: f64,
    length: f64,
    over_low: f64,
    over_high: f64,
    radius: f64,
    pitch: f64,
    name: &str,
    body: &str,
) -> Result<(bool, bool), PluginError> {
    // An end that already has a chamfer cone is not chamfered again: the thread runs
    // through that cone instead. An end that is not free (the shaft stands on a base,
    // the hole ends in a counterbore floor or a blind floor) has a concave corner
    // there: chamfering it would cut a flared bevel into the face it stands on, so
    // it stays square.
    let chamfer_low = start <= 1e-6 && over_low <= 1e-6 && face.free_low;
    let chamfer_high =
        start + length >= face.height - 1e-6 && over_high <= 1e-6 && face.free_high;
    let mut edges: Vec<[f64; 3]> = Vec::new();
    if chamfer_low {
        edges.push(frame.p(0.0, radius));
    }
    if chamfer_high {
        edges.push(frame.p(over_low + length, radius));
    }
    if edges.is_empty() {
        return Ok((false, false));
    }
    builder.call(
        "solid.chamfer",
        json!({
            "edges": edges,
            "distance": thread_table::lead_chamfer(pitch),
            "tangent_chain": false,
            "body": body,
            "name": format!("{name} chamfer")
        }),
    )?;
    Ok((chamfer_low, chamfer_high))
}

/// Thread an existing round shaft: cut the external groove into a cylindrical face of
/// the picked body. The groove root and flanks come from the table; the outline reaches
/// past the shaft's actual surface, so the finished crest is the shaft's own diameter.
fn build_shaft(params: &Value) -> Result<Value, PluginError> {
    let choice = resolve_thread(params)?;
    let record = choice.record;
    let profile = record.ext[choice.class_index];
    let pitch = record.pitch;
    let thread = designation(record);
    let name = unique_stem(&thread, &existing_feature_names());
    let face = resolve_cylinder_face(params)?;
    let left_hand = get_hand(params)?;
    let chamfer = get_bool(params, "chamfer_ends", false)?;

    let r_face = face.radius;
    let rmin = profile.minor / 2.0;
    if r_face < rmin - 1e-9 {
        return Err(invalid(
            "face",
            format!(
                "the shaft is Ø{:.2} mm; a {thread} external thread needs a shaft of at least Ø{:.3} mm (the thread's minor diameter)",
                r_face * 2.0,
                profile.minor
            ),
        ));
    }
    // Crest flat left on the shaft surface: P/2 − 2 (r − rp). Below 0.05 P there is
    // practically no crest, so the shaft is thicker than this thread can be cut on.
    let max_blank = profile.pitch_dia + 0.45 * pitch;
    if r_face * 2.0 > max_blank + 1e-9 {
        return Err(invalid(
            "face",
            format!(
                "the shaft is Ø{:.2} mm; a {thread} thread can only be cut on a shaft up to Ø{:.2} mm (a thicker shaft leaves no crest) — pick a larger thread size",
                r_face * 2.0,
                max_blank
            ),
        ));
    }

    let (start, length) = thread_span(params, face.height, pitch, &thread)?;
    let (span_start, span_length, over_low, over_high) = extend_over_chamfers(&face, start, length);
    let frame = face_frame(&face, span_start)?;
    let label = format!("{} shaft {:.1}", name, choice.clearance);
    let mut builder = Builder::new(label);

    // The table's external profile fixes the crest at its major diameter. A blank
    // thicker than that is turned down to it over the threaded span first: keeping
    // the blank's own surface as the crest leaves the thread oversized and eats the
    // clearance class against the mating hole (a Ø10 blank with M10x1.5 leaves
    // 0.003 mm at the crest instead of 0.1). The material is removed with a ring
    // tool (outer cylinder minus a bore at the major radius). The ring only wraps
    // the blank's own skin: its outer radius clears the face radius by a hair, so it
    // never reaches past the shaft into a base plate or collar around it (a wider
    // ring cuts a circular slot around the shaft foot). It reaches past the span
    // ends only where the span runs over a chamfer cone, so a partial span gets steps.
    let rmaj = profile.major / 2.0;
    let turned = r_face > rmaj + 1e-4;
    let blank = if turned { rmaj } else { r_face };
    if turned {
        let ring_outer = r_face + 0.001;
        let ext_low = if over_low > 0.0 { 0.05 } else { 0.0 };
        let ext_high = if over_high > 0.0 { 0.05 } else { 0.0 };
        let ring_height = span_length + ext_low + ext_high;
        let ring = builder.call(
            "solid.cylinder",
            json!({
                "radius": ring_outer,
                "height": ring_height,
                "base": frame.p(-ext_low, 0.0),
                "axis": frame.axis,
                "operation": "new",
                "body_name": format!("{name} turn tool"),
                "name": format!("{name} turn tool")
            }),
        )?;
        let ring_body = created_body(&ring)?;
        builder.call(
            "solid.cylinder",
            json!({
                "radius": rmaj,
                "height": ring_height + 0.1,
                "base": frame.p(-ext_low - 0.05, 0.0),
                "axis": frame.axis,
                "operation": "cut",
                "targets": [&ring_body],
                "name": format!("{name} turn bore")
            }),
        )?;
        builder.call(
            "solid.combine",
            json!({
                "target": &face.body,
                "tools": [&ring_body],
                "operation": "cut",
                "name": format!("{name} turn to major")
            }),
        )?;
    }

    let mut chamfered_low = false;
    let mut chamfered_high = false;
    if chamfer {
        // Only free (convex) ends are chamfered: the top of this shaft, not the
        // shoulder where it stands on the base.
        let ends = chamfer_span_ends(
            &mut builder,
            &frame,
            &face,
            start,
            length,
            over_low,
            over_high,
            blank,
            pitch,
            &name,
            &face.body,
        )?;
        chamfered_low = ends.0;
        chamfered_high = ends.1;
    }

    cut_groove(
        &mut builder,
        frame,
        record,
        profile,
        false,
        &face.body,
        span_length,
        &name,
        left_hand,
        Some(blank),
    )?;
    builder.group();

    Ok(json!({
        "designation": thread,
        "feature_prefix": name,
        "type": "external",
        "part": "existing shaft",
        "class": choice.class_label(),
        "clearance": choice.clearance,
        "diameter": record.size,
        "pitch": pitch,
        "major_diameter": profile.major,
        "pitch_diameter": profile.pitch_dia,
        "minor_diameter": profile.minor,
        "shaft_diameter": r_face * 2.0,
        "turned_to_diameter": if turned { Some(profile.major) } else { None },
        "thread_length": span_length,
        "start": start,
        "thread_start": span_start,
        "chamfer_extension": { "low": over_low, "high": over_high },
        "chamfered_ends": { "low": chamfered_low, "high": chamfered_high },
        "hand": if left_hand { "left" } else { "right" },
        "axis": frame.name,
        "body": face.body,
        "face_index": face.index
    }))
}

/// Thread an existing round hole: cut the internal groove into a cylindrical face of
/// the picked body. The hole is first brought to the thread's minor diameter over the
/// threaded length: a smaller hole is reamed up to it (as tapping does); a larger hole
/// (up to the thread's nominal diameter) is filled down to it — a sleeve cylinder is
/// joined into the hole's wall and the bore re-cut — so the nut crest always lands on
/// the table's minor diameter. Holes larger than the nominal diameter are refused.
fn build_hole(params: &Value) -> Result<Value, PluginError> {
    let choice = resolve_thread(params)?;
    let record = choice.record;
    let profile = record.int[choice.class_index];
    let pitch = record.pitch;
    let thread = designation(record);
    let name = unique_stem(&thread, &existing_feature_names());
    let face = resolve_cylinder_face(params)?;
    let left_hand = get_hand(params)?;
    let chamfer = get_bool(params, "chamfer_mouth", false)?;

    let r_hole = face.radius;
    let nominal = record.size as f64;
    let rmin = profile.minor / 2.0;
    if r_hole * 2.0 > nominal + 1e-6 {
        return Err(invalid(
            "face",
            format!(
                "the hole is Ø{:.2} mm — larger than the {thread} nominal diameter Ø{:.0} mm. A hole can only be threaded with a thread at least as large as the hole: pick a larger thread size (its nominal diameter must be at least the hole's), or pick a smaller hole. Holes up to Ø{:.0} mm are brought to the thread's minor diameter Ø{:.3} mm automatically",
                r_hole * 2.0,
                nominal,
                nominal,
                profile.minor
            ),
        ));
    }

    let (start, length) = thread_span(params, face.height, pitch, &thread)?;
    let (span_start, span_length, over_low, over_high) = extend_over_chamfers(&face, start, length);
    let frame = face_frame(&face, span_start)?;
    let label = format!("{} hole {:.1}", name, choice.clearance);
    let mut builder = Builder::new(label);

    let bored = r_hole < rmin - 1e-4;
    let filled = r_hole > rmin + 1e-4;
    if filled {
        // Fill the hole down to the thread's minor diameter: join a cylinder that
        // reaches 0.2 mm into the existing wall over the picked face's own length,
        // then bore it back to the minor diameter. The body stays one solid; only
        // the hole inside the threaded band becomes the thread blank.
        // The fill stops at the face ends: a chamfer cone beyond them is wider than
        // this fill cylinder and would leave a sleeve standing inside the chamfer.
        builder.call(
            "solid.cylinder",
            json!({
                "radius": r_hole + 0.2,
                "height": length,
                "base": frame.p(over_low, 0.0),
                "axis": frame.axis,
                "operation": "join",
                "targets": [&face.body],
                "name": format!("{name} fill to minor")
            }),
        )?;
    }
    // A chamfer cone that opens away from the picked face (a countersunk hole mouth)
    // is filled back to a cylindrical blank and threaded straight through: the thread
    // runs to the mouth face as a continuous, constant-diameter thread, like the rest
    // of the bore. The fill plugs cover the cone bands the threaded span reaches.
    let mut cone_thread_low = 0.0;
    let mut cone_thread_high = 0.0;
    if over_high > 0.0 && face.cone_high.widening && face.cone_high.extent > 0.0 {
        cone_thread_high = fill_chamfer_cone(
            &mut builder,
            &frame,
            &face,
            true,
            face.cone_high,
            span_start,
            &name,
        )?;
    }
    if over_low > 0.0 && face.cone_low.widening && face.cone_low.extent > 0.0 {
        cone_thread_low = fill_chamfer_cone(
            &mut builder,
            &frame,
            &face,
            false,
            face.cone_low,
            span_start,
            &name,
        )?;
    }
    if filled || bored || cone_thread_low > 0.0 || cone_thread_high > 0.0 {
        // Bore at the thread's minor diameter: the reamed hole for a small hole, the
        // trimmed inside of the fill for a large one, and the open core through the
        // chamfer fill plugs.
        builder.call(
            "solid.cylinder",
            json!({
                "radius": rmin,
                "height": span_length + 0.1,
                "base": frame.p(-0.05, 0.0),
                "axis": frame.axis,
                "operation": "cut",
                "targets": [&face.body],
                "name": format!("{name} bore")
            }),
        )?;
    }

    let mut chamfered_low = false;
    let mut chamfered_high = false;
    if chamfer {
        // After the ream or fill the mouth edge sits on the minor diameter. Only free
        // (convex) ends are chamfered: an open hole mouth, not a counterbore floor or
        // the floor of a blind hole.
        let ends = chamfer_span_ends(
            &mut builder,
            &frame,
            &face,
            start,
            length,
            over_low,
            over_high,
            rmin,
            pitch,
            &name,
            &face.body,
        )?;
        chamfered_low = ends.0;
        chamfered_high = ends.1;
    }

    cut_groove(
        &mut builder,
        frame,
        record,
        profile,
        true,
        &face.body,
        span_length,
        &name,
        left_hand,
        None,
    )?;
    builder.group();

    Ok(json!({
        "designation": thread,
        "feature_prefix": name,
        "type": "internal",
        "part": "existing hole",
        "class": choice.class_label(),
        "clearance": choice.clearance,
        "diameter": record.size,
        "pitch": pitch,
        "major_diameter": profile.major,
        "pitch_diameter": profile.pitch_dia,
        "minor_diameter": profile.minor,
        "tap_drill": record.tap_drill,
        "hole_diameter": r_hole * 2.0,
        "bored_to_diameter": if bored { Some(rmin * 2.0) } else { None },
        "filled_to_diameter": if filled { Some(rmin * 2.0) } else { None },
        "thread_length": span_length,
        "start": start,
        "thread_start": span_start,
        "chamfer_extension": { "low": over_low, "high": over_high },
        "chamfer_thread": { "low": cone_thread_low, "high": cone_thread_high },
        "chamfered_ends": { "low": chamfered_low, "high": chamfered_high },
        "hand": if left_hand { "left" } else { "right" },
        "axis": frame.name,
        "body": face.body,
        "face_index": face.index
    }))
}

struct ThreadsPlugin;

impl exports::craft::plugin::entry::Guest for ThreadsPlugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        let value: Value = serde_json::from_str(&params)
            .map_err(|e| invalid("params", format!("invalid JSON parameters: {e}")))?;
        if !value.is_object() {
            return Err(invalid("params", "parameters must be a JSON object"));
        }
        let result = match entry.as_str() {
            "rod" => build_rod(&value)?,
            "nut" => build_nut(&value)?,
            "shaft" => build_shaft(&value)?,
            "hole" => build_hole(&value)?,
            other => {
                return Err(invalid(
                    "entry",
                    format!(
                        "unknown entry '{other}'; expected 'rod', 'nut', 'shaft' or 'hole'"
                    ),
                ))
            }
        };
        Ok(result.to_string())
    }
}

export!(ThreadsPlugin);
