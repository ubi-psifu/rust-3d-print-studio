//! Ebene Polygonflächen teilen sich im STEP-Modell dieselben Eckpunkte.
use super::xyz;
use crate::cad::{sketch::SegmentKind, Feature};
use glam::{DQuat, DVec2, DVec3};
use std::io::{self, Write};

const TOL: f64 = 1e-7;

fn overlaps(a: DVec2, b: DVec2, c: DVec2, d: DVec2) -> bool {
    // Zwei getrennte Strecken haben eine trennende Achse.
    for axis in [
        DVec2::X,
        DVec2::Y,
        (b - a).perp().normalize(),
        (d - c).perp().normalize(),
    ] {
        let (a, b, c, d) = (a.dot(axis), b.dot(axis), c.dot(axis), d.dot(axis));
        if a.max(b) + TOL < c.min(d) || c.max(d) + TOL < a.min(b) {
            return false;
        }
    }
    true
}

fn orient(profile: &mut [DVec3], direction: DVec3) -> io::Result<()> {
    let n = profile.len();
    let bad = || {
        io::Error::other(
            "STEP benötigt eine einfache ebene Kontur und eine Extrusion mit positiver Dicke.",
        )
    };
    if !(3..=256).contains(&n) || !direction.is_finite() || profile.iter().any(|p| !p.is_finite()) {
        return Err(bad());
    }
    let edges = (0..n).map(|i| (profile[i], profile[(i + 1) % n]));
    let origin = profile[0];
    let normal = edges
        .clone()
        .map(|(a, b)| (a - origin).cross(b - origin))
        .sum::<DVec3>()
        .try_normalize()
        .ok_or_else(bad)?;
    let height = direction.dot(normal);
    if height.abs() <= TOL
        || profile
            .iter()
            .any(|p| (*p - origin).dot(normal).abs() > TOL)
        || edges.clone().any(|(a, b)| a.distance(b) <= TOL)
    {
        return Err(bad());
    }
    let u = (profile[1] - origin).normalize();
    let v = normal.cross(u);
    let flat: Vec<_> = profile
        .iter()
        .map(|p| DVec2::new((*p - origin).dot(u), (*p - origin).dot(v)))
        .collect();
    for i in 0..n {
        let j = (i + 1) % n;
        let prev = (i + n - 1) % n;
        let incoming = (flat[i] - flat[prev]).normalize();
        let outgoing = (flat[j] - flat[i]).normalize();
        if incoming.dot(outgoing) < 0. && incoming.perp_dot(outgoing).abs() < 1e-12 {
            return Err(bad());
        }
        for k in i + 2..n {
            let l = (k + 1) % n;
            if l != i && overlaps(flat[i], flat[j], flat[k], flat[l]) {
                return Err(bad());
            }
        }
    }
    if height < 0. {
        profile.reverse();
    }
    Ok(())
}

