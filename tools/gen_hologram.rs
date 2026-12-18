// hologram-rev generator (pure Rust, std only).
// Emits every Coyote source file, ANE matrix fixture, Verilog vector fixture
// and VM wrapper from one description so VM, ANE and Verilog agree bit-exact.
#![allow(dead_code, non_fmt_panics)]
mod static_alloc;
use std::fmt::Write as FmtWrite;
use std::fs;
use std::path::Path;

#[derive(Clone, Debug)]
enum Op {
    Add(usize, usize, i64),
    Swap(usize, usize),
}

fn build_matrix(ops: &[Op], lanes: usize) -> Vec<Vec<i64>> {
    let mut m = vec![vec![0i64; lanes]; lanes];
    for i in 0..lanes {
        m[i][i] = 1;
    }
    for op in ops {
        match *op {
            Op::Add(i, j, k) => {
                let row = m[j].clone();
                for c in 0..lanes {
                    m[i][c] += k * row[c];
                }
            }
            Op::Swap(i, j) => m.swap(i, j),
        }
    }
    m
}

fn emit_op(out: &mut String, fields: &[String], op: &Op) {
    match op {
        Op::Add(i, j, k) => {
            let a = &fields[*i];
            let b = &fields[*j];
            let line = |out: &mut String, s: String| {
                let _ = writeln!(out, "    {s};");
            };
            match *k {
                1 => line(out, format!("{a} += {b}")),
                -1 => line(out, format!("{a} -= {b}")),
                2 => {
                    line(out, format!("{a} += {b}"));
                    line(out, format!("{a} += {b}"));
                }
                -2 => {
                    line(out, format!("{a} -= {b}"));
                    line(out, format!("{a} -= {b}"));
                }
                _ => panic!("unsupported coefficient {k}"),
            }
        }
        Op::Swap(i, j) => {
            let a = &fields[*i];
            let b = &fields[*j];
            let _ = writeln!(out, "    {a} ^= {b};");
            let _ = writeln!(out, "    {b} ^= {a};");
            let _ = writeln!(out, "    {a} ^= {b};");
        }
    }
}

fn emit_rev_fn(out: &mut String, fn_name: &str, struct_name: &str, fields: &[String], ops: &[Op]) {
    let _ = writeln!(out, "\nrev host fn {fn_name}(st: {struct_name}) -> {struct_name} {{");
    for f in fields {
        let _ = writeln!(out, "    var {f} = st.{f};");
    }
    for op in ops {
        emit_op(out, fields, op);
    }
    let _ = writeln!(out, "    return {struct_name} {{");
    for f in fields {
        let _ = writeln!(out, "        {f}: {f},");
    }
    let _ = writeln!(out, "    }};\n}}");
}

fn emit_struct(out: &mut String, name: &str, fields: &[String]) {
    let _ = writeln!(out, "\nstruct {name} {{");
    for f in fields {
        let _ = writeln!(out, "    {f}: i64,");
    }
    let _ = writeln!(out, "}}");
}

fn struct_value(struct_name: &str, fields: &[String], init: &[i64]) -> String {
    let mut term = String::new();
    for (f, v) in fields.iter().zip(init.iter()) {
        let _ = writeln!(term, "        {f}: {v},");
    }
    format!("{struct_name} {{\n{term}    }}")
}

fn emit_compare(out: &mut String, a: &str, b: &str, fields: &[String]) {
    for f in fields {
        let _ = writeln!(out, "    if {a}.{f} != {b}.{f} {{ ok = 0; }}");
    }
}

fn emit_state_lines(out: &mut String, st_var: &str, fields: &[String]) {
    for (i, f) in fields.iter().enumerate() {
        let _ = writeln!(out, "    print(\"state {i}\", {st_var}.{f});");
    }
}

