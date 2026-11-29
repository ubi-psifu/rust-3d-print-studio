use rust_3d_print_studio::{
    files::{load, save, Output},
    geometry::{Object, Shape},
};
use std::path::Path;

#[test]
fn step_rejects_unsupported_models_without_replacing_the_target() {
    let mut p = load(Path::new("examples/modelle/Referenzzylinder.r3dp")).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("Körper.step");
    save(&target, &p, Output::StepCylinder, false).unwrap();
    let original = std::fs::read_to_string(&target).unwrap();
    assert!(original.contains("MANIFOLD_SOLID_BREP"));
    assert!(original.contains("CYLINDRICAL_SURFACE"));
    p.objects[0].size.y = 15.;
    assert!(save(&target, &p, Output::StepCylinder, true).is_err());
    p.objects[0].size.y = 14.;
    p.objects.push(Object::new(Shape::Cone, glam::DVec3::ZERO));
    assert!(save(&target, &p, Output::StepCylinder, true).is_err());
    p.objects.remove(0);
    assert!(save(&target, &p, Output::StepCylinder, true).is_err());
    assert_eq!(std::fs::read_to_string(target).unwrap(), original);
}

#[test]
fn step_tube_uses_feature_diameter_for_the_inner_wall() {
    use rust_3d_print_studio::cad::Feature;
    let mut project = load(Path::new("examples/modelle/Referenzrohr.r3dp")).unwrap();
    let object = &mut project.objects[0];
    object.feature = Some(Feature::Primitive {
        shape: Shape::Tube,
        size: object.size,
        bore: 6.0,
    });
    object.rebuild().unwrap();
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("Rohr.stp");
    save(&path, &project, Output::StepCylinder, false).unwrap();
    let step = std::fs::read_to_string(path).unwrap();
    assert_eq!(step.matches("CYLINDRICAL_SURFACE").count(), 2);
    assert!(step.contains("CYLINDRICAL_SURFACE('',#1046,3.0000000000000000E0)"));
}

#[test]
fn bored_box_keeps_independent_width_and_depth() {
    let mut project = load(Path::new("examples/modelle/Referenzbohrquader.r3dp")).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Quader.step");
    project.objects[0].size.x = 36.;
    project.objects[0].bore = 5.;
    save(&path, &project, Output::StepCylinder, false).unwrap();
    let original = std::fs::read_to_string(&path).unwrap();
    assert_eq!(original.matches("ADVANCED_FACE(").count(), 7);
    assert!(original.contains("CYLINDRICAL_SURFACE('',#1200,2.5000000000000000E0)"));
    project.objects[0].bore = project.objects[0].size.y;
    assert!(save(&path, &project, Output::StepCylinder, true).is_err());
    assert_eq!(original, std::fs::read_to_string(path).unwrap());
}

