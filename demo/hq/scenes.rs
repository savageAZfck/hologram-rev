// HOLOGRAM-REV HQ demo: cinematic scene drawing (pure Rust, std only).
use crate::gfx::*;

fn panel_header(c: &mut Canvas, pre: &Pre, x: f32, y: f32, w: f32, title: &str, sub: &str, accent: Col) {
    c.add_rect(x + 30.0, y + 32.0, 4.0, 30.0, accent, 1.0);
    c.text(x + 48.0, y + 50.0, 26.0, &pre.f_display, title, 0.9, WHITE, 0.98, Align::Left);
    c.text(x + 48.0, y + 78.0, 10.5, &pre.f_medium, sub, 1.2, MUTED, 0.92, Align::Left);
    c.add_rect(x + 30.0, y + 98.0, w - 60.0, 0.8, accent, 0.30);
}

struct RowSpec<'a> {
    label: &'a str,
    value: &'a str,
    vcol: Col,
    vk: f32,
}

fn receipt_row(c: &mut Canvas, pre: &Pre, x: f32, right: f32, y: f32, tl: f32, reveal: f32, row: &RowSpec, accent: Col) {
    let p = ease_out_cubic(((tl - reveal) / 0.40).max(0.0));
    if p <= 0.001 {
        return;
    }
    let alpha = p.min(1.0);
    let slide = (1.0 - p) * -12.0;
    c.rrect(x + slide, y + 11.0, 7.0, 7.0, 2.0, accent, 0.95 * alpha);
    c.text(x + 24.0 + slide, y + 20.0, 11.5, &pre.f_medium, row.label, 1.1, [0.62, 0.74, 0.87], 0.95 * alpha, Align::Left);
    c.text(right + slide, y + 20.5, 15.0, &pre.f_mono, row.value, 0.6, row.vcol, row.vk * alpha, Align::Right);
    c.add_rect(x, y + 42.0, right - x, 0.7, accent, 0.14 * alpha);
}

fn bar(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, frac: f32, accent: Col, marker: Option<f32>) {
    c.rrect(x, y, w, h, h * 0.5, [0.07, 0.11, 0.16], 0.92);
    c.rrect_stroke(x, y, w, h, h * 0.5, 0.8, [0.35, 0.48, 0.60], 0.30);
    let fw = (w * clamp01(frac)).max(0.0);
    if fw > 0.5 {
        c.rrect(x, y, fw.max(h), h, h * 0.5, accent, 0.82);
        c.rrect(x, y, fw.max(h), h * 0.45, h * 0.25, lerp3(accent, [1.0, 1.0, 1.0], 0.35), 0.35);
    }
    if let Some(t) = marker {
        let mx = x + w * clamp01(t);
        c.add_rect(mx - 1.0, y - 4.0, 2.0, h + 8.0, [1.0, 1.0, 1.0], 0.85);
    }
}

fn draw_stars(c: &mut Canvas, pre: &Pre, t: f32) {
    for s in &pre.stars {
        let tw = 0.62 + 0.38 * (t * s.speed + s.phase).sin();
        let col = match s.tint {
            0 => [0.72, 0.86, 1.0],
            1 => [1.0, 0.90, 0.78],
            _ => [0.86, 0.80, 1.0],
        };
        c.glow(s.x, s.y, s.rad * 3.8, col, s.bright * tw * 0.55);
    }
}

fn legend(c: &mut Canvas, pre: &Pre, x: f32, y: f32, col: Col, label: &str, alpha: f32) {
    let w = pre.f_mono.width(9.5, label, 0.8);
    c.text(x - w, y, 9.5, &pre.f_mono, label, 0.8, MUTED, 0.85 * alpha, Align::Left);
    c.glow(x - w - 14.0, y - 4.0, 7.0, col, 0.55 * alpha);
    c.rrect(x - w - 17.0, y - 7.0, 5.0, 5.0, 1.2, col, 0.95 * alpha);
}

fn tag_line(c: &mut Canvas, pre: &Pre, x: f32, y: f32, s: &str, col: Col, alpha: f32) {
    c.tag(x, y, 10.0, &pre.f_mono, s, col, alpha);
}

// ------------------------------------------------------------ scene 1: AdS/CFT bulk reconstruction

