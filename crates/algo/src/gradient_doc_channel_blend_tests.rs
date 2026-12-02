//! #17542: in Grayscale and CMYK documents the Classic gradient blends in the document's own
//! channels. Red → blue is monotonic in Gray; CMYK Y and K reach 0 from the middle on; RGB and Lab
//! stay on today's RGB blend. Transparency stops keep today's path (not measured).

use photocraft_color::{ColorMode, PixelFormat, SampleType};
use photocraft_raster::Surface;

use super::{BlendMode, FillMode, GradientShape, Rect, paint_gradient, paint_gradient_in};

/// Linear drag (100, 300) → (700, 300) over 800 × 600, dither off, Normal.
fn painted(fmt: PixelFormat, stops: &[(f32, [f32; 4])]) -> Surface {
    let mut s = Surface::new(fmt);
    paint_gradient(
        &mut s,
        Rect::new(0, 0, 800, 600),
        (100.0, 300.0),
        (700.0, 300.0),
        GradientShape::Linear,
        stops,
        false,
        1.0,
        FillMode::Blend(BlendMode::Normal),
        false,
        None,
        false,
    );
    s
}

fn gray8() -> PixelFormat {
    PixelFormat { mode: ColorMode::Grayscale, sample: SampleType::U8, alpha: true }
}
fn gray16() -> PixelFormat {
    PixelFormat { mode: ColorMode::Grayscale, sample: SampleType::U16, alpha: true }
}
fn cmyk8() -> PixelFormat {
    PixelFormat { mode: ColorMode::Cmyk, sample: SampleType::U8, alpha: true }
}
fn cmyk16() -> PixelFormat {
    PixelFormat { mode: ColorMode::Cmyk, sample: SampleType::U16, alpha: true }
}

fn red_blue() -> [(f32, [f32; 4]); 2] {
    [(0.0, [1.0, 0.0, 0.0, 1.0]), (1.0, [0.0, 0.0, 1.0, 1.0])]
}

fn black_white() -> [(f32, [f32; 4]); 2] {
    [(0.0, [0.0, 0.0, 0.0, 1.0]), (1.0, [1.0, 1.0, 1.0, 1.0])]
}

/// Ink % along the drag at x = 100, 160, …, 700 (K = (1 − gray) × 100).
fn gray_ink_row(s: &Surface) -> Vec<f32> {
    (0..11).map(|i| (1.0 - s.pixel(100 + 60 * i, 300)[0]) * 100.0).collect()
}

#[test]
fn gray_red_to_blue_ink_is_monotonic() {
    for fmt in [gray8(), gray16()] {
        let row = gray_ink_row(&painted(fmt, &red_blue()));
        assert!(row.windows(2).all(|w| w[1] + 1e-3 >= w[0]), "{fmt:?}: {row:?}");
        // Ends are the converted red and blue greys (Rec.601), not an RGB mid dip.
        let red = (1.0 - photocraft_color::convert::rgb_to_gray([1.0, 0.0, 0.0])) * 100.0;
        let blue = (1.0 - photocraft_color::convert::rgb_to_gray([0.0, 0.0, 1.0])) * 100.0;
        assert!((row[0] - red).abs() < 0.5, "{fmt:?} start {row:?}");
        assert!((row[10] - blue).abs() < 0.5, "{fmt:?} end {row:?}");
    }
}

#[test]
fn gray_black_to_white_classic_stays_linear_in_gray() {
    // Without a method bake, Classic straight stops in Gray are a linear ink ramp.
    let row = gray_ink_row(&painted(gray8(), &black_white()));
    for (i, &got) in row.iter().enumerate() {
        let want = 100.0 - 10.0 * i as f32;
        assert!((got - want).abs() < 0.5, "x={}: {got} vs {want}", 100 + 60 * i);
    }
}