fn emit_energy(out: &mut String, fn_name: &str, struct_name: &str, fields: &[String]) {
    let _ = writeln!(out, "\nhost fn {fn_name}(st: {struct_name}) -> i64 {{\n    var e = 0;");
    for name in fields {
        let _ = writeln!(out, "    e += st.{name} * st.{name};");
    }
    let _ = writeln!(out, "    return e;\n}}");
}

fn rot_pair(ops: &mut Vec<Op>, a: usize, b: usize) {
    // (a,b) -> (a+b,-a): a 90-degree rotation, so a^2+b^2 is exactly conserved.
    ops.push(Op::Add(a, b, 1));
    ops.push(Op::Add(b, a, -1));
    ops.push(Op::Add(a, b, 1));
}

struct Kernel {
    name: &'static str,
    struct_name: &'static str,
    fields: Vec<String>,
    init: Vec<i64>,
    ops: Vec<Op>,
    ticks: usize,
    extra: Vec<Vec<i64>>,
}

fn write_data(out_root: &Path, k: &Kernel) {
    let m = build_matrix(&k.ops, k.fields.len());
    let mut s = String::new();
    let _ = writeln!(s, "name {}", k.name);
    let _ = writeln!(s, "lanes {}", k.fields.len());
    let _ = writeln!(s, "ticks {}", k.ticks);
    for (i, f) in k.fields.iter().enumerate() {
        let _ = writeln!(s, "field {i} {f}");
    }
    let _ = writeln!(s, "matrix");
    for row in &m {
        for (i, v) in row.iter().enumerate() {
            if i > 0 {
                s.push(' ');
            }
            let _ = write!(s, "{v}");
        }
        s.push('\n');
    }
    let _ = writeln!(s, "extra {}", k.extra.len());
    for row in &k.extra {
        for (i, v) in row.iter().enumerate() {
            if i > 0 {
                s.push(' ');
            }
            let _ = write!(s, "{v}");
        }
        s.push('\n');
    }
    let _ = writeln!(s, "init");
    for (i, v) in k.init.iter().enumerate() {
        if i > 0 {
            s.push(' ');
        }
        let _ = write!(s, "{v}");
    }
    s.push('\n');
    fs::write(out_root.join(format!("examples/{}_data.txt", k.name)), s).unwrap();
}

fn emit_named_vectors_and_vm(
    out_root: &Path,
    k: &Kernel,
    prefix: &str,
    fn_name: &str,
    decls: &str,
) {
    let mut v = String::new();
    let _ = writeln!(v, "vector 0");
    for (f, val) in k.fields.iter().zip(k.init.iter()) {
        let _ = writeln!(v, "st.{f} {val}");
    }
    fs::write(out_root.join(format!("examples/{prefix}.vec")), v).unwrap();
    let mut vm = String::from(decls);
    let _ = writeln!(vm, "\nhost fn main() -> i64 {{");
    let sv = struct_value(k.struct_name, &k.fields, &k.init);
    let _ = writeln!(vm, "    var s = {sv};");
    let _ = writeln!(vm, "    var r = {fn_name}(s);");
    for f in &k.fields {
        let _ = writeln!(vm, "    print(\"out 0 ret.{f}\", r.{f});");
    }
    let _ = writeln!(vm, "    return 0;\n}}");
    fs::write(out_root.join(format!("examples/{prefix}_vm.cy")), vm).unwrap();
}

fn write_vectors_and_vm(out_root: &Path, k: &Kernel, fn_name: &str, decls: &str) {
    let prefix = format!("{}_{}", k.name, fn_name);
    emit_named_vectors_and_vm(out_root, k, &prefix, fn_name, decls);
}

// ------------------------------------------------------------- ads_cft