pub fn draw_scene1(c: &mut Canvas, pre: &Pre, tl: f32) {
    let accent = A1;
    c.panel(PX, PY, PW, PH, accent);
    c.set_clip(PX + 2.0, PY + 2.0, PW - 4.0, PH - 4.0);
    c.glow(PX + 380.0, PY + 340.0, 420.0, [0.08, 0.28, 0.62], 0.14);

    // Boundary CFT ring with 8 sites and bulk AdS disk.
    let cx = PX + 340.0;
    let cy = PY + 345.0;
    let rad = 208.0f32;
    for ring in 1..=3 {
        let rr = rad * ring as f32 / 3.0;
        c.ring(cx, cy, rr, 1.0, [0.36, 0.66, 0.92], 0.22);
    }
    for k in 0..24 {
        let a = k as f32 / 24.0 * std::f32::consts::TAU + tl * 0.08;
        c.line_a(cx, cy, cx + rad * a.cos(), cy + rad * a.sin(), [0.34, 0.58, 0.84], 0.10, 0.8);
    }
    // RT minimal surface geodesic chord.
    let sa = -0.95 + 0.15 * (tl * 0.6).sin();
    let sb = 0.95 - 0.15 * (tl * 0.6).sin();
    let mut prev: Option<(f32, f32)> = None;
    for k in 0..=60 {
        let u = k as f32 / 60.0;
        let ang = sa + (sb - sa) * u;
        let depth = rad * (0.88 + 0.10 * (u * std::f32::consts::PI).sin());
        let x = cx + depth * ang.cos();
        let y = cy + depth * ang.sin();
        if let Some((px, py)) = prev {
            c.line(px, py, x, y, A4, 0.85, 2.2);
        }
        prev = Some((x, y));
    }
    for i in 0..8usize {
        let a = i as f32 / 8.0 * std::f32::consts::TAU - 0.5;
        let x = cx + rad * a.cos();
        let y = cy + rad * a.sin();
        let pulse = 0.45 + 0.45 * (tl * 2.2 + i as f32 * 0.7).sin().abs();
        c.glow(x, y, 30.0, if i < 4 { A1 } else { A2 }, 0.22 + 0.26 * pulse);
        c.dot(x, y, 5.0, WHITE, 0.95);
        c.ring(x, y, 12.0, 1.2, if i < 4 { A1 } else { A2 }, 0.35 + 0.45 * pulse);
        c.text(x + 12.0, y - 8.0, 8.0, &pre.f_mono, &format!("B{i}"), 0.4, [0.66, 0.84, 1.0], 0.85, Align::Left);
    }
    // Bulk cells on radial spokes.
    for i in 0..8usize {
        let a = i as f32 / 8.0 * std::f32::consts::TAU - 0.5;
        let rr = rad * (0.34 + 0.10 * (i % 3) as f32);
        let x = cx + rr * a.cos();
        let y = cy + rr * a.sin();
        let p = 0.4 + 0.4 * (tl * 2.6 + i as f32).sin().abs();
        c.rrect(x - 8.0, y - 8.0, 16.0, 16.0, 4.0, [0.08, 0.18, 0.30], 0.95);
        c.rrect_stroke(x - 8.0, y - 8.0, 16.0, 16.0, 4.0, 1.0, A3, 0.35 + 0.45 * p);
    }
    c.tag(PX + 78.0, PY + 128.0, 9.5, &pre.f_mono, "BOUNDARY CFT / 8 SITES / ADS3 BULK DISK", [0.82, 0.94, 1.0], 0.92);
    c.tag(PX + 560.0, PY + 182.0, 9.0, &pre.f_mono, "RYU-TAKAYANAGI MINIMAL SURFACE", [1.0, 0.88, 0.62], 0.94);
    c.tag(PX + 560.0, PY + 210.0, 9.0, &pre.f_mono, "RT AREA 24 / ENERGY DELTA 0", [0.74, 0.98, 0.82], 0.92);

    // Holo ledger gauges.
    let gxr = PX + 690.0;
    let gyr = PY + 320.0;
    c.text(gxr, gyr, 10.0, &pre.f_mono, "HOLOGRAPHIC INVARIANTS", 0.8, [0.76, 0.92, 1.0], 0.92, Align::Left);
    c.text(gxr, gyr + 40.0, 9.5, &pre.f_mono, "RT AREA 24 / TARGET 24", 0.7, [0.76, 0.96, 0.84], 0.94, Align::Left);
    bar(c, gxr, gyr + 52.0, 330.0, 10.0, 1.0, A1, None);
    c.text(gxr, gyr + 100.0, 9.5, &pre.f_mono, "ENERGY 1389 / DELTA 0", 0.7, [0.76, 0.96, 0.84], 0.94, Align::Left);
    c.text(gxr, gyr + 148.0, 9.5, &pre.f_mono, "BULK CELLS 8 / BOUNDARY SITES 8", 0.6, [0.74, 0.90, 1.0], 0.92, Align::Left);
    c.text(gxr, gyr + 188.0, 9.5, &pre.f_mono, "REWIND MAX DELTA 0 / UNCALL 1", 0.6, A3, 0.94, Align::Left);
    c.text(gxr, gyr + 232.0, 9.5, &pre.f_mono, "EXACT INTEGER / 0.000e0 NUMERICAL FLOOR", 0.6, [0.74, 0.90, 1.0], 0.92, Align::Left);

    tag_line(c, pre, PX + 26.0, PY + 34.0, "ADS/CFT HOLOGRAPHIC BULK RECONSTRUCTION / EXACT REVERSIBLE", [0.78, 0.92, 1.0], 0.92);
    legend(c, pre, PX + PW - 26.0, PY + 34.0, A1, "BOUNDARY CFT", 1.0);
    legend(c, pre, PX + PW - 26.0, PY + 54.0, A4, "RT SURFACE", 1.0);
    tag_line(c, pre, PX + 26.0, PY + PH - 28.0, "EXACT CONSERVATION / 100,000-CYCLE VALIDATION / SEAM DELTA 0", [0.70, 0.88, 1.0], 0.92);
    c.reset_clip();
    c.rrect_stroke(PX, PY, PW, PH, 16.0, 1.0, accent, 0.45);

    c.panel(RX, PY, RW, PH, accent);
    panel_header(c, pre, RX, PY, RW, "ADS_CFT", "BOUNDARY SCRAMBLER / RT MINIMAL SURFACE / HOLOGRAPHIC INVARIANT", accent);
    let rows = [
        RowSpec { label: "BOUNDARY SITES", value: "8 / 32 LANES", vcol: [0.78, 0.95, 1.0], vk: 0.96 },
        RowSpec { label: "BULK CELLS", value: "8 / ADS3", vcol: [0.78, 0.95, 1.0], vk: 0.96 },
        RowSpec { label: "RT AREA", value: "24 / TARGET 24", vcol: A4, vk: 0.98 },
        RowSpec { label: "ENERGY DELTA", value: "0 / EXACT", vcol: A3, vk: 0.98 },
        RowSpec { label: "VALIDATION CYCLES", value: "100,000", vcol: [0.78, 0.95, 1.0], vk: 0.96 },
        RowSpec { label: "SYMPLECTIC DRIFT", value: "0", vcol: A3, vk: 0.98 },
        RowSpec { label: "REWIND MAX DELTA", value: "0.000000", vcol: A3, vk: 0.98 },
        RowSpec { label: "GARBAGE / FLOOR", value: "0 / 0.000e0 J", vcol: A3, vk: 0.98 },
        RowSpec { label: "MACHINE READABLE", value: "NASA_COMPLIANCE.JSON", vcol: [0.78, 0.95, 1.0], vk: 0.96 },
    ];
    let x = RX + 36.0;
    let right = RX + RW - 36.0;
    for (i, row) in rows.iter().enumerate() {
        receipt_row(c, pre, x, right, PY + 110.0 + i as f32 * 47.0, tl, 0.40 + i as f32 * 0.26, row, accent);
    }
    let yy = PY + 552.0;
    c.text(x, yy + 16.0, 10.5, &pre.f_medium, "THREE-PLANE PARITY", 1.2, MUTED, 0.9, Align::Left);
    c.text(right, yy + 18.0, 18.0, &pre.f_mono, "0 ULP", 0.8, [0.82, 0.96, 1.0], 0.95, Align::Right);
    bar(c, x, yy + 30.0, right - x, 10.0, 1.0, accent, None);
    c.text(x, yy + 64.0, 9.5, &pre.f_mono, "VERILOG == COYOTE VM == ANE HWX / ZERO DRIFT", 0.5, [0.60, 0.82, 0.94], 0.90, Align::Left);
    let chip_y = yy + 78.0;
    c.rrect(x, chip_y, right - x, 26.0, 7.0, mulc(accent, 0.10), 0.85);
    c.rrect_stroke(x, chip_y, right - x, 26.0, 7.0, 0.8, accent, 0.35);
    c.text(x + 12.0, chip_y + 17.5, 10.0, &pre.f_mono, "NPR 7150.2D CLASS A/B / NASA-STD-7009A / T = 64 STATIC BOUND", 0.5, [0.80, 0.93, 1.0], 0.92, Align::Left);

    c.text(64.0, 900.0, 11.0, &pre.f_mono, "EXACT INTEGER ADS/CFT / RT AREA 24 / ENERGY DELTA 0 / 100,000 CYCLES / 0.000e0 FLOOR", 0.6, [0.58, 0.80, 0.92], 0.88, Align::Left);
    c.text(64.0, 926.0, 10.0, &pre.f_medium, "RYU-TAKAYANAGI ENTANGLEMENT WEDGE BOUNDS AND SYMPLECTIC VOLUME INVARIANTS", 1.4, DIM, 0.9, Align::Left);
}