#[test]
fn step_exports_named_parts_and_rejects_an_empty_plate() {
    let mut project = load(Path::new("examples/modelle/STEP-Platte.r3dp")).unwrap();
    project.objects[0].name = "A'B#2\\C😀".into();
    project.objects[1].name = project.objects[0].name.clone();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Platte.stp");
    save(&path, &project, Output::StepCylinder, false).unwrap();
    let original = std::fs::read_to_string(&path).unwrap();
    assert_eq!(original.matches("MANIFOLD_SOLID_BREP").count(), 3);
    assert_eq!(
        original
            .matches(r"A''B#2\X2\005C\X0\C\X4\0001F600\X0\")
            .count(),
        2
    );
    project.objects.clear();
    assert!(save(&path, &project, Output::StepCylinder, true).is_err());
    assert_eq!(original, std::fs::read_to_string(path).unwrap());
}

#[test]
fn selection_keeps_project_numbers_and_skips_an_unsupported_neighbor() {
    use rust_3d_print_studio::files::save_step_selection;
    let p = load(Path::new("examples/modelle/STEP-Auswahl.r3dp")).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("Teile.stp");
    save_step_selection(&target, &p, &[2, 1, 2], false).unwrap();
    let original = std::fs::read_to_string(&target).unwrap();
    assert_eq!(original.matches("MANIFOLD_SOLID_BREP").count(), 2);
    assert!(original.contains("Block #3"));
    assert!(original.contains("Rohr ''B''"));
    for indices in [&[][..], &[1, 9], &[0, 2]] {
        assert!(save_step_selection(&target, &p, indices, true).is_err());
        assert_eq!(original, std::fs::read_to_string(&target).unwrap());
    }
}

#[test]
fn plain_box_exports_six_planes_and_no_inner_loop() {
    use rust_3d_print_studio::cad::Feature;
    let mut p = load(Path::new("examples/modelle/Referenzquader.r3dp")).unwrap();
    let obj = &mut p.objects[0];
    obj.feature = Some(Feature::Primitive {
        shape: Shape::Box,
        size: obj.size,
        bore: 8.,
    });
    obj.rebuild().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Quader.step");
    save(&path, &p, Output::StepCylinder, false).unwrap();
    let step = std::fs::read_to_string(path).unwrap();
    assert_eq!(step.matches("PLANE(").count(), 6);
    assert_eq!(step.matches("EDGE_CURVE(").count(), 12);
    assert_eq!(step.matches("VERTEX_POINT(").count(), 8);
    assert!(!step.contains("CYLINDRICAL_SURFACE"));
}

#[test]
fn sketch_prism_keeps_shared_edges_on_a_mixed_plate() {
    use rust_3d_print_studio::cad::{sketch::Sketch, Feature};
    let mut project = load(Path::new("examples/modelle/Winkelprofil.r3dp")).unwrap();
    let mut part = project.objects[0].clone();
    part.feature = Some(Feature::SketchExtrude {
        sketch: Sketch::default(),
        height: -6.,
        end_scale: 1.25,
        steps: 12,
    });
    part.rebuild().unwrap();
    project.objects.push(part);
    project
        .objects
        .push(Object::new(Shape::Box, glam::DVec3::ZERO));
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Platte.step");
    save(&path, &project, Output::StepCylinder, false).unwrap();
    let text = std::fs::read_to_string(path).unwrap();
    assert_eq!(text.matches("MANIFOLD_SOLID_BREP").count(), 3);
    assert_eq!(text.matches("ADVANCED_FACE(").count(), 8 + 6 + 6);
    assert_eq!(text.matches("EDGE_CURVE(").count(), 18 + 12 + 12);
    let mut ids = std::collections::HashSet::new();
    for line in text.lines().filter(|line| line.starts_with('#')) {
        assert!(ids.insert(line.split_once(" = ").unwrap().0));
    }
}

#[test]
fn invalid_scale_leaves_existing_step_file_intact() {
    use rust_3d_print_studio::cad::Feature;
    let mut project = load(Path::new("examples/modelle/Winkelprofil.r3dp")).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Prisma.step");
    save(&path, &project, Output::StepCylinder, false).unwrap();
    let before = std::fs::read(&path).unwrap();
    let Some(Feature::Extrude { end_scale, .. }) = &mut project.objects[0].feature else {
        panic!()
    };
    *end_scale = 0.;
    assert!(save(&path, &project, Output::StepCylinder, true)
        .unwrap_err()
        .to_string()
        .contains("Endskalierung"));
    assert_eq!(std::fs::read(path).unwrap(), before);
}

#[test]
fn expanding_oblique_profile_uses_local_vertex_mean() {
    use glam::DVec3;
    use rust_3d_print_studio::cad::Feature;
    let mut project = load(Path::new("examples/modelle/Winkelprofil-verjuengt.r3dp")).unwrap();
    let part = &mut project.objects[0];
    part.position = DVec3::ZERO;
    part.rotation = DVec3::ZERO;
    part.feature = Some(Feature::Extrude {
        profile: vec![DVec3::ZERO, DVec3::X * 6., DVec3::Y * 3.],
        direction: DVec3::new(2., 3., -4.),
        end_scale: 2.,
    });
    part.rebuild().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Profil.step");
    save(&path, &project, Output::StepCylinder, false).unwrap();
    let step = std::fs::read_to_string(path).unwrap();
    for (x, y, z) in [(0., 2., -4.), (12., 2., -4.), (0., 8., -4.)] {
        assert!(step.contains(&format!("CARTESIAN_POINT('',({x:.16E},{y:.16E},{z:.16E}))")));
    }
}