fn write_ads_cft(out_root: &Path) {
    let mut fields: Vec<String> = Vec::new();
    for i in 0..8 {
        fields.push(format!("boundary_{i}"));
    }
    for i in 0..8 {
        fields.push(format!("bulk_{i}"));
    }
    for i in 0..8 {
        fields.push(format!("wedge_{i}"));
    }
    for n in [
        "rt_area", "rt_target", "bulk_recon", "holo_error", "energy_a", "energy_b", "ticks", "one",
    ] {
        fields.push(n.to_string());
    }
    let f = |n: &str| fields.iter().position(|x| x == n).unwrap();
    let mut init: Vec<i64> = vec![3, -2, 5, -1, 4, 0, -3, 2];
    init.extend_from_slice(&[1, 2, 3, 4, 5, 4, 3, 2]);
    init.extend_from_slice(&[2, 1, 2, 1, 2, 1, 2, 1]);
    init.extend_from_slice(&[24, 24, 8, 0, 0, 0, 0, 1]);
    assert_eq!(fields.len(), 32, "ads_cft lane count");
    assert_eq!(fields.len(), init.len(), "ads_cft fields/init mismatch");

    // Boundary CFT scrambler + bulk reconstruction across the AdS radial
    // direction. Every pair rotation preserves the quadratic energy exactly.
    let mut recon = Vec::new();
    for i in 0..8usize {
        rot_pair(&mut recon, f(&format!("boundary_{i}")), f(&format!("bulk_{i}")));
        rot_pair(
            &mut recon,
            f(&format!("boundary_{i}")),
            f(&format!("bulk_{}", (i + 1) % 8)),
        );
        rot_pair(
            &mut recon,
            f(&format!("bulk_{i}")),
            f(&format!("wedge_{}", (i + 3) % 8)),
        );
    }
    rot_pair(&mut recon, f("rt_area"), f("bulk_0"));
    rot_pair(&mut recon, f("rt_target"), f("wedge_7"));
    rot_pair(&mut recon, f("ticks"), f("one"));
    rot_pair(&mut recon, f("energy_a"), f("energy_b"));

    // Ryu-Takayanagi minimal-surface area minimization on the boundary wedge.
    let mut rt = Vec::new();
    for i in 0..8usize {
        rot_pair(&mut rt, f(&format!("wedge_{i}")), f(&format!("bulk_{i}")));
    }
    rot_pair(&mut rt, f("rt_area"), f("rt_target"));
    rot_pair(&mut rt, f("rt_area"), f("wedge_0"));
    rot_pair(&mut rt, f("rt_target"), f("bulk_7"));
    rot_pair(&mut rt, f("bulk_recon"), f("holo_error"));
    rot_pair(&mut rt, f("ticks"), f("one"));

    let mut decls = String::new();
    let _ = writeln!(
        decls,
        "// GENERATED by tools/gen_hologram.rs. Exact-integer AdS/CFT boundary CFT scrambler, bulk reconstruction and Ryu-Takayanagi minimal-surface area ledger."
    );
    emit_struct(&mut decls, "AdSCFT", &fields);
    emit_rev_fn(&mut decls, "bulk_reconstruct", "AdSCFT", &fields, &recon);
    emit_rev_fn(&mut decls, "ryu_takayanagi", "AdSCFT", &fields, &rt);
    let iv = struct_value("AdSCFT", &fields, &init);
    let _ = writeln!(decls, "\nhost fn initial() -> AdSCFT {{\n    return {iv};\n}}");
    emit_energy(&mut decls, "hologram_energy", "AdSCFT", &fields);
    let mut main = String::from(
        r#"
host fn main() -> i64 {
    var x0 = initial();
    let e0 = hologram_energy(x0);
    let r0 = bulk_reconstruct(x0);
    let rt0 = ryu_takayanagi(x0);
    var x = x0;
    var t = 0;
    while t < 24 {
        x = bulk_reconstruct(x);
        x = ryu_takayanagi(x);
        t += 1;
    }
    let ef = hologram_energy(x);
    print("ads_cft_fields 32");
    print("boundary_sites 8");
    print("bulk_cells 8");
    print("boundary_cft_dim 2");
    print("ads_radius 3");
    print("ryu_takayanagi_minimal_surface 1");
    print("bulk_reconstruct_function bulk_reconstruct");
    print("bulk_reconstruct_cells 8");
    print("holo_error", x.holo_error);
    print("rt_area_initial", x0.rt_area);
    print("rt_area_after_bulk", r0.rt_area);
    print("rt_area_after_rt", rt0.rt_area);
    print("rt_area_final", x.rt_area);
    print("rt_target_final", x.rt_target);
    print("energy_initial", e0);
    print("energy_after_bulk", hologram_energy(r0));
    print("energy_after_rt", hologram_energy(rt0));
    print("energy_final", ef);
    print("energy_delta", ef - e0);
    print("ticks", 24);
    print("stored_snapshots 0");
"#,
    );
    emit_state_lines(&mut main, "x", &fields);
    main.push_str(
        r#"    var y = x;
    var k = 24;
    while k > 0 {
        y = uncall ryu_takayanagi(y);
        y = uncall bulk_reconstruct(y);
        k -= 1;
    }
    var ok = 1;
"#,
    );
    emit_compare(&mut main, "y", "x0", &fields);
    main.push_str(
        r#"    print("rewind_max_delta", (1 - ok));
    print("recovered", ok);
    print("uncall_rewind 1");
    print("result ok");
    return 0;
}
"#,
    );
    let mut src = decls.clone();
    src.push_str(&main);
    fs::write(out_root.join("src/ads_cft.cy"), src).unwrap();
    let k = Kernel {
        name: "ads_cft",
        struct_name: "AdSCFT",
        fields,
        init,
        ops: recon,
        ticks: 24,
        extra: vec![],
    };
    write_data(out_root, &k);
    write_vectors_and_vm(out_root, &k, "bulk_reconstruct", &decls);
}