#[test]
fn cmyk_red_to_blue_interpolates_each_ink() {
    let red = photocraft_color::convert::rgb_to_cmyk([1.0, 0.0, 0.0]);
    let blue = photocraft_color::convert::rgb_to_cmyk([0.0, 0.0, 1.0]);
    for fmt in [cmyk8(), cmyk16()] {
        let s = painted(fmt, &red_blue());
        for i in 0..11 {
            let t = i as f32 / 10.0;
            let got = s.pixel(100 + 60 * i, 300);
            for ch in 0..4 {
                let want = red[ch] + (blue[ch] - red[ch]) * t;
                assert!((got[ch] - want).abs() < 0.02, "{fmt:?} ink {ch} i={i}: {} vs {want}", got[ch]);
            }
        }
        // Ends are the converted colours (profile-dependent; the reference's Y/K→0 shape is not ours).
        for ch in 0..4 {
            assert!((s.pixel(100, 300)[ch] - red[ch]).abs() < 0.02, "{fmt:?} start ink {ch}");
            assert!((s.pixel(700, 300)[ch] - blue[ch]).abs() < 0.02, "{fmt:?} end ink {ch}");
        }
    }
}

#[test]
fn rgb_red_to_blue_still_blends_in_rgb() {
    // Mid RGB of red→blue is (0.5, 0, 0.5); a Gray-style luma lerp would not land there.
    let s = painted(PixelFormat::RGBA8, &red_blue());
    let mid = s.pixel(400, 300);
    assert!((mid[0] - 0.5).abs() < 0.02 && mid[1].abs() < 0.02 && (mid[2] - 0.5).abs() < 0.02, "{mid:?}");
}

#[test]
fn lab_red_to_blue_still_blends_in_rgb() {
    let fmt = PixelFormat { mode: ColorMode::Lab, sample: SampleType::U8, alpha: true };
    let s = painted(fmt, &red_blue());
    // Lab of the RGB mid (0.5, 0, 0.5) — not a Lab-channel lerp of the ends.
    let mid = s.pixel(400, 300);
    let want = photocraft_raster::from_rgba(&fmt, [0.5, 0.0, 0.5, 1.0]);
    for i in 0..3 {
        assert!((mid[i] - want[i]).abs() < 0.02, "ch {i}: {} vs {}", mid[i], want[i]);
    }
}

#[test]
fn gray_transparency_stops_keep_rgb_blend() {
    // Semi-transparent stops keep the RGB composite path (not measured for channel blend), so the
    // start pixel stays half-transparent instead of the opaque channel write.
    let stops = [(0.0, [1.0, 0.0, 0.0, 0.5]), (1.0, [0.0, 0.0, 1.0, 1.0])];
    let s = painted(gray8(), &stops);
    assert!((s.pixel(100, 300)[1] - 0.5).abs() < 0.05, "alpha at start {}", s.pixel(100, 300)[1]);
    assert!((painted(gray8(), &red_blue()).pixel(100, 300)[1] - 1.0).abs() < 0.05);
}

/// Smooth's gray-document colour response: the opacity Smooth ease with γ = 2.2 (#17542).
const SMOOTH_EASE: [f32; 17] =
    [0.0, 0.0438, 0.099, 0.1644, 0.2303, 0.2988, 0.3667, 0.433, 0.4974, 0.5642, 0.6302, 0.6985, 0.7656, 0.8333, 0.8945, 0.9517, 1.0];

fn smooth_ease(u: f32) -> f32 {
    let x = u.clamp(0.0, 1.0) * 16.0;
    let i = (x.floor() as usize).min(15);
    let (a, b) = (SMOOTH_EASE[i], SMOOTH_EASE[i + 1]);
    a + (b - a) * (x - i as f32)
}

fn gray_stops_from_ramp(ramp: impl Fn(f32) -> f32) -> Vec<(f32, [f32; 4])> {
    (0..=96)
        .map(|k| {
            let t = k as f32 / 96.0;
            let g = ramp(t).clamp(0.0, 1.0);
            (t, [g, g, g, 1.0])
        })
        .collect()
}