pub(super) fn write(
    mut out: impl Write,
    feature: &Feature,
    position: DVec3,
    rotation: DQuat,
    id: usize,
    product: &str,
) -> io::Result<()> {
    let (mut points, direction, scale) = match feature {
        Feature::Extrude {
            profile,
            direction,
            end_scale,
        } => (profile.clone(), *direction, *end_scale),
        Feature::SketchExtrude {
            sketch,
            height,
            end_scale,
            steps,
        } => {
            if sketch
                .segments
                .iter()
                .any(|s| !s.construction && s.kind != SegmentKind::Line)
            {
                return Err(io::Error::other(
                    "STEP unterstützt hier nur Skizzen mit geraden Konturkanten.",
                ));
            }
            let mut points = sketch.sample(*steps).map_err(io::Error::other)?;
            if points.len() < 4 || points[0].distance(*points.last().unwrap()) > TOL {
                return Err(io::Error::other("Die Skizzenkontur muss geschlossen sein."));
            }
            points.pop();
            (
                points,
                sketch.u.cross(sketch.v).normalize() * *height,
                *end_scale,
            )
        }
        _ => return Err(io::Error::other("Polygonextrusion erforderlich.")),
    };
    if scale != 1. {
        return Err(io::Error::other(
            "Für STEP die Endskalierung der Extrusion auf 1 setzen.",
        ));
    }
    orient(&mut points, direction)?;
    // Grundkörper belegen Nummern unter 130000. Pro Profil reichen 10000 Nummern.
    let mut next = 1_000_000 + id * 10_000;
    let mut entity = |body: String| -> io::Result<usize> {
        let number = next;
        next += 1;
        writeln!(out, "#{number} = {body};")?;
        Ok(number)
    };
    let mut coords = Vec::new();
    let mut locations = Vec::new();
    let mut vertices = Vec::new();
    for offset in [DVec3::ZERO, direction] {
        for p in &points {
            let coord = position + rotation * (*p + offset);
            let point = entity(format!("CARTESIAN_POINT('',{})", xyz(coord)))?;
            coords.push(coord);
            locations.push(point);
            vertices.push(entity(format!("VERTEX_POINT('',#{point})"))?);
        }
    }
    let n = points.len();
    let refs = |ids: &[usize]| {
        ids.iter()
            .map(|i| format!("#{i}"))
            .collect::<Vec<_>>()
            .join(",")
    };
    let mut faces = Vec::new();
    let mut edges = std::collections::HashMap::new();
    let mut face = |indices: Vec<usize>| -> io::Result<()> {
        let mut contour = Vec::new();
        let origin = coords[indices[0]];
        let mut area = DVec3::ZERO;
        for (&i, &j) in indices.iter().zip(indices.iter().cycle().skip(1)) {
            area += (coords[i] - origin).cross(coords[j] - origin);
            let (a, b) = (i.min(j), i.max(j));
            let edge = match edges.entry((a, b)) {
                std::collections::hash_map::Entry::Occupied(entry) => *entry.get(),
                std::collections::hash_map::Entry::Vacant(entry) => {
                    let axis = entity(format!(
                        "DIRECTION('',{})",
                        xyz((coords[b] - coords[a]).normalize())
                    ))?;
                    let vector = entity(format!("VECTOR('',#{axis},1.)"))?;
                    let line = entity(format!("LINE('',#{},#{vector})", locations[a]))?;
                    *entry.insert(entity(format!(
                        "EDGE_CURVE('',#{},#{},#{line},.T.)",
                        vertices[a], vertices[b]
                    ))?)
                }
            };
            let forward = if i == a { ".T." } else { ".F." };
            contour.push(entity(format!("ORIENTED_EDGE('',*,*,#{edge},{forward})"))?);
        }
        let ring = entity(format!("EDGE_LOOP('',({}))", refs(&contour)))?;
        let bound = entity(format!("FACE_OUTER_BOUND('',#{ring},.T.)"))?;
        let axis = entity(format!("DIRECTION('',{})", xyz(area.normalize())))?;
        let tangent = entity(format!(
            "DIRECTION('',{})",
            xyz((coords[indices[1]] - origin).normalize())
        ))?;
        let placement = entity(format!(
            "AXIS2_PLACEMENT_3D('',#{},#{axis},#{tangent})",
            locations[indices[0]]
        ))?;
        let plane = entity(format!("PLANE('',#{placement})"))?;
        faces.push(entity(format!(
            "ADVANCED_FACE('',(#{bound}),#{plane},.T.)"
        ))?);
        Ok(())
    };
    face((0..n).rev().collect())?;
    face((n..2 * n).collect())?;
    for i in 0..n {
        let j = (i + 1) % n;
        face(vec![i, j, j + n, i + n])?;
    }
    let shell = entity(format!("CLOSED_SHELL('',({}))", refs(&faces)))?;
    write!(
        out,
        include_str!("prism.step.in"),
        id = id,
        product = product,
        shell = shell
    )
}