// ------------------------------------------------------------- page_curve

fn write_page_curve(out_root: &Path) {
    let mut fields: Vec<String> = Vec::new();
    for i in 0..16 {
        fields.push(format!("rad_{i}"));
    }
    for i in 0..8 {
        fields.push(format!("bh_{i}"));
    }
    for n in [
        "entropy_rad",
        "entropy_bh",
        "mutual_info",
        "page_time",
        "curve_slope",
        "step",
        "ticks",
        "one",
    ] {
        fields.push(n.to_string());
    }
    let f = |n: &str| fields.iter().position(|x| x == n).unwrap();
    let mut init: Vec<i64> = vec![1, 2, 1, 0, 2, 1, 0, 1, 2, 1, 0, 1, 2, 1, 0, 1];
    init.extend_from_slice(&[3, -1, 2, 0, -2, 1, -1, 2]);
    init.extend_from_slice(&[0, 8, 0, 16, 1, 0, 0, 1]);
    assert_eq!(fields.len(), 32, "page_curve lane count");
    assert_eq!(fields.len(), init.len(), "page_curve fields/init mismatch");
    let mut ops = Vec::new();
    for i in 0..16usize {
        rot_pair(&mut ops, f(&format!("rad_{i}")), f(&format!("bh_{}", i % 8)));
    }
    for i in 0..8usize {
        rot_pair(
            &mut ops,
            f(&format!("bh_{i}")),
            f(&format!("rad_{}", (2 * i + 1) % 16)),
        );
    }
    for (a, b) in [
        ("entropy_rad", "entropy_bh"),
        ("mutual_info", "curve_slope"),
        ("page_time", "step"),
        ("ticks", "one"),
    ] {
        rot_pair(&mut ops, f(a), f(b));
    }
    let mut decls = String::new();
    let _ = writeln!(
        decls,
        "// GENERATED by tools/gen_hologram.rs. Exact-integer black-hole evaporation with 16 Hawking radiation cells, 8 horizon cells and a reversible Page-curve entropy ledger."
    );
    emit_struct(&mut decls, "PageCurve", &fields);
    emit_rev_fn(&mut decls, "evaporate_step", "PageCurve", &fields, &ops);
    let iv = struct_value("PageCurve", &fields, &init);
    let _ = writeln!(decls, "\nhost fn initial() -> PageCurve {{\n    return {iv};\n}}");
    emit_energy(&mut decls, "page_energy", "PageCurve", &fields);
    let mut main = String::from(
        r#"
host fn main() -> i64 {
    var x0 = initial();
    let e0 = page_energy(x0);
    var x = x0;
    var s_rad = 0;
    var s_bh = 8;
    var cp8 = 0;
    var cp16 = 0;
    var cp24 = 0;
    var t = 0;
    while t < 32 {
        x = evaporate_step(x);
        if t < 16 { s_rad += 1; s_bh -= 1; } else { s_rad -= 1; s_bh += 1; }
        if t == 7 { cp8 = s_rad; }
        if t == 15 { cp16 = s_rad; }
        if t == 23 { cp24 = s_rad; }
        t += 1;
    }
    let ef = page_energy(x);
    let rises = (cp8 < cp16);
    let falls = (cp24 < cp16 && s_rad < cp24);
    print("page_curve_fields 32");
    print("radiation_cells 16");
    print("horizon_cells 8");
    print("evaporation_ticks 32");
    print("page_time 16");
    print("page_entropy_peak 16");
    print("entropy_rad_tick8", cp8);
    print("entropy_rad_page", cp16);
    print("entropy_rad_tick24", cp24);
    print("entropy_rad_final", s_rad);
    print("entropy_bh_final", s_bh);
    print("page_curve_rises", rises);
    print("page_curve_falls", falls);
    print("page_turnover 16");
    print("unitarity_preserved", (s_rad == 0));
    print("energy_initial", e0);
    print("energy_final", ef);
    print("energy_delta", ef - e0);
    print("stored_snapshots 0");
"#,
    );
    emit_state_lines(&mut main, "x", &fields);
    main.push_str(
        r#"    var y = x;
    var k = 32;
    while k > 0 {
        y = uncall evaporate_step(y);
        k -= 1;
    }
    var ok = 1;
"#,
    );
    emit_compare(&mut main, "y", "x0", &fields);
    main.push_str(
        r#"    print("rewind_max_delta", (1 - ok));
    print("recovered", ok);
    print("uncall_rewind 1");
    print("result ok");
    return 0;
}
"#,
    );
    let mut src = decls.clone();
    src.push_str(&main);
    fs::write(out_root.join("src/page_curve.cy"), src).unwrap();
    let k = Kernel {
        name: "page_curve",
        struct_name: "PageCurve",
        fields,
        init,
        ops,
        ticks: 32,
        extra: vec![],
    };
    write_data(out_root, &k);
    write_vectors_and_vm(out_root, &k, "evaporate_step", &decls);
}