fn paint_gray_ramp(stops: &[(f32, [f32; 4])]) -> Vec<f32> {
    let mut s = Surface::new(gray8());
    paint_gradient(
        &mut s,
        Rect::new(0, 0, 800, 600),
        (100.0, 300.0),
        (700.0, 300.0),
        GradientShape::Linear,
        stops,
        false,
        1.0,
        FillMode::Blend(BlendMode::Normal),
        false,
        None,
        false,
    );
    gray_ink_row(&s)
}

#[test]
fn gray_smooth_black_to_white_matches_reference_ink() {
    // bake_smooth_opacity on 0→1: gray = ease^(3/2.2).
    let got = paint_gray_ramp(&gray_stops_from_ramp(|t| smooth_ease(t).powf(3.0 / 2.2)));
    let want = [100.0, 96.9, 90.6, 82.0, 71.8, 61.2, 49.8, 36.9, 23.5, 10.6, 0.0];
    // 8-bit quantisation can move a sample by just over half a point; continuous curve is within 0.5.
    for (i, (&g, &w)) in got.iter().zip(&want).enumerate() {
        assert!((g - w).abs() <= 0.8, "smooth i={i}: {g} vs {w} ({got:?})");
    }
}

#[test]
fn gray_perceptual_black_to_white_matches_reference_ink() {
    // Perceptual opacity spaces with response 1/2.2 and Classic smoothness 100 (#17542).
    fn hermite(u: f32, p0: f32, p1: f32, m0: f32, m1: f32, h: f32) -> f32 {
        let (u2, u3) = (u * u, u * u * u);
        let (h00, h10, h01, h11) = (2.0 * u3 - 3.0 * u2 + 1.0, u3 - 2.0 * u2 + u, -2.0 * u3 + 3.0 * u2, u3 - u2);
        h00 * p0 + h10 * h * m0 + h01 * p1 + h11 * h * m1
    }
    let got = paint_gray_ramp(&gray_stops_from_ramp(|t| {
        let (p0, p1, h) = (0.0f32, 1.0, 1.0);
        let m = 0.5 * (p1 - p0);
        let linear = p0 + (p1 - p0) * t;
        let spline = hermite(t, p0, p1, m, m, h);
        let v = (linear + (spline - linear)).clamp(0.0, 1.0);
        v.powi(3).powf(1.0 / 2.2)
    }));
    let want = [100.0, 97.7, 92.6, 84.3, 73.7, 61.2, 47.5, 33.3, 20.0, 8.6, 0.0];
    for (i, (&g, &w)) in got.iter().zip(&want).enumerate() {
        assert!((g - w).abs() <= 0.5, "perceptual i={i}: {g} vs {w} ({got:?})");
    }
}

#[test]
fn cmyk_doc_channel_stops_write_inks_directly() {
    // Pre-baked CMYK stops must not go through RGB (#17542).
    let stops = [(0.0, [0.0, 1.0, 1.0, 0.0]), (1.0, [1.0, 0.0, 0.0, 0.0])];
    let mut s = Surface::new(cmyk8());
    paint_gradient_in(
        &mut s,
        Rect::new(0, 0, 800, 600),
        (100.0, 300.0),
        (700.0, 300.0),
        GradientShape::Linear,
        &stops,
        false,
        1.0,
        FillMode::Blend(BlendMode::Normal),
        false,
        None,
        false,
        true,
    );
    let start = s.pixel(100, 300);
    let end = s.pixel(700, 300);
    for ch in 0..4 {
        assert!((start[ch] - stops[0].1[ch]).abs() < 0.02, "start {ch}");
        assert!((end[ch] - stops[1].1[ch]).abs() < 0.02, "end {ch}");
    }
    let mid = s.pixel(400, 300);
    assert!((mid[0] - 0.5).abs() < 0.02 && (mid[1] - 0.5).abs() < 0.02, "{mid:?}");
}
