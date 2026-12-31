//! What the tests build from: the sample bodies in testdata/characters, the old client's
//! fixtures in testdata, and ways of holding two meshes or numbers to each other.

use std::collections::BTreeMap;

use serde_json::Value;

use crate::bodies::{Bodies, BodyDef};
use crate::body::BodyMesh;

/// A fixture from testdata.
pub fn fixture(name: &str) -> Value {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("testdata")
        .join(name);
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

/// The bodies in testdata/characters/`folder`, each by its file's name.
fn bodies_in(folder: &str, into: &mut Bodies) {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("testdata/characters")
        .join(folder);
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path
            .file_name()
            .unwrap()
            .to_str()
            .unwrap()
            .trim_end_matches(".body.json")
            .to_string();
        let body: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        into.insert(name, BodyDef::from_value(&body));
    }
}

/// The sample bodies the fixtures use, from testdata/characters/bodies.
pub fn sample_bodies() -> Bodies {
    let mut bodies = Bodies::new();
    bodies_in("bodies", &mut bodies);
    bodies
}

/// The sample bodies and every creature body, from testdata/characters/creatures.
pub fn creature_bodies() -> Bodies {
    let mut bodies = sample_bodies();
    bodies_in("creatures", &mut bodies);
    bodies
}

/// A JSON number, or NaN.
pub fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

/// Whether two numbers match within `tol` of the larger's size, NaN matching NaN.
pub fn near(a: f64, b: f64, tol: f64) -> bool {
    (a.is_nan() && b.is_nan()) || (a - b).abs() <= tol * a.abs().max(b.abs()).max(1.0)
}

/// Sums weighted by place, as the fixture's script makes them, leaving out what isn't a number.
pub fn sum(values: impl Iterator<Item = f64>, width: usize) -> f64 {
    values
        .enumerate()
        .filter(|(_, v)| !v.is_nan())
        .map(|(i, v)| (((i / width) % 97) + 1) as f64 * v)
        .sum()
}

/// A mesh's corners by part: positions, then colors.
pub fn by_part(m: &BodyMesh) -> BTreeMap<String, (Vec<f32>, Vec<f32>)> {
    let mut out: BTreeMap<String, (Vec<f32>, Vec<f32>)> = BTreeMap::new();
    for c in 0..m.parts.len() {
        let e = out.entry(m.part_names[m.parts[c] as usize].clone()).or_default();
        e.0.extend_from_slice(&m.positions[c * 3..c * 3 + 3]);
        e.1.extend_from_slice(&m.colors[c * 3..c * 3 + 3]);
    }
    out
}

/// How far apart two lists of faces' corners are, each corner held to the nearest corner of the
/// same face in the other, as a dent can wind a face either way.
pub fn off_by(a: &[f32], b: &[f32]) -> f32 {
    let mut worst = 0.0f32;
    for f in 0..a.len().min(b.len()) / 9 {
        for k in 0..3 {
            let p = &a[(f * 3 + k) * 3..(f * 3 + k) * 3 + 3];
            let near = (0..3)
                .map(|j| {
                    let q = &b[(f * 3 + j) * 3..(f * 3 + j) * 3 + 3];
                    (0..3).map(|i| (p[i] - q[i]).abs()).fold(0.0, f32::max)
                })
                .fold(f32::MAX, f32::min);
            worst = worst.max(near);
        }
    }
    worst
}