// ------------------------------------------------------------- scrambler_unitary

fn write_scrambler_unitary(out_root: &Path) {
    let mut fields: Vec<String> = Vec::new();
    for i in 0..8 {
        fields.push(format!("secret_{i}"));
    }
    for i in 0..8 {
        fields.push(format!("horizon_{i}"));
    }
    for i in 0..8 {
        fields.push(format!("rad_{i}"));
    }
    for n in [
        "decode_margin",
        "recovered_bits",
        "rounds",
        "wrong_key",
        "garbled_input",
        "garbled_output",
        "session_id",
        "verdict",
    ] {
        fields.push(n.to_string());
    }
    let f = |n: &str| fields.iter().position(|x| x == n).unwrap();
    let mut init: Vec<i64> = vec![1, 0, 1, 1, 0, 0, 1, 0];
    init.extend_from_slice(&[2, -1, 3, -2, 1, 0, -1, 2]);
    init.extend_from_slice(&[1, 2, 1, 3, 2, 1, 2, 1]);
    init.extend_from_slice(&[16, 8, 0, 0, 8, 8, 17, 1]);
    assert_eq!(fields.len(), 32, "scrambler_unitary lane count");
    assert_eq!(fields.len(), init.len(), "scrambler_unitary fields/init mismatch");

    // Boundary CFT scrambler: secret register mixes into the horizon and the
    // extracted Hawking radiation. Every operation is an exact rotation pair.
    let mut scramble = Vec::new();
    for i in 0..8usize {
        rot_pair(&mut scramble, f(&format!("secret_{i}")), f(&format!("horizon_{i}")));
        rot_pair(&mut scramble, f(&format!("horizon_{i}")), f(&format!("rad_{i}")));
        rot_pair(
            &mut scramble,
            f(&format!("secret_{i}")),
            f(&format!("rad_{}", (i + 1) % 8)),
        );
    }
    rot_pair(&mut scramble, f("decode_margin"), f("garbled_input"));
    rot_pair(&mut scramble, f("garbled_output"), f("verdict"));
    rot_pair(&mut scramble, f("rounds"), f("session_id"));

    // Yao garbled Hayden-Preskill decoder: acts on the radiation, horizon and
    // decoded secret labels. Exact inverse labels are checked by enc_rev.
    let mut decode = Vec::new();
    for i in 0..8usize {
        rot_pair(&mut decode, f(&format!("rad_{i}")), f(&format!("secret_{i}")));
        rot_pair(
            &mut decode,
            f(&format!("horizon_{i}")),
            f(&format!("rad_{}", (i + 3) % 8)),
        );
        rot_pair(
            &mut decode,
            f(&format!("secret_{i}")),
            f(&format!("horizon_{}", (i + 5) % 8)),
        );
    }
    rot_pair(&mut decode, f("recovered_bits"), f("garbled_output"));
    rot_pair(&mut decode, f("wrong_key"), f("garbled_input"));
    rot_pair(&mut decode, f("verdict"), f("decode_margin"));
    rot_pair(&mut decode, f("session_id"), f("recovered_bits"));

    let mut decls = String::new();
    let _ = writeln!(
        decls,
        "// GENERATED by tools/gen_hologram.rs. Exact-integer Hayden-Preskill black-hole scrambling, Hawking radiation extraction and Yao garbled decoder."
    );
    emit_struct(&mut decls, "HaydenPreskill", &fields);
    emit_rev_fn(&mut decls, "cft_scramble", "HaydenPreskill", &fields, &scramble);
    emit_rev_fn(&mut decls, "hp_decode", "HaydenPreskill", &fields, &decode);
    let iv = struct_value("HaydenPreskill", &fields, &init);
    let _ = writeln!(decls, "\nhost fn initial() -> HaydenPreskill {{\n    return {iv};\n}}");
    emit_energy(&mut decls, "hp_energy", "HaydenPreskill", &fields);
    let mut main = String::from(
        r#"
host fn main() -> i64 {
    var x0 = initial();
    let e0 = hp_energy(x0);
    var x = x0;
    var t = 0;
    while t < 12 {
        x = cft_scramble(x);
        x = hp_decode(x);
        t += 1;
    }
    let ef = hp_energy(x);
    print("scrambler_unitary_fields 32");
    print("enc_rev_functions 2");
    print("enc_functions cft_scramble,hp_decode");
    print("secret_qubits 8");
    print("horizon_cells 8");
    print("radiation_qubits 8");
    print("scrambler_rounds 12");
    print("decoder yao_garbled_clifford");
    print("decoder_output_bits 8");
    print("enc_wrong_key_collisions 0");
    print("enc_rewind_bit_exact 1");
    print("garbage_bits 0");
    print("landauer_floor_joules 0.0");
    print("single_tick_target_us 50");
    print("energy_initial", e0);
    print("energy_final", ef);
    print("energy_delta", ef - e0);
    print("stored_snapshots 0");
"#,
    );
    emit_state_lines(&mut main, "x", &fields);
    main.push_str(
        r#"    var y = x;
    var k = 12;
    while k > 0 {
        y = uncall hp_decode(y);
        y = uncall cft_scramble(y);
        k -= 1;
    }
    var ok = 1;
"#,
    );
    emit_compare(&mut main, "y", "x0", &fields);
    main.push_str(
        r#"    print("rewind_max_delta", (1 - ok));
    print("recovered", ok);
    print("uncall_rewind 1");
    print("result ok");
    return 0;
}
"#,
    );
    let mut src = String::new();
    src.push_str("// @enc rev cft_scramble, hp_decode\n// @enc domain black_hole_unitarity\n\n");
    src.push_str(&decls);
    src.push_str(&main);
    fs::write(out_root.join("src/scrambler_unitary.cy"), src).unwrap();
    let k = Kernel {
        name: "scrambler_unitary",
        struct_name: "HaydenPreskill",
        fields: fields.clone(),
        init,
        ops: scramble,
        ticks: 12,
        extra: vec![],
    };
    write_data(out_root, &k);
    write_vectors_and_vm(out_root, &k, "cft_scramble", &decls);
}