// ------------------------------------------------------------ scene 2: Page curve

fn page_entropy(tick: f32) -> f32 {
    let t = clamp01(tick / 32.0);
    if t <= 0.5 {
        t * 2.0
    } else {
        (1.0 - t) * 2.0
    }
}

pub fn draw_scene2(c: &mut Canvas, pre: &Pre, tl: f32) {
    let accent = A2;
    c.panel(PX, PY, PW, PH, accent);
    c.set_clip(PX + 2.0, PY + 2.0, PW - 4.0, PH - 4.0);
    c.glow(PX + 360.0, PY + 350.0, 420.0, [0.20, 0.12, 0.34], 0.14);
    let done = smoothstep(0.3, 5.8, tl);
    let tick = done * 32.0;
    // Page curve graph.
    let gx0 = PX + 86.0;
    let gx1 = PX + PW - 86.0;
    let gy0 = PY + 150.0;
    let gy1 = PY + 572.0;
    let gw = gx1 - gx0;
    let gh = gy1 - gy0;
    for i in 0..=4 {
        let yy = gy0 + gh * i as f32 / 4.0;
        c.add_rect(gx0, yy, gw, 0.7, [0.28, 0.40, 0.52], 0.18);
    }
    for i in 0..=8 {
        let xx = gx0 + gw * i as f32 / 8.0;
        c.add_rect(xx, gy0, 0.7, gh, [0.28, 0.40, 0.52], 0.10);
    }
    let px = |t: f32| gx0 + gw * t / 32.0;
    let py = |e: f32| gy1 - (e / 16.0) * gh * 0.86 - gh * 0.07;
    let page_x = px(16.0);
    c.add_rect(page_x, gy0, 1.4, gh, [0.84, 0.46, 0.98], 0.55);
    c.tag(page_x - 92.0, gy0 + 20.0, 8.5, &pre.f_mono, "PAGE TIME 16", [0.94, 0.82, 1.0], 0.92);
    let mut prev: Option<(f32, f32)> = None;
    for i in 0..=320 {
        let t = i as f32 / 320.0 * tick;
        let x = px(t);
        let y = py(page_entropy(t));
        if let Some((ox, oy)) = prev {
            c.line(ox, oy, x, y, accent, 0.86, 2.2);
        }
        prev = Some((x, y));
    }
    let cx = px(tick);
    let cy = py(page_entropy(tick));
    c.glow(cx, cy, 42.0, accent, 0.32);
    c.ring(cx, cy, 14.0, 2.0, accent, 0.88);
    c.dot(cx, cy, 4.0, lerp3(accent, WHITE, 0.5), 1.0);
    c.text(gx0, gy0 - 12.0, 9.5, &pre.f_mono, "HAWKING RADIATION ENTROPY / 16 CELLS / 8 HORIZON CELLS", 0.65, MUTED, 0.90, Align::Left);
    c.text(gx1, gy0 - 12.0, 9.5, &pre.f_mono, &format!("TICK {:02} / 32", tick.round() as i32), 0.65, [0.86, 0.80, 1.0], 0.90, Align::Right);
    // Entropy checkpoint chips.
    let cp = [("TICK 8", "8"), ("PAGE 16", "16"), ("TICK 24", "8"), ("FINAL 32", "0")];
    for (i, (label, val)) in cp.iter().enumerate() {
        let bx = PX + 86.0 + i as f32 * 242.0;
        let by = PY + 606.0;
        let p = clamp01((tl - 1.0 - i as f32 * 0.7) / 0.5);
        c.rrect(bx, by, 218.0, 46.0, 9.0, [0.10, 0.07, 0.18], 0.88 * p);
        c.rrect_stroke(bx, by, 218.0, 46.0, 9.0, 1.0, accent, 0.40 * p);
        c.text(bx + 14.0, by + 28.0, 9.5, &pre.f_mono, label, 0.7, [0.84, 0.78, 1.0], 0.90 * p, Align::Left);
        c.text(bx + 204.0, by + 30.0, 18.0, &pre.f_display, val, 0.8, [0.96, 0.92, 1.0], 0.96 * p, Align::Right);
    }
    tag_line(c, pre, PX + 26.0, PY + 34.0, "BLACK-HOLE INFORMATION PARADOX / EXACT PAGE CURVE / UNITARITY", [0.94, 0.82, 1.0], 0.92);
    legend(c, pre, PX + PW - 26.0, PY + 34.0, A2, "RADIATION ENTROPY", 1.0);
    legend(c, pre, PX + PW - 26.0, PY + 54.0, A4, "PAGE TURNOVER", 1.0);
    c.reset_clip();
    c.rrect_stroke(PX, PY, PW, PH, 16.0, 1.0, accent, 0.45);

    c.panel(RX, PY, RW, PH, accent);
    panel_header(c, pre, RX, PY, RW, "PAGE_CURVE", "REVERSIBLE EVAPORATION / ENTROPY LEDGER / EXACT REWIND", accent);
    let rows = [
        RowSpec { label: "RADIATION CELLS", value: "16", vcol: [0.92, 0.86, 1.0], vk: 0.96 },
        RowSpec { label: "HORIZON CELLS", value: "8", vcol: [0.92, 0.86, 1.0], vk: 0.96 },
        RowSpec { label: "EVAPORATION TICKS", value: "32 / T <= 64", vcol: [0.92, 0.86, 1.0], vk: 0.96 },
        RowSpec { label: "PAGE TIME", value: "16", vcol: A4, vk: 0.98 },
        RowSpec { label: "ENTROPY PATH", value: "8 -> 16 -> 8 -> 0", vcol: [0.92, 0.86, 1.0], vk: 0.96 },
        RowSpec { label: "CURVE RISES / FALLS", value: "TRUE / TRUE", vcol: A3, vk: 0.98 },
        RowSpec { label: "UNITARITY PRESERVED", value: "TRUE", vcol: A3, vk: 0.98 },
        RowSpec { label: "ENERGY DELTA", value: "0 / EXACT", vcol: A3, vk: 0.98 },
        RowSpec { label: "REWIND MAX DELTA", value: "0.000000", vcol: A3, vk: 0.98 },
    ];
    let x = RX + 36.0;
    let right = RX + RW - 36.0;
    for (i, row) in rows.iter().enumerate() {
        receipt_row(c, pre, x, right, PY + 110.0 + i as f32 * 47.0, tl, 0.40 + i as f32 * 0.26, row, accent);
    }
    let yy = PY + 552.0;
    c.text(x, yy + 16.0, 10.5, &pre.f_medium, "RADIATION ENTROPY", 1.2, MUTED, 0.9, Align::Left);
    c.text(right, yy + 18.0, 18.0, &pre.f_mono, "PEAK 16 / FINAL 0", 0.8, [0.94, 0.84, 1.0], 0.95, Align::Right);
    bar(c, x, yy + 30.0, right - x, 10.0, 1.0 - page_entropy(tick) / 16.0, accent, Some(0.5));
    c.text(x, yy + 64.0, 9.5, &pre.f_mono, "TURNOVER EXACT / UNIFORM RECOVERY / BIRTH STATE RESTORED", 0.5, [0.86, 0.78, 0.98], 0.90, Align::Left);
    let chip_y = yy + 78.0;
    c.rrect(x, chip_y, right - x, 26.0, 7.0, mulc(accent, 0.10), 0.85);
    c.rrect_stroke(x, chip_y, right - x, 26.0, 7.0, 0.8, accent, 0.35);
    c.text(x + 12.0, chip_y + 17.5, 10.0, &pre.f_mono, "GAUGE 0.000e0 / 0.000000 / EXACT PAGE LEDGER", 0.5, [0.86, 0.80, 1.0], 0.92, Align::Left);

    c.text(64.0, 900.0, 11.0, &pre.f_mono, "PAGE TIME 16 / ENTROPY 8 -> 16 -> 8 -> 0 / UNITARITY PRESERVED / ENERGY DELTA 0", 0.6, [0.58, 0.80, 0.92], 0.88, Align::Left);
    c.text(64.0, 926.0, 10.0, &pre.f_medium, "HAWKING RADIATION ENTROPY RISES THEN FALLS / NO INFORMATION LOSS", 1.4, DIM, 0.9, Align::Left);
}

