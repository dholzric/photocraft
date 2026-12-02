//! #17547: Smooth / Perceptual / Linear black → white on an 8-bit layer mask stores the
//! measured reference rows; Classic keeps today's; red → blue Smooth falls steadily.

use serde_json::{Value, json};

fn mask_row(colors: Value, method: &str, depth: u8) -> Vec<f32> {
    let mut s = crate::session();
    s.execute("file.new", json!({"width": 800, "height": 16, "mode": "rgb", "depth": depth, "background": "transparent"})).unwrap();
    s.execute("layer.layerMask.revealAll", json!({})).unwrap();
    let params = json!({
        "from": [100, 10], "to": [700, 10], "colors": colors,
        "method": method, "dither": false, "target": "mask"
    });
    s.execute("paint.gradient", params.clone()).unwrap();
    let st = s.active().unwrap();
    let surface = crate::channel_cmds::read_target_surface(&st.doc, st.active_layer, &params).unwrap();
    (0..21).map(|i| surface.pixel(100 + 30 * i, 10)[0] * 255.0).collect()
}

fn pixel_row(colors: Value, method: &str) -> Vec<[f32; 4]> {
    let mut s = crate::session();
    s.execute("file.new", json!({"width": 800, "height": 16, "mode": "rgb", "depth": 8, "background": "white"})).unwrap();
    let params = json!({
        "from": [100, 10], "to": [700, 10], "colors": colors,
        "method": method, "dither": false, "target": "pixels"
    });
    s.execute("paint.gradient", params).unwrap();
    let st = s.active().unwrap();
    let layer = st.doc.layer(st.active_layer.unwrap()).unwrap();
    let photocraft_doc::LayerContent::Raster(surface) = &layer.content else { panic!("pixel layer") };
    (0..21)
        .map(|i| {
            let p = surface.pixel(100 + 30 * i, 10);
            [p[0], p[1], p[2], p[3]]
        })
        .collect()
}

fn assert_within(got: &[f32], want: &[f32], label: &str) {
    assert_eq!(got.len(), want.len(), "{label} length");
    for (i, (g, w)) in got.iter().zip(want).enumerate() {
        assert!((g - w).abs() <= 2.0, "{label} i={i} x={}: got {g}, want {w}", 100 + 30 * i);
    }
}

#[test]
fn black_to_white_mask_methods_match_reference_levels() {
    let colors = json!(["#000000", "#ffffff"]);
    assert_within(
        &mask_row(colors.clone(), "smooth", 8),
        &[0.0, 0.0, 2.0, 7.0, 13.0, 20.0, 29.0, 40.0, 51.0, 64.0, 77.0, 91.0, 107.0, 124.0, 142.0, 162.0, 182.0, 202.0, 221.0, 240.0, 255.0],
        "smooth",
    );
    assert_within(
        &mask_row(colors.clone(), "perceptual", 8),
        &[0.0, 0.0, 1.0, 5.0, 10.0, 16.0, 25.0, 35.0, 47.0, 61.0, 77.0, 94.0, 113.0, 132.0, 152.0, 172.0, 192.0, 210.0, 227.0, 242.0, 255.0],
        "perceptual",
    );
    assert_within(
        &mask_row(colors.clone(), "linear", 8),
        &[0.0, 33.0, 52.0, 70.0, 86.0, 102.0, 117.0, 131.0, 145.0, 158.0, 171.0, 183.0, 194.0, 205.0, 215.0, 224.0, 232.0, 239.0, 245.0, 251.0, 255.0],
        "linear",
    );
    assert_within(
        &mask_row(colors, "classic", 8),
        &[0.0, 7.0, 16.0, 27.0, 39.0, 52.0, 66.0, 81.0, 96.0, 112.0, 128.0, 143.0, 159.0, 174.0, 189.0, 203.0, 216.0, 228.0, 239.0, 248.0, 255.0],
        "classic",
    );
}

#[test]
fn red_to_blue_smooth_mask_falls_steadily() {
    let row = mask_row(json!(["#ff0000", "#0000ff"]), "smooth", 8);
    assert_within(
        &row,
        &[76.0, 74.0, 72.0, 69.0, 66.0, 64.0, 61.0, 58.0, 55.0, 52.0, 50.0, 47.0, 45.0, 42.0, 40.0, 37.0, 35.0, 33.0, 31.0, 29.0, 28.0],
        "red→blue smooth",
    );
    assert!(row.windows(2).all(|w| w[0] >= w[1]), "must fall steadily: {row:?}");
}

#[test]
fn pixel_layers_and_deeper_masks_keep_todays_colour_bake() {
    let colors = json!(["#000000", "#ffffff"]);
    // Pixel gradients still follow the colour bake (Smooth midpoint near 98, not the mask's 77).
    let mid = &pixel_row(colors.clone(), "smooth")[10];
    assert!((mid[0] * 255.0 - 98.0).abs() <= 3.0, "pixel Smooth mid red {}", mid[0] * 255.0);
    let linear_mid = &pixel_row(colors.clone(), "linear")[10];
    assert!((linear_mid[0] * 255.0 - 187.0).abs() <= 3.0, "pixel Linear mid red {}", linear_mid[0] * 255.0);

    // 16- and 32-bit masks were not measured for these rows and keep today's colour→luma bake.
    let deep16 = mask_row(colors.clone(), "smooth", 16);
    let deep32 = mask_row(colors, "smooth", 32);
    assert!((deep16[10] - 98.0).abs() <= 3.0, "16-bit Smooth mid {}", deep16[10]);
    assert!((deep32[10] - 98.0).abs() <= 3.0, "32-bit Smooth mid {}", deep32[10]);
}
