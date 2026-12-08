use super::*;

fn profile() -> JobProfile {
    JobProfile {
        bed_width_mm: 80.0,
        bed_height_mm: 80.0,
        max_feed_mm_per_min: 5000.0,
        max_spindle_value: 1000,
        air_assist: false,
    }
}

fn operation(mode: OperationMode) -> JobOperation {
    JobOperation {
        id: String::from("op"),
        mode,
        speed_mm_per_min: 1000.0,
        power_percent: 50.0,
        passes: 1,
        line_interval_mm: 1.0,
        enabled: true,
        image_mode: ImageMode::Threshold,
        invert: false,
        overscan_mm: 0.0,
        scan_angle_deg: 0.0,
        bidirectional: true,
    }
}

fn square(half: f64) -> Polyline {
    Polyline {
        points: vec![
            [-half, -half],
            [half, -half],
            [half, half],
            [-half, half],
            [-half, -half],
        ],
        closed: true,
    }
}

fn object(polylines: Vec<Polyline>, x: f64) -> JobObject {
    JobObject {
        x,
        y: 40.0,
        width_mm: 20.0,
        height_mm: 20.0,
        base_width_mm: 20.0,
        base_height_mm: 20.0,
        rotation_deg: 0.0,
        mirror_x: false,
        mirror_y: false,
        settings_override: None,
        operation_id: String::from("op"),
        visible: true,
        geometry: JobGeometry::Vector { polylines },
    }
}

fn request(mode: OperationMode, objects: Vec<JobObject>) -> JobRequest {
    JobRequest {
        profile: profile(),
        operations: vec![operation(mode)],
        objects,
    }
}

#[test]
fn line_mode_cuts_inner_shapes_first() {
    let job: JobRequest = request(
        OperationMode::Line,
        vec![object(vec![square(10.0), square(4.0)], 40.0)],
    );
    let path: Toolpath = build(&job).expect("job");
    let first_burn: &Move = path.moves.iter().find(|step| step.power > 0).expect("burn");

    assert!((first_burn.x - 40.0).abs() <= 4.0 && (first_burn.y - 40.0).abs() <= 4.0);
    assert!((stats(&path).burn_mm - (80.0 + 32.0)).abs() < 1e-6);
}

#[test]
fn fill_mode_leaves_holes_empty() {
    let job: JobRequest = request(
        OperationMode::Fill,
        vec![object(vec![square(10.0), square(5.0)], 40.0)],
    );
    let path: Toolpath = build(&job).expect("job");

    // 20 rows of 20 mm, minus the 10 x 10 hole.
    assert!((stats(&path).burn_mm - 300.0).abs() < 1e-6);
}

#[test]
fn jobs_outside_the_bed_are_refused() {
    let job: JobRequest = request(OperationMode::Line, vec![object(vec![square(10.0)], 75.0)]);

    assert!(matches!(build(&job), Err(AppError::InvalidJob(_))));
}

#[test]
fn disabled_operations_make_an_empty_job() {
    let mut job: JobRequest = request(OperationMode::Line, vec![object(vec![square(10.0)], 40.0)]);
    job.operations[0].enabled = false;

    assert!(matches!(build(&job), Err(AppError::EmptyJob)));
}

#[test]
fn gcode_keeps_the_laser_off_while_travelling() {
    let job: JobRequest = request(
        OperationMode::Line,
        vec![
            object(vec![square(5.0)], 20.0),
            object(vec![square(5.0)], 60.0),
        ],
    );
    let lines: Vec<String> = gcode::lines(&build(&job).expect("job"), &job.profile);

    // Every rapid after a burn must switch the power off.
    let mut power: String = String::from("S0");
    for line in &lines {
        if let Some(word) = line.split(' ').find(|word| word.starts_with('S')) {
            power = String::from(word);
        }
        if line.starts_with("G0") {
            assert_eq!(power, "S0", "{line}");
        }
    }
    assert!(lines.contains(&String::from("G1 X25 Y35 S500 F1000")));
    assert_eq!(lines.last(), Some(&String::from("M2")));
}

#[test]
fn image_engraving_burns_only_dark_pixels_at_the_right_place() {
    // Left half black, right half white.
    let bitmap: image::DynamicImage =
        image::DynamicImage::ImageRgb8(image::RgbImage::from_fn(10, 10, |x, _y| {
            image::Rgb([if x < 5 { 0 } else { 255 }; 3])
        }));
    let mut picture: JobObject = object(Vec::new(), 40.0);
    picture.geometry = JobGeometry::Raster {
        data_url: crate::import::raster::encode_data_url(&bitmap).expect("png"),
    };
    let job: JobRequest = request(OperationMode::Image, vec![picture]);
    let path: Toolpath = build(&job).expect("job");
    let result: JobStats = stats(&path);

    assert!((result.min_x - 30.0).abs() < 1e-6);
    assert!((result.max_x - 40.0).abs() < 1.01);
    assert!(result.min_y >= 30.0 && result.max_y <= 50.0);
}

#[test]
fn mirrored_images_burn_the_other_half() {
    let bitmap: image::DynamicImage =
        image::DynamicImage::ImageRgb8(image::RgbImage::from_fn(10, 10, |x, _y| {
            image::Rgb([if x < 5 { 0 } else { 255 }; 3])
        }));
    let mut picture: JobObject = object(Vec::new(), 40.0);
    picture.mirror_x = true;
    picture.geometry = JobGeometry::Raster {
        data_url: crate::import::raster::encode_data_url(&bitmap).expect("png"),
    };
    let result: JobStats =
        stats(&build(&request(OperationMode::Image, vec![picture])).expect("job"));

    assert!(result.min_x > 38.9 && (result.max_x - 50.0).abs() < 1e-6);
}

#[test]
fn vertical_fill_covers_the_same_area_with_overscan_in_bounds() {
    let mut job: JobRequest = request(OperationMode::Fill, vec![object(vec![square(10.0)], 10.0)]);
    job.operations[0].scan_angle_deg = 90.0;
    job.operations[0].overscan_mm = 3.0;
    // The square touches the left edge and Y is clear, so this must still build.
    let path: Toolpath = build(&job).expect("job");

    assert!((stats(&path).burn_mm - 400.0).abs() < 1e-6);
    assert!(
        path.moves
            .iter()
            .any(|step| step.power == 0 && !step.rapid && step.y > 50.5)
    );
}

#[test]
fn overrides_burn_at_their_own_power_and_speed() {
    let mut weak: JobObject = object(vec![square(5.0)], 20.0);
    weak.settings_override = Some(Override {
        speed_mm_per_min: 600.0,
        power_percent: 10.0,
    });
    let job: JobRequest = request(
        OperationMode::Line,
        vec![weak, object(vec![square(5.0)], 60.0)],
    );
    let lines: Vec<String> = gcode::lines(&build(&job).expect("job"), &job.profile);

    assert!(
        lines
            .iter()
            .any(|l| l.contains("S100") && l.contains("F600"))
    );
    assert!(
        lines
            .iter()
            .any(|l| l.contains("S500") && l.contains("F1000"))
    );
}
