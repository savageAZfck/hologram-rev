// Generate an iverilog testbench for a TMR structural netlist.
// It instantiates the emitted rev_kernel_tmr module, checks the clean
// baseline against the gate-IR golden output, then injects N single-lane
// upsets with Verilog force on replica wires and checks majority-voted
// outputs every trial. Uses a fixed static arena (no heap symbols).
mod static_alloc;
use static_alloc as _;

const SEED: u64 = 0x4E415341_52455631;

#[derive(Clone, Debug)]
enum J {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<J>),
    Obj(Vec<(String, J)>),
}
struct P<'a> {
    b: &'a [u8],
    i: usize,
}
impl<'a> P<'a> {
    fn ws(&mut self) {
        while self.i < self.b.len() && (self.b[self.i] as char).is_whitespace() {
            self.i += 1;
        }
    }
    fn val(&mut self) -> J {
        self.ws();
        match self.b[self.i] {
            b'{' => {
                self.i += 1;
                let mut items = Vec::new();
                loop {
                    self.ws();
                    if self.b[self.i] == b'}' {
                        self.i += 1;
                        break;
                    }
                    let k = match self.val() {
                        J::Str(s) => s,
                        _ => panic!("json key"),
                    };
                    self.ws();
                    assert!(self.b[self.i] == b':');
                    self.i += 1;
                    let v = self.val();
                    items.push((k, v));
                    self.ws();
                    if self.b[self.i] == b',' {
                        self.i += 1;
                    } else {
                        assert!(self.b[self.i] == b'}');
                        self.i += 1;
                        break;
                    }
                }
                J::Obj(items)
            }
            b'[' => {
                self.i += 1;
                let mut items = Vec::new();
                loop {
                    self.ws();
                    if self.b[self.i] == b']' {
                        self.i += 1;
                        break;
                    }
                    items.push(self.val());
                    self.ws();
                    if self.b[self.i] == b',' {
                        self.i += 1;
                    } else {
                        assert!(self.b[self.i] == b']');
                        self.i += 1;
                        break;
                    }
                }
                J::Arr(items)
            }
            b'"' => {
                self.i += 1;
                let mut s = String::new();
                while self.i < self.b.len() {
                    let c = self.b[self.i];
                    self.i += 1;
                    if c == b'"' {
                        break;
                    }
                    if c == b'\\' {
                        let e = self.b[self.i];
                        self.i += 1;
                        s.push(match e {
                            b'n' => '\n',
                            b't' => '\t',
                            b'r' => '\r',
                            other => other as char,
                        });
                    } else {
                        s.push(c as char);
                    }
                }
                J::Str(s)
            }
            b't' => {
                self.i += 4;
                J::Bool(true)
            }
            b'f' => {
                self.i += 5;
                J::Bool(false)
            }
            b'n' => {
                self.i += 4;
                J::Null
            }
            _ => {
                let st = self.i;
                while self.i < self.b.len() {
                    let c = self.b[self.i] as char;
                    if c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E') {
                        self.i += 1;
                    } else {
                        break;
                    }
                }
                let s = std::str::from_utf8(&self.b[st..self.i]).unwrap();
                J::Num(s.parse::<f64>().unwrap_or(0.0))
            }
        }
    }
}
impl J {
    fn get(&self, key: &str) -> &J {
        if let J::Obj(v) = self {
            for (k, val) in v {
                if k == key {
                    return val;
                }
            }
        }
        panic!("missing key {key}");
    }
    fn arr(&self) -> &Vec<J> {
        if let J::Arr(v) = self {
            v
        } else {
            panic!("not array")
        }
    }
    fn s(&self) -> &str {
        if let J::Str(s) = self {
            s
        } else {
            panic!("not string")
        }
    }
    fn n(&self) -> i64 {
        if let J::Num(x) = self {
            *x as i64
        } else {
            panic!("not number")
        }
    }
}
#[derive(Clone)]
struct Port {
    bits: usize,
    wire: usize,
    name: String,
}
#[derive(Clone)]
enum Gate {
    Not(usize),
    Cnot(usize, usize),
    Toffoli(usize, usize, usize),
}
struct Func {
    nbits: usize,
    inputs: Vec<Port>,
    outputs: Vec<Port>,
    gates: Vec<Gate>,
}
fn parse_ports(v: &J) -> Vec<Port> {
    v.arr()
        .iter()
        .map(|p| Port {
            name: p.get("name").s().to_string(),
            bits: p.get("bits").n() as usize,
            wire: p.get("wire").n() as usize,
        })
        .collect()
}
fn load_func(path: &str, want: &str) -> Func {
    let txt = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("read {path}: {e}"));
    let j = P { b: txt.as_bytes(), i: 0 }.val();
    for f in j.get("functions").arr() {
        if f.get("name").s() != want {
            continue;
        }
        let mut gates = Vec::new();
        for g in f.get("gates_ir").arr() {
            let a = g.arr();
            match a[0].s() {
                "n" => gates.push(Gate::Not(a[1].n() as usize)),
                "c" => gates.push(Gate::Cnot(a[1].n() as usize, a[2].n() as usize)),
                "t" => gates.push(Gate::Toffoli(
                    a[1].n() as usize,
                    a[2].n() as usize,
                    a[3].n() as usize,
                )),
                other => panic!("unknown gate {other}"),
            }
        }
        let inputs = parse_ports(f.get("inputs"));
        let outputs = parse_ports(f.get("outputs"));
        let mut nbits = f.get("wires").n() as usize;
        for p in inputs.iter().chain(outputs.iter()) {
            nbits = nbits.max(p.wire + p.bits);
        }
        for g in &gates {
            match *g {
                Gate::Not(t) => nbits = nbits.max(t + 1),
                Gate::Cnot(c, t) => nbits = nbits.max(c + 1).max(t + 1),
                Gate::Toffoli(a, b, t) => {
                    nbits = nbits.max(a + 1).max(b + 1).max(t + 1)
                }
            }
        }
        return Func {
            nbits: nbits.max(1),
            inputs,
            outputs,
            gates,
        };
    }
    panic!("function {want} not found in {path}");
}
fn apply(g: &Gate, cur: &mut [bool]) {
    match *g {
        Gate::Not(t) => cur[t] = !cur[t],
        Gate::Cnot(c, t) => cur[t] ^= cur[c],
        Gate::Toffoli(a, b, t) => cur[t] ^= cur[a] & cur[b],
    }
}
fn load_vec(path: &str, f: &Func) -> Vec<bool> {
    let txt = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("read {path}: {e}"));
    let mut vals: Vec<(String, i64)> = Vec::new();
    for line in txt.lines() {
        let t: Vec<&str> = line.split_whitespace().collect();
        if t.len() == 2 && t[0] != "vector" {
            vals.push((t[0].to_string(), t[1].parse().unwrap_or(0)));
        }
    }
    let mut cur = vec![false; f.nbits];
    for p in &f.inputs {
        let clean = p.name.trim_start_matches("st.");
        let val = vals
            .iter()
            .find(|(k, _)| k == &p.name || k.trim_start_matches("st.") == clean)
            .map(|(_, v)| *v)
            .unwrap_or(0) as u64;
        for b in 0..p.bits {
            cur[p.wire + b] = ((val >> b) & 1) != 0;
        }
    }
    cur
}
fn sanitize(s: &str) -> String {
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if c.is_ascii_alphanumeric() || c == '_' {
            out.push(c);
        } else {
            out.push('_');
        }
        if i == 0 && c.is_ascii_digit() {
            out.insert(0, '_');
        }
    }
    out
}
fn rng_next(x: &mut u64) -> u64 {
    *x ^= *x << 13;
    *x ^= *x >> 7;
    *x ^= *x << 17;
    *x
}
fn hex_val(bits: usize, v: u64) -> String {
    if bits <= 64 {
        format!("{}'h{:x}", bits, v)
    } else {
        let mut s = String::new();
        let words = (bits + 63) / 64;
        for w in (0..words).rev() {
            let shift = w * 64;
            let part = if shift >= 64 { 0 } else { v >> shift };
            s.push_str(&format!("{:016x}", part));
        }
        format!("{}'h{}", bits, s)
    }
}
fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 6 {
        eprintln!("usage: tmr_tb <net.json> <fn> <vec> <out_tb.v> <upsets> [seed_hex]");
        std::process::exit(2);
    }
    let net = &args[1];
    let fn_name = &args[2];
    let vec_path = &args[3];
    let out = &args[4];
    let upsets: usize = args[5].parse().expect("upsets");
    let mut rng: u64 = args
        .get(6)
        .and_then(|s| {
            s.strip_prefix("0x")
                .or_else(|| s.strip_prefix("0X"))
                .and_then(|h| u64::from_str_radix(h, 16).ok())
                .or_else(|| s.parse().ok())
        })
        .unwrap_or(SEED);
    let f = load_func(net, fn_name);
    let base = load_vec(vec_path, &f);
    let mut golden = base.clone();
    for g in &f.gates {
        apply(g, &mut golden);
    }
    let mut out_vals: Vec<(usize, String, u64)> = Vec::new();
    for p in &f.outputs {
        let mut v = 0u64;
        for b in 0..p.bits {
            if golden[p.wire + b] {
                v |= 1u64 << b;
            }
        }
        out_vals.push((p.bits, sanitize(&p.name), v));
    }
    let mut tb = String::new();
    tb.push_str("`timescale 1ns/1ps\nmodule tb;\n");
    for p in &f.inputs {
        let sn = sanitize(&p.name);
        if p.bits == 1 {
            tb.push_str(&format!("reg {sn};\n"));
        } else {
            tb.push_str(&format!("reg [{}:0] {sn};\n", p.bits - 1));
        }
    }
    for p in &f.outputs {
        let sn = sanitize(&p.name);
        if p.bits == 1 {
            tb.push_str(&format!("wire {sn};\n"));
        } else {
            tb.push_str(&format!("wire [{}:0] {sn};\n", p.bits - 1));
        }
    }
    tb.push_str("wire tmr_scrub_flag;\ninteger errors;\ninteger scrub_flags;\ninteger baseline_ok;\n");
    let mut conns = Vec::new();
    for p in &f.inputs {
        let sn = sanitize(&p.name);
        conns.push(format!(".{sn}({sn})"));
    }
    for p in &f.outputs {
        let sn = sanitize(&p.name);
        conns.push(format!(".{sn}({sn})"));
    }
    conns.push(".tmr_scrub_flag(tmr_scrub_flag)".to_string());
    tb.push_str(&format!("rev_kernel_tmr dut(\n  {}\n);\n", conns.join(",\n  ")));
    tb.push_str("initial begin\n  errors = 0;\n  scrub_flags = 0;\n");
    // Set input values from vector.
    let vec_text = std::fs::read_to_string(vec_path).unwrap_or_else(|e| panic!("read {vec_path}: {e}"));
    let mut vals: Vec<(String, i64)> = Vec::new();
    for line in vec_text.lines() {
        let t: Vec<&str> = line.split_whitespace().collect();
        if t.len() == 2 && t[0] != "vector" {
            vals.push((t[0].to_string(), t[1].parse().unwrap_or(0)));
        }
    }
    for p in &f.inputs {
        let sn = sanitize(&p.name);
        let clean = p.name.trim_start_matches("st.");
        let val = vals
            .iter()
            .find(|(k, _)| k == &p.name || k.trim_start_matches("st.") == clean)
            .map(|(_, v)| *v)
            .unwrap_or(0) as u64;
        tb.push_str(&format!("  {sn} = {};\n", hex_val(p.bits, val)));
    }
    tb.push_str("  #2;\n  if (");
    let mut conds = Vec::new();
    for (bits, sn, v) in &out_vals {
        conds.push(format!("({sn} !== {})", hex_val(*bits, *v)));
    }
    tb.push_str(&conds.join(" || "));
    tb.push_str(") begin errors = errors + 1; $display(\"BASELINE_MISMATCH\"); end\n");
    tb.push_str("  baseline_ok = (errors == 0);\n  if (tmr_scrub_flag !== 1'b0) begin errors = errors + 1; $display(\"BASELINE_SCRUB\"); end\n");
    let mut scrub_expected = 0usize;
    let mut rep = [base.clone(), base.clone(), base.clone()];
    for trial in 0..upsets {
        let fg = (rng_next(&mut rng) as usize) % f.gates.len();
        let rr = (rng_next(&mut rng) as usize) % 3;
        let wire = format!("r{rr}_g{fg}");
        // Predicted scrub disagreement for this fault (for reporting only).
        for r in 0..3 {
            rep[r].copy_from_slice(&base);
        }
        for (gi, g) in f.gates.iter().enumerate() {
            for r in 0..3 {
                apply(g, &mut rep[r]);
            }
            if gi == fg {
                let t = match *g {
                    Gate::Not(t) | Gate::Cnot(_, t) | Gate::Toffoli(_, _, t) => t,
                };
                rep[rr][t] = !rep[rr][t];
            }
        }
        let mut mismatch = false;
        for p in &f.outputs {
            for b in 0..p.bits {
                let v0 = rep[0][p.wire + b];
                let v1 = rep[1][p.wire + b];
                let v2 = rep[2][p.wire + b];
                if (v0 ^ v1) | (v0 ^ v2) | (v1 ^ v2) {
                    mismatch = true;
                }
            }
        }
        if mismatch {
            scrub_expected += 1;
        }
        tb.push_str(&format!("  #1;\n  force dut.{wire} = ~dut.{wire};\n  #1;\n  if ("));
        let mut fc = Vec::new();
        for (bits, sn, v) in &out_vals {
            fc.push(format!("({sn} !== {})", hex_val(*bits, *v)));
        }
        tb.push_str(&fc.join(" || "));
        tb.push_str(&format!(
            ") begin errors = errors + 1; $display(\"SDC_TRIAL {trial} wire {wire}\"); end\n"
        ));
        tb.push_str("  if (tmr_scrub_flag === 1'b1) scrub_flags = scrub_flags + 1;\n");
        tb.push_str(&format!("  release dut.{wire};\n"));
    }
    tb.push_str("  #2;\n  if (tmr_scrub_flag !== 1'b0) begin errors = errors + 1; $display(\"FINAL_SCRUB\"); end\n");
    tb.push_str(&format!(
        "  $display(\"IVERILOG_TMR upsets={upsets} errors=%0d scrub_flags=%0d baseline_ok=%0d\", errors, scrub_flags, baseline_ok);\n  $finish;\nend\nendmodule\n"
    ));
    std::fs::write(out, &tb).expect("write testbench");
    println!("tmr_tb_file {out}");
    println!("tmr_tb_function {fn_name}");
    println!("tmr_tb_upsets {upsets}");
    println!("tmr_tb_base_gates {}", f.gates.len());
    println!("tmr_tb_expected_scrub_flags {scrub_expected}");
    println!("tmr_tb_lines {}", tb.lines().count());
}