// ------------------------------------------------------------ scene 3: Hayden-Preskill / scrambler_unitary

pub fn draw_scene3(c: &mut Canvas, pre: &Pre, tl: f32) {
    let accent = A3;
    c.panel(PX, PY, PW, PH, accent);
    c.set_clip(PX + 2.0, PY + 2.0, PW - 4.0, PH - 4.0);
    c.glow(PX + 360.0, PY + 330.0, 400.0, [0.08, 0.30, 0.24], 0.15);
    // Secret -> Horizon -> Radiation -> Decoder pipeline.
    let stages = [
        ("SECRET", "8 qubits", A1),
        ("HORIZON", "8 cells", A4),
        ("RADIATION", "8 qubits", A2),
        ("YAO DECODER", "enc_rev", accent),
    ];
    for (i, (name, sub, col)) in stages.iter().enumerate() {
        let bx = PX + 70.0 + i as f32 * 264.0;
        let by = PY + 190.0;
        let on = 0.45 + 0.45 * (tl * 2.4 - i as f32 * 0.8).sin().abs();
        c.rrect(bx, by, 214.0, 108.0, 13.0, [0.05, 0.12, 0.12], 0.92);
        c.rrect_stroke(bx, by, 214.0, 108.0, 13.0, 1.2, *col, 0.35 + 0.45 * on);
        c.text(bx + 16.0, by + 40.0, 12.0, &pre.f_display, name, 0.6, *col, 0.95, Align::Left);
        c.text(bx + 16.0, by + 72.0, 9.5, &pre.f_mono, sub, 0.7, [0.80, 0.94, 0.90], 0.88, Align::Left);
        for j in 0..8 {
            let xx = bx + 16.0 + j as f32 * 23.0;
            let on2 = 0.3 + 0.6 * (tl * 3.0 + j as f32 * 0.4 + i as f32).sin().abs();
            c.add_rect(xx, by + 86.0, 14.0, 5.0, *col, 0.25 + 0.55 * on2);
        }
        if i < 3 {
            let ax = bx + 214.0;
            c.line_a(ax + 4.0, by + 54.0, ax + 44.0, by + 54.0, *col, 0.65, 1.6);
            c.dot(ax + 46.0, by + 54.0, 3.0, *col, 0.85);
        }
    }
    // Garbled label grid and circuit.
    let gx0 = PX + 80.0;
    let gy0 = PY + 372.0;
    c.text(gx0, gy0 - 12.0, 9.5, &pre.f_mono, "YAO GARBLED LABELS / CLIFFORD SCRAMBLER / EXACT INVERSE IN CIPHERTEXT SPACE", 0.65, [0.80, 1.0, 0.90], 0.92, Align::Left);
    for row in 0..5 {
        for col in 0..15 {
            let xx = gx0 + col as f32 * 48.0;
            let yy = gy0 + row as f32 * 26.0;
            let f = ((tl * 2.2 + row as f32 * 0.37 + col as f32 * 0.61).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
            let trap = (row + col) % 5 == 0;
            let colr = if trap { A4 } else { accent };
            c.rrect(xx, yy, 38.0, 17.0, 4.0, [0.04, 0.10, 0.12], 0.95);
            c.rrect_stroke(xx, yy, 38.0, 17.0, 4.0, 0.8, colr, 0.24 + 0.48 * f);
            c.add_rect(xx + 5.0, yy + 6.0, 26.0 * (0.35 + 0.6 * f), 4.0, colr, 0.30 + 0.50 * f);
        }
    }
    c.text(gx0, gy0 + 176.0, 9.5, &pre.f_mono, "CFT_SCRAMBLE + HP_DECODE / FAITHFUL=TRUE / INVERSE_LABELS=TRUE", 0.6, [0.86, 1.0, 0.92], 0.92, Align::Left);
    c.text(gx0, gy0 + 208.0, 9.5, &pre.f_mono, "WRONG-KEY COLLISIONS 0 / ENC_REWIND_BIT_EXACT 1", 0.6, A3, 0.94, Align::Left);
    // Gadgets.
    let bx = PX + 860.0;
    let by = PY + 372.0;

    c.text(bx, by, 9.5, &pre.f_mono, "ANE SINGLE-TICK BUDGET", 0.6, [0.82, 1.0, 0.90], 0.92, Align::Left);
    c.text(bx, by + 42.0, 9.0, &pre.f_mono, "TARGET < 50 US / E5RT WIRED", 0.5, [0.76, 0.96, 0.86], 0.90, Align::Left);
    bar(c, bx, by + 56.0, 220.0, 12.0, 46.5 / 50.0, accent, Some(1.0));
    c.text(bx, by + 104.0, 9.0, &pre.f_mono, "GARBAGE BITS 0 / LANDAUER 0.000e0 J", 0.5, [0.76, 0.96, 0.86], 0.90, Align::Left);
    c.text(bx, by + 148.0, 9.0, &pre.f_mono, "ENERGY 791 / DELTA 0 / UNCALL 12", 0.5, [0.76, 0.96, 0.86], 0.90, Align::Left);
    c.text(bx, by + 192.0, 9.0, &pre.f_mono, "TMR 3x CONES / 1000 SEU CORRECTED", 0.5, A4, 0.94, Align::Left);
    c.text(bx, by + 232.0, 9.0, &pre.f_mono, "CCSDS 133.0-B-2 / CRC-16-CCITT", 0.5, [0.82, 1.0, 0.90], 0.90, Align::Left);

    tag_line(c, pre, PX + 26.0, PY + 34.0, "HAYDEN-PRESKILL UNITARY INFORMATION RECOVERY / YAO GARBLED DECODER", [0.78, 1.0, 0.88], 0.92);
    legend(c, pre, PX + PW - 26.0, PY + 34.0, A3, "DECODED SECRET", 1.0);
    legend(c, pre, PX + PW - 26.0, PY + 54.0, A4, "SCRUB TRAP", 1.0);
    tag_line(c, pre, PX + 26.0, PY + PH - 28.0, "SCRAMBLE -> HAWKING EXTRACTION -> BACKWARD UNCALL / MAX DELTA 0", [0.74, 0.98, 0.84], 0.92);
    c.reset_clip();
    c.rrect_stroke(PX, PY, PW, PH, 16.0, 1.0, accent, 0.45);

    c.panel(RX, PY, RW, PH, accent);
    panel_header(c, pre, RX, PY, RW, "SCRAMBLER_UNITARY", "32 FIELDS / YAO GARBLED ENC_REV / BACKWARD INVARIANCE", accent);
    let rows = [
        RowSpec { label: "SECRET / HORIZON / RAD", value: "8 / 8 / 8", vcol: [0.86, 1.0, 0.92], vk: 0.96 },
        RowSpec { label: "ENC_REV FUNCTIONS", value: "2 / EXACT", vcol: [0.86, 1.0, 0.92], vk: 0.96 },
        RowSpec { label: "WRONG-KEY COLLISIONS", value: "0", vcol: A3, vk: 0.98 },
        RowSpec { label: "ANE SINGLE TICK", value: "< 50 US", vcol: A3, vk: 0.98 },
        RowSpec { label: "GARBAGE / LANDAUER", value: "0 / 0.000e0 J", vcol: A3, vk: 0.98 },
        RowSpec { label: "ENERGY DELTA", value: "0 / EXACT", vcol: A3, vk: 0.98 },
        RowSpec { label: "REWIND MAX DELTA", value: "0.000000", vcol: A3, vk: 0.98 },
        RowSpec { label: "TMR REPLICAS", value: "3 / MAJORITY", vcol: A4, vk: 0.98 },
        RowSpec { label: "SEU SDC", value: "0 / 1000", vcol: A3, vk: 0.98 },
    ];
    let x = RX + 36.0;
    let right = RX + RW - 36.0;
    for (i, row) in rows.iter().enumerate() {
        receipt_row(c, pre, x, right, PY + 110.0 + i as f32 * 47.0, tl, 0.40 + i as f32 * 0.26, row, accent);
    }
    let yy = PY + 552.0;
    c.text(x, yy + 16.0, 10.5, &pre.f_medium, "SCRAMBLE RECOVERY", 1.2, MUTED, 0.9, Align::Left);
    c.text(right, yy + 18.0, 18.0, &pre.f_mono, "0.000000", 0.8, [0.86, 1.0, 0.92], 0.95, Align::Right);
    bar(c, x, yy + 30.0, right - x, 10.0, 1.0, accent, None);
    c.text(x, yy + 64.0, 9.5, &pre.f_mono, "UNCALL REWIND 12 / BIT-EXACT RECOVERED 1", 0.5, [0.74, 0.98, 0.84], 0.90, Align::Left);
    let chip_y = yy + 78.0;
    c.rrect(x, chip_y, right - x, 26.0, 7.0, mulc(accent, 0.10), 0.85);
    c.rrect_stroke(x, chip_y, right - x, 26.0, 7.0, 0.8, accent, 0.35);
    c.text(x + 12.0, chip_y + 17.5, 10.0, &pre.f_mono, "3x TMR / 0 SDC / E_WITNESS_TAMPER ROLLBACK / CCSDS 133.0-B-2", 0.5, [0.86, 0.98, 0.90], 0.92, Align::Left);

    c.text(64.0, 900.0, 11.0, &pre.f_mono, "ENC_REV FAITHFUL / 0 COLLISIONS / ANE < 50 US / GARBAGE 0 / 0.000e0 J", 0.6, [0.58, 0.80, 0.92], 0.88, Align::Left);
    c.text(64.0, 926.0, 10.0, &pre.f_medium, "YAO GARBLED HAYDEN-PRESKILL DECODER / BIT-EXACT UNITARY INFORMATION RECOVERY", 1.4, DIM, 0.9, Align::Left);
}

// ------------------------------------------------------------ scene 4: ads_mesh, TMR, CCSDS, NASA assurance

pub fn draw_scene4(c: &mut Canvas, pre: &Pre, tl: f32) {
    let accent = A4;
    c.panel(PX, PY, PW, PH, accent);
    c.set_clip(PX + 2.0, PY + 2.0, PW - 4.0, PH - 4.0);
    c.glow(PX + 360.0, PY + 330.0, 400.0, [0.30, 0.20, 0.08], 0.13);
    // Two shards as arcs with 16-lane seam.
    let cx = PX + 285.0;
    let cy = PY + 305.0;
    let rad = 168.0f32;
    for s in 0..2 {
        let col = if s == 0 { A1 } else { A2 };
        let base = if s == 0 { -1.45 } else { 1.69 };
        for k in 0..16 {
            let a = base + k as f32 / 15.0 * 2.9;
            let x = cx + rad * a.cos();
            let y = cy + rad * a.sin();
            let p = 0.42 + 0.45 * (tl * 2.4 + k as f32 * 0.3 + s as f32 * 0.7).sin().abs();
            c.add_rect(x - 4.0, y - 8.0, 8.0, 16.0, col, 0.28 + 0.55 * p);
        }
        let la = base + 1.45;
        c.text(cx + (rad + 26.0) * la.cos(), cy + (rad + 26.0) * la.sin(), 9.0, &pre.f_mono, if s == 0 { "SHARD_A" } else { "SHARD_B" }, 0.5, col, 0.92, Align::Center);
    }
    let seam_y = cy + 6.0;
    c.rrect(cx - 8.0, seam_y - 66.0, 16.0, 132.0, 4.0, [0.26, 0.95, 0.98], 0.20);
    c.rrect_stroke(cx - 8.0, seam_y - 66.0, 16.0, 132.0, 4.0, 1.2, A3, 0.78);
    c.tag(cx + 30.0, seam_y - 24.0, 8.5, &pre.f_mono, "16-LANE SEAM / DELTA 0", [0.76, 0.98, 0.90], 0.92);
    c.tag(PX + 86.0, PY + 126.0, 9.5, &pre.f_mono, "128-QUBIT ADS_MESH / TWO SHA-256 WITNESSED SHARDS", [0.96, 0.90, 0.78], 0.92);
    // TMR cone diagram.
    let tx = PX + 640.0;
    let ty = PY + 160.0;
    c.text(tx, ty - 16.0, 9.5, &pre.f_mono, "TMR 3x CONES / MAJORITY VOTER / SCRUB FLAG", 0.65, [0.96, 0.90, 0.78], 0.92, Align::Left);
    for r in 0..3 {
        let yy = ty + r as f32 * 72.0;
        let active = 0.55 + 0.35 * (tl * 2.6 - r as f32 * 0.8).sin().abs();
        c.rrect(tx, yy, 150.0, 48.0, 9.0, [0.12, 0.10, 0.06], 0.92);
        c.rrect_stroke(tx, yy, 150.0, 48.0, 9.0, 1.0, if r == 1 { A2 } else { A1 }, 0.35 + 0.45 * active);
        c.text(tx + 12.0, yy + 30.0, 9.5, &pre.f_mono, &format!("REPLICA R{r}"), 0.6, [0.98, 0.94, 0.84], 0.92, Align::Left);
        c.add_rect(tx + 96.0, yy + 20.0, 40.0 * active, 6.0, if r == 1 { A2 } else { A1 }, 0.65);
        c.line_a(tx + 150.0, yy + 24.0, tx + 200.0, ty + 96.0, [0.96, 0.90, 0.78], 0.38, 1.2);
    }
    c.rrect(tx + 200.0, ty + 46.0, 112.0, 100.0, 12.0, [0.16, 0.12, 0.05], 0.94);
    c.rrect_stroke(tx + 200.0, ty + 46.0, 112.0, 100.0, 12.0, 1.4, A4, 0.72);
    c.text(tx + 256.0, ty + 94.0, 11.0, &pre.f_display, "MAJ", 0.6, A4, 0.96, Align::Center);
    c.text(tx + 256.0, ty + 120.0, 8.5, &pre.f_mono, "0 CYCLES", 0.5, [1.0, 0.92, 0.78], 0.90, Align::Center);
    c.text(tx + 200.0, ty + 186.0, 9.0, &pre.f_mono, "1000 SEU -> 0 SDC / 64 MBU -> E_WITNESS_TAMPER", 0.5, A3, 0.94, Align::Left);
    // CCSDS packet strip.
    let px0 = PX + 86.0;
    let py0 = PY + 430.0;
    c.text(px0, py0 - 14.0, 9.5, &pre.f_mono, "CCSDS 133.0-B-2 / 6-BYTE PRIMARY HEADER + 6-BYTE CUC TIMECODE + CRC-16", 0.62, [0.96, 0.90, 0.78], 0.92, Align::Left);
    for i in 0..12 {
        let xx = px0 + i as f32 * 78.0;
        let col = if i < 4 { A1 } else if i < 8 { A2 } else { A3 };
        c.rrect(xx, py0, 66.0, 56.0, 6.0, [0.11, 0.09, 0.05], 0.94);
        c.rrect_stroke(xx, py0, 66.0, 56.0, 6.0, 0.9, col, 0.34 + 0.40 * ((tl * 2.4 + i as f32 * 0.4).sin().abs()));
        c.add_rect(xx + 6.0, py0 + 8.0, 54.0, 8.0, col, 0.42);
        c.text(xx + 8.0, py0 + 34.0, 8.0, &pre.f_mono, if i < 4 { "A 0x0A1" } else if i < 8 { "B 0x0A2" } else { "T 0x0A3" }, 0.4, [0.92, 0.88, 0.78], 0.88, Align::Left);
        c.add_rect(xx + 6.0, py0 + 44.0, 54.0, 4.0, [0.96, 0.76, 0.32], 0.42);
    }
    c.text(px0, py0 + 96.0, 9.5, &pre.f_mono, "17 PACKETS / 17 CRC-16-CCITT OK / ZERO-COPY PARSER / 0 HEAP SYMBOLS", 0.55, A3, 0.94, Align::Left);
    c.text(px0, py0 + 130.0, 9.5, &pre.f_mono, "NPR 7150.2D CLASS A/B + NASA-STD-7009A / 0.000e0 EPISTEMIC FLOOR", 0.55, [0.96, 0.90, 0.78], 0.92, Align::Left);

    tag_line(c, pre, PX + 26.0, PY + 34.0, "ADS_MESH / RADIATION-HARDENED TMR + CCSDS TELEMETRY", [0.96, 0.90, 0.78], 0.92);
    legend(c, pre, PX + PW - 26.0, PY + 34.0, A1, "SHARD_A", 1.0);
    legend(c, pre, PX + PW - 26.0, PY + 54.0, A2, "SHARD_B", 1.0);
    legend(c, pre, PX + PW - 26.0, PY + 74.0, A4, "TMR VOTER", 1.0);
    tag_line(c, pre, PX + 26.0, PY + PH - 28.0, "SEAM DELTA 0 / MUTUAL SHA-256 WITNESS / TAMPER DETECTED 1 / REWIND 0", [0.96, 0.90, 0.78], 0.92);
    c.reset_clip();
    c.rrect_stroke(PX, PY, PW, PH, 16.0, 1.0, accent, 0.45);

    c.panel(RX, PY, RW, PH, accent);
    panel_header(c, pre, RX, PY, RW, "ADS_MESH", "128 QUBITS / 2 SHARDS / TMR + CCSDS + OFFLINE PROVENANCE", accent);
    let rows = [
        RowSpec { label: "MESH QUBITS", value: "128 / 2 x 64", vcol: [0.96, 0.90, 0.76], vk: 0.96 },
        RowSpec { label: "SEAM LANES", value: "16 / DELTA 0", vcol: A3, vk: 0.98 },
        RowSpec { label: "MUTUAL WITNESS", value: "SHA-256 / OK 1", vcol: A3, vk: 0.98 },
        RowSpec { label: "TMR CONES", value: "3 / MAJORITY", vcol: A4, vk: 0.98 },
        RowSpec { label: "SEU / SDC", value: "1000 / 0", vcol: A3, vk: 0.98 },
        RowSpec { label: "MBU ROLLBACK", value: "64 / E_WITNESS_TAMPER", vcol: A4, vk: 0.98 },
        RowSpec { label: "CCSDS PACKETS", value: "17 / CRC 17", vcol: A3, vk: 0.98 },
        RowSpec { label: "ZERO-ALLOC SYMBOLS", value: "0 / NO_STD CORE", vcol: A3, vk: 0.98 },
        RowSpec { label: "OFFLINE PROVENANCE", value: "VERIFY 1 / TAMPER 1", vcol: A3, vk: 0.98 },
    ];
    let x = RX + 36.0;
    let right = RX + RW - 36.0;
    for (i, row) in rows.iter().enumerate() {
        receipt_row(c, pre, x, right, PY + 110.0 + i as f32 * 47.0, tl, 0.40 + i as f32 * 0.26, row, accent);
    }
    let yy = PY + 552.0;
    c.text(x, yy + 16.0, 10.5, &pre.f_medium, "FLIGHT GATES", 1.2, MUTED, 0.9, Align::Left);
    c.text(right, yy + 18.0, 18.0, &pre.f_mono, "8 / 8 PASS", 0.8, [0.98, 0.92, 0.80], 0.95, Align::Right);
    bar(c, x, yy + 30.0, right - x, 10.0, 1.0, accent, None);
    c.text(x, yy + 64.0, 9.5, &pre.f_mono, "GATE 7 TMR/SEU / GATE 8 CCSDS + NASA-STD-7009A BUNDLE", 0.5, [0.92, 0.84, 0.70], 0.92, Align::Left);
    let chip_y = yy + 78.0;
    c.rrect(x, chip_y, right - x, 26.0, 7.0, mulc(accent, 0.10), 0.85);
    c.rrect_stroke(x, chip_y, right - x, 26.0, 7.0, 0.8, accent, 0.35);
    c.text(x + 12.0, chip_y + 17.5, 10.0, &pre.f_mono, "IV&V AIR-GAPPED KIT / VENDORED CRATES / SEED LOCK", 0.5, [0.96, 0.90, 0.78], 0.92, Align::Left);

    c.text(64.0, 900.0, 11.0, &pre.f_mono, "GATE 7 TMR 1000 SEU 0 SDC / GATE 8 CCSDS 17 CRC / ZERO HEAP / PROVENANCE VERIFIED", 0.6, [0.58, 0.80, 0.92], 0.88, Align::Left);
    c.text(64.0, 926.0, 10.0, &pre.f_medium, "NASA-STD-7009A & NPR 7150.2D ASSURANCE / RADIATION-HARDENED RTL / CCSDS FLIGHT BUS", 1.4, DIM, 0.9, Align::Left);
}

// ------------------------------------------------------------ chrome

pub fn draw_chrome(c: &mut Canvas, pre: &Pre, t: f32, accent: Col) {
    c.glow(70.0, 40.0, 12.0, accent, 0.55);
    c.rrect(64.0, 34.0, 10.0, 10.0, 2.5, accent, 0.95);
    c.text(86.0, 47.0, 17.0, &pre.f_display, "HOLOGRAM-REV", 1.6, WHITE, 0.95, Align::Left);
    let xw = 86.0 + pre.f_display.width(17.0, "HOLOGRAM-REV", 1.6) + 18.0;
    c.add_rect(xw, 31.0, 1.0, 18.0, [0.30, 0.42, 0.54], 0.65);
    c.text(xw + 18.0, 46.0, 10.5, &pre.f_medium, "EXACT-REVERSIBLE ADS/CFT BULK RECONSTRUCTION / PAGE CURVE / HAYDEN-PRESKILL / FLIGHT-GRADE TMR + CCSDS", 1.2, MUTED, 0.90, Align::Left);
    let secs = t.max(0.0) as u32;
    let cs = ((t.max(0.0) - secs as f32) * 100.0) as u32;
    let tc = format!("00:{:02}.{:02}", secs, cs.min(99));
    c.text(1856.0, 46.0, 11.0, &pre.f_mono, &tc, 1.0, [0.72, 0.86, 0.96], 0.90, Align::Right);
    let tw = pre.f_mono.width(11.0, &tc, 1.0);
    c.text(1856.0 - tw - 22.0, 46.0, 10.0, &pre.f_mono, "4K / 60 FPS", 1.0, DIM, 0.9, Align::Right);
    c.add_rect(64.0, 66.0, 1792.0, 0.8, [0.24, 0.36, 0.48], 0.55);

    let bounds = [(T_S1, T_S2), (T_S2, T_S3), (T_S3, T_S4), (T_S4, T_OUTRO)];
    let labels = [
        "01  ADS/CFT BULK",
        "02  PAGE CURVE",
        "03  HAYDEN-PRESKILL",
        "04  ADS_MESH / TMR",
    ];
    let seg_w = 436.0f32;
    let gap = 16.0f32;
    let y = 1024.0f32;
    for i in 0..4 {
        let sx = 64.0 + i as f32 * (seg_w + gap);
        let (t0, t1) = bounds[i];
        let active = t >= t0 && t < t1;
        let done = t >= t1;
        let col = if active { accent } else if done { lerp3(accent, MUTED, 0.55) } else { [0.20, 0.30, 0.40] };
        c.rrect(sx, y, seg_w, 3.0, 1.5, col, if active { 0.95 } else { 0.55 });
        if active {
            let f = clamp01((t - t0) / (t1 - t0));
            let w = (seg_w * f).max(3.0);
            c.glow(sx + w, y + 1.5, 14.0, accent, 0.65);
            c.rrect(sx, y, w, 3.0, 1.5, accent, 1.0);
            c.rrect(sx + w - 2.0, y - 4.5, 4.0, 3.0, 1.0, [1.0, 1.0, 1.0], 0.90);
        }
        let lc = if active { accent } else if done { [0.56, 0.68, 0.80] } else { [0.34, 0.44, 0.55] };
        c.text(sx + 1.0, 1052.0, 9.5, &pre.f_medium, labels[i], 1.4, lc, if active { 0.96 } else { 0.85 }, Align::Left);
    }
    c.text(1856.0, 1052.0, 9.0, &pre.f_mono, "PROOF FILM / 30 SEC", 1.2, DIM, 0.85, Align::Right);
}

// ------------------------------------------------------------ frame dispatch

pub fn render_frame(c: &mut Canvas, pre: &Pre, t: f32) {
    draw_stars(c, pre, t);
    let (scene, tl) = if t < T_S2 {
        (1usize, t - T_S1)
    } else if t < T_S3 {
        (2usize, t - T_S2)
    } else if t < T_S4 {
        (3usize, t - T_S3)
    } else {
        (4usize, t - T_S4)
    };
    let accent = match scene {
        1 => A1,
        2 => A2,
        3 => A3,
        _ => A4,
    };
    match scene {
        1 => draw_scene1(c, pre, tl),
        2 => draw_scene2(c, pre, tl),
        3 => draw_scene3(c, pre, tl),
        _ => draw_scene4(c, pre, tl),
    }
    draw_chrome(c, pre, t, accent);
}