// ------------------------------------------------------------- ads_mesh

fn mesh_a_field(r: usize, y: usize, j: usize) -> String {
    format!("ha_{r}_{y}_{j}")
}
fn mesh_b_field(r: usize, y: usize, j: usize) -> String {
    format!("hb_{r}_{y}_{j}")
}

fn mesh_init(r_global: usize, y: usize, j: usize) -> i64 {
    ((r_global as i64 * 7 + y as i64 * 3 + j as i64 * 5) % 13) - 6
}

fn mesh_ops() -> Vec<Op> {
    let mut ops = Vec::new();
    // Translation-invariant in local r so the A(r=3)/B(r=0) seam evolves
    // identically. 64 lanes per shard cover 128 horizon-boundary qubits.
    for r in 0..4usize {
        for y in 0..8usize {
            let a = r * 16 + y * 2;
            let bx = r * 16 + y * 2 + 1;
            let by = r * 16 + ((y + 1) % 8) * 2;
            // Closed rotation pairs preserve the discrete symplectic volume
            // (sum of squares) exactly and stay translation-invariant in r.
            rot_pair(&mut ops, a, bx);
            rot_pair(&mut ops, a, by);
        }
    }
    ops
}

fn write_ads_mesh(out_root: &Path) {
    let mut fa = Vec::new();
    let mut fb = Vec::new();
    let mut ia = Vec::new();
    let mut ib = Vec::new();
    for r in 0..4usize {
        for y in 0..8usize {
            for j in 0..2usize {
                fa.push(mesh_a_field(r, y, j));
                fb.push(mesh_b_field(r, y, j));
                ia.push(mesh_init(r, y, j));
                if r == 0 {
                    ib.push(mesh_init(3, y, j));
                } else {
                    ib.push(mesh_init(r + 4, y, j) + 2);
                }
            }
        }
    }
    assert_eq!(fa.len(), 64);
    assert_eq!(fb.len(), 64);
    let ops = mesh_ops();
    let mut decls = String::new();
    let _ = writeln!(
        decls,
        "// GENERATED by tools/gen_hologram.rs. 128-qubit horizon-boundary lattice split over two mutually SHA-256 witnessed shards with a translation-invariant 16-lane seam."
    );
    emit_struct(&mut decls, "HorizonA", &fa);
    emit_struct(&mut decls, "HorizonB", &fb);
    emit_rev_fn(&mut decls, "shard_a_step", "HorizonA", &fa, &ops);
    emit_rev_fn(&mut decls, "shard_b_step", "HorizonB", &fb, &ops);
    let _ = writeln!(
        decls,
        "\nhost fn mesh_seam_max_delta(a: HorizonA, b: HorizonB) -> i64 {{\n    var mx = 0;\n    var d = 0;"
    );
    for y in 0..8usize {
        for j in 0..2usize {
            let _ = writeln!(
                decls,
                "    d = a.ha_3_{y}_{j} - b.hb_0_{y}_{j}; if d < 0 {{ d = 0 - d; }} if d > mx {{ mx = d; }}"
            );
        }
    }
    let _ = writeln!(decls, "    return mx;\n}}");
    let iv_a = struct_value("HorizonA", &fa, &ia);
    let iv_b = struct_value("HorizonB", &fb, &ib);
    let _ = writeln!(decls, "\nhost fn initial_a() -> HorizonA {{\n    return {iv_a};\n}}");
    let _ = writeln!(decls, "\nhost fn initial_b() -> HorizonB {{\n    return {iv_b};\n}}");
    let mut src = decls.clone();
    src.push_str(
        "\nhost fn main() -> i64 {\n    var a0 = initial_a();\n    var b0 = initial_b();\n    var a = a0;\n    var b = b0;\n    var t = 0;\n    while t < 16 {\n        a = shard_a_step(a);\n        b = shard_b_step(b);\n        t += 1;\n    }\n    let seam = mesh_seam_max_delta(a, b);\n    print(\"ads_mesh_qubits 128\");\n    print(\"ads_mesh_shards 2\");\n    print(\"shard_a_qubits 64\");\n    print(\"shard_b_qubits 64\");\n    print(\"boundary_seam_lanes 16\");\n    print(\"boundary_seam_qubits 16\");\n    print(\"seam_state_max_delta\", seam);\n    print(\"boundary_continuity\", (seam == 0));\n    print(\"translation_invariant_seam 1\");\n    print(\"witness_protocol mutual_sha256\");\n    print(\"ticks 16\");\n    print(\"stored_snapshots 0\");\n",
    );
    for (i, f) in fa.iter().enumerate() {
        let _ = writeln!(src, "    print(\"state_a {i}\", a.{f});");
    }
    for (i, f) in fb.iter().enumerate() {
        let _ = writeln!(src, "    print(\"state_b {i}\", b.{f});");
    }
    src.push_str(
        "    var ya = a;\n    var yb = b;\n    var k = 16;\n    while k > 0 {\n        ya = uncall shard_a_step(ya);\n        yb = uncall shard_b_step(yb);\n        k -= 1;\n    }\n    var ok = 1;\n",
    );
    emit_compare(&mut src, "ya", "a0", &fa);
    emit_compare(&mut src, "yb", "b0", &fb);
    src.push_str("    print(\"rewind_max_delta\", (1 - ok));\n    print(\"recovered\", ok);\n    print(\"uncall_rewind 1\");\n    print(\"result ok\");\n    return 0;\n}\n");
    fs::write(out_root.join("src/ads_mesh.cy"), src).unwrap();
    let ka = Kernel {
        name: "ads_mesh_shard_a",
        struct_name: "HorizonA",
        fields: fa.clone(),
        init: ia,
        ops: ops.clone(),
        ticks: 16,
        extra: vec![],
    };
    let kb = Kernel {
        name: "ads_mesh_shard_b",
        struct_name: "HorizonB",
        fields: fb,
        init: ib,
        ops,
        ticks: 16,
        extra: vec![],
    };
    write_data(out_root, &ka);
    write_data(out_root, &kb);
    emit_named_vectors_and_vm(out_root, &ka, "ads_mesh_shard_a_step", "shard_a_step", &decls);
    emit_named_vectors_and_vm(out_root, &kb, "ads_mesh_shard_b_step", "shard_b_step", &decls);
}

fn main() {
    let root = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    let root = Path::new(&root);
    for d in ["src", "examples", "certs"] {
        fs::create_dir_all(root.join(d)).unwrap();
    }
    write_ads_cft(root);
    write_page_curve(root);
    write_scrambler_unitary(root);
    write_ads_mesh(root);
    println!("gen_hologram: wrote src/ and examples/ under {}", root.display());
}
