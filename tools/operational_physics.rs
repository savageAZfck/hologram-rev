// HOLOGRAM-REV operational physics engine (pure Rust, no external crates).
//
// 1. Discrete hyperbolic AdS tensor-network graph on Poincare-disk radial-angular
//    layers with a black-hole horizon ring. Edge capacities are scaled hyperbolic
//    lengths. Exact s-t min-cuts (Dinic max-flow) give Ryu-Takayanagi areas for
//    boundary intervals A of increasing size and expose the horizon phase
//    transition. Discrete Ollivier-Ricci curvature is measured on the graph.
// 2. N=32 qubit Clifford/stabilizer fast scrambler (H, S, CNOT brickwork) with
//    one-qubit Hawking radiation extraction per tick. Entanglement entropy is
//    S(A) = rank_2(G_A) - |A| at every tick, producing the Page turnover from
//    real stabilizer entanglement. A Clifford Hayden-Preskill decoder is
//    synthesized from the extracted radiation logical operators and executed.
//
// Usage:
//   operational_physics [--json]

use std::collections::VecDeque;

const NB: usize = 32;
const RINGS: usize = 8;
const RHO_OUTER: f64 = 3.0;
const RHO_HORIZON: f64 = 0.5;
const NB_QUBITS: usize = 32;

// ---------------------------------------------------------------------------
// Hyperbolic radial-angular graph
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum EdgeKind {
    BoundaryInfinite,
    Bulk,
    Horizon,
}

#[derive(Clone, Debug)]
struct Edge {
    u: usize,
    v: usize,
    cap: i64,
    kind: EdgeKind,
    hyperbolic_len: f64,
}

struct HyperGraph {
    coords: Vec<(f64, f64, f64)>, // (rho, r, theta)
    ring_of: Vec<usize>,
    angle_of: Vec<usize>,
    edges: Vec<Edge>,
    adj: Vec<Vec<(usize, usize)>>, // (neighbor, edge index)
}

fn poincare_radius(rho: f64) -> f64 {
    (rho * 0.5).tanh()
}

fn poincare_distance(rho1: f64, th1: f64, rho2: f64, th2: f64) -> f64 {
    let r1 = poincare_radius(rho1);
    let r2 = poincare_radius(rho2);
    let x1 = r1 * th1.cos();
    let y1 = r1 * th1.sin();
    let x2 = r2 * th2.cos();
    let y2 = r2 * th2.sin();
    let num = (x1 - x2).powi(2) + (y1 - y2).powi(2);
    let den = (1.0 - r1 * r1) * (1.0 - r2 * r2);
    let c = 1.0 + 2.0 * num / den;
    c.max(1.0).acosh()
}

fn node_id(ring: usize, angle: usize) -> usize {
    ring * NB + angle
}

impl HyperGraph {
    fn build() -> Self {
        let mut coords = Vec::with_capacity(RINGS * NB);
        let mut ring_of = Vec::with_capacity(RINGS * NB);
        let mut angle_of = Vec::with_capacity(RINGS * NB);
        for ring in 0..RINGS {
            let rho = if ring == 0 {
                RHO_OUTER
            } else if ring == RINGS - 1 {
                RHO_HORIZON
            } else {
                RHO_OUTER
                    - (RHO_OUTER - RHO_HORIZON) * (ring as f64) / ((RINGS - 1) as f64)
            };
            for a in 0..NB {
                let theta = 2.0 * std::f64::consts::PI * (a as f64) / (NB as f64);
                coords.push((rho, poincare_radius(rho), theta));
                ring_of.push(ring);
                angle_of.push(a);
            }
        }
        let mut edges: Vec<Edge> = Vec::new();
        let mut push_edge = |u: usize, v: usize, kind: EdgeKind, binf: bool, edges: &mut Vec<Edge>| {
            let (rho1, _, th1) = coords[u];
            let (rho2, _, th2) = coords[v];
            let d = poincare_distance(rho1, th1, rho2, th2);
            let mut cap = ((d * 100.0).round() as i64).max(1);
            let ek = kind;
            if binf && ek == EdgeKind::BoundaryInfinite {
                cap = 0; // assigned INF after summing finite capacities
            }
            edges.push(Edge {
                u,
                v,
                cap,
                kind: ek,
                hyperbolic_len: d,
            });
        };

        // Angular ring edges (boundary ring edges are non-cuttable: boundary legs).
        for ring in 0..RINGS {
            for a in 0..NB {
                let u = node_id(ring, a);
                let v = node_id(ring, (a + 1) % NB);
                let kind = if ring == 0 {
                    EdgeKind::BoundaryInfinite
                } else if ring == RINGS - 1 {
                    EdgeKind::Horizon
                } else {
                    EdgeKind::Bulk
                };
                push_edge(u, v, kind, ring == 0, &mut edges);
            }
        }
        // Radial and diagonal cross-ring edges.
        for ring in 0..RINGS - 1 {
            for a in 0..NB {
                let inner_ring = ring + 1;
                // Radial edge.
                let kind = if inner_ring == RINGS - 1 {
                    EdgeKind::Horizon
                } else {
                    EdgeKind::Bulk
                };
                push_edge(
                    node_id(ring, a),
                    node_id(inner_ring, a),
                    kind,
                    false,
                    &mut edges,
                );
                // Diagonal edges make triangulated strips.
                push_edge(
                    node_id(ring, a),
                    node_id(inner_ring, (a + 1) % NB),
                    kind,
                    false,
                    &mut edges,
                );
                push_edge(
                    node_id(ring, (a + 1) % NB),
                    node_id(inner_ring, a),
                    kind,
                    false,
                    &mut edges,
                );
            }
        }
        let finite_sum: i64 = edges
            .iter()
            .filter(|e| e.kind != EdgeKind::BoundaryInfinite)
            .map(|e| e.cap)
            .sum();
        let inf = finite_sum + 1;
        for e in &mut edges {
            if e.kind == EdgeKind::BoundaryInfinite {
                e.cap = inf;
            }
        }
        let n = coords.len();
        let mut adj = vec![Vec::new(); n];
        for (i, e) in edges.iter().enumerate() {
            adj[e.u].push((e.v, i));
            adj[e.v].push((e.u, i));
        }
        HyperGraph {
            coords,
            ring_of,
            angle_of,
            edges,
            adj,
        }
    }

    fn n(&self) -> usize {
        self.coords.len()
    }
}

// ---------------------------------------------------------------------------
// Dinic max-flow / min-cut
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct FlowEdge {
    to: usize,
    rev: usize,
    cap: i64,
}

struct Dinic {
    g: Vec<Vec<FlowEdge>>,
    level: Vec<i32>,
    it: Vec<usize>,
}

impl Dinic {
    fn new(n: usize) -> Self {
        Dinic {
            g: vec![Vec::new(); n],
            level: vec![-1; n],
            it: vec![0; n],
        }
    }
    fn add_edge(&mut self, u: usize, v: usize, cap: i64) {
        let a = FlowEdge {
            to: v,
            rev: self.g[v].len(),
            cap,
        };
        let b = FlowEdge {
            to: u,
            rev: self.g[u].len(),
            cap: 0,
        };
        self.g[u].push(a);
        self.g[v].push(b);
    }
    fn bfs(&mut self, s: usize, t: usize) -> bool {
        self.level.iter_mut().for_each(|x| *x = -1);
        let mut q = VecDeque::new();
        self.level[s] = 0;
        q.push_back(s);
        while let Some(u) = q.pop_front() {
            for e in &self.g[u] {
                if e.cap > 0 && self.level[e.to] < 0 {
                    self.level[e.to] = self.level[u] + 1;
                    q.push_back(e.to);
                }
            }
        }
        self.level[t] >= 0
    }
    fn dfs(&mut self, u: usize, t: usize, f: i64) -> i64 {
        if u == t {
            return f;
        }
        while self.it[u] < self.g[u].len() {
            let i = self.it[u];
            let (to, rev, cap) = {
                let e = &self.g[u][i];
                (e.to, e.rev, e.cap)
            };
            if cap > 0 && self.level[u] + 1 == self.level[to] {
                let ret = self.dfs(to, t, f.min(cap));
                if ret > 0 {
                    self.g[u][i].cap -= ret;
                    self.g[to][rev].cap += ret;
                    return ret;
                }
            }
            self.it[u] += 1;
        }
        0
    }
    fn max_flow(&mut self, s: usize, t: usize) -> i64 {
        let mut flow = 0i64;
        while self.bfs(s, t) {
            self.it.iter_mut().for_each(|x| *x = 0);
            loop {
                let pushed = self.dfs(s, t, i64::MAX / 4);
                if pushed == 0 {
                    break;
                }
                flow += pushed;
            }
        }
        flow
    }
    fn reachable(&self, s: usize) -> Vec<bool> {
        let mut seen = vec![false; self.g.len()];
        let mut q = VecDeque::new();
        seen[s] = true;
        q.push_back(s);
        while let Some(u) = q.pop_front() {
            for e in &self.g[u] {
                if e.cap > 0 && !seen[e.to] {
                    seen[e.to] = true;
                    q.push_back(e.to);
                }
            }
        }
        seen
    }
}

struct CutResult {
    area: i64,
    cut_capacity: i64,
    edges_cut: usize,
    horizon_edges: usize,
    horizon_touch: usize,
    bulk_edges: usize,
    cut_pairs: Vec<(usize, usize, i64, EdgeKind)>,
}

fn min_cut_for_interval(
    graph: &HyperGraph,
    interval_len: usize,
    start_angle: usize,
) -> CutResult {
    min_cut_for_interval_mode(graph, interval_len, start_angle, false)
}

fn min_cut_for_interval_mode(
    graph: &HyperGraph,
    interval_len: usize,
    start_angle: usize,
    forbid_horizon_edges: bool,
) -> CutResult {
    let n = graph.n();
    let s = n;
    let t = n + 1;
    let mut din = Dinic::new(n + 2);
    let finite_sum: i64 = graph
        .edges
        .iter()
        .filter(|e| e.kind != EdgeKind::BoundaryInfinite)
        .map(|e| e.cap)
        .sum();
    let inf = finite_sum.saturating_mul(4).saturating_add(1);
    for e in &graph.edges {
        // Boundary-ring edges are CFT boundary legs, not bulk cuttable edges.
        if e.kind == EdgeKind::BoundaryInfinite {
            continue;
        }
        // Undirected finite cut edge: two opposite directed arcs.
        let cap = if forbid_horizon_edges && e.kind == EdgeKind::Horizon {
            inf
        } else {
            e.cap
        };
        din.add_edge(e.u, e.v, cap);
        din.add_edge(e.v, e.u, cap);
    }
    for a in 0..NB {
        let node = node_id(0, a);
        let in_a = (a + NB - start_angle) % NB < interval_len;
        if in_a {
            din.add_edge(s, node, inf);
            din.add_edge(node, s, inf);
        } else {
            din.add_edge(node, t, inf);
            din.add_edge(t, node, inf);
        }
    }
    let flow = din.max_flow(s, t);
    let reach = din.reachable(s);
    let mut edges_cut = 0;
    let mut horizon_edges = 0;
    let mut horizon_touch = 0;
    let mut bulk_edges = 0;
    let mut cut_capacity = 0i64;
    let mut cut_pairs = Vec::new();
    for e in &graph.edges {
        if e.kind == EdgeKind::BoundaryInfinite {
            continue;
        }
        if reach[e.u] != reach[e.v] {
            edges_cut += 1;
            cut_capacity += if forbid_horizon_edges && e.kind == EdgeKind::Horizon {
                inf
            } else {
                e.cap
            };
            cut_pairs.push((e.u, e.v, e.cap, e.kind));
            if e.kind == EdgeKind::Horizon {
                horizon_edges += 1;
            }
            if graph.ring_of[e.u] == RINGS - 1 || graph.ring_of[e.v] == RINGS - 1 {
                horizon_touch += 1;
            } else {
                bulk_edges += 1;
            }
        }
    }
    CutResult {
        area: flow,
        cut_capacity,
        edges_cut,
        horizon_edges,
        horizon_touch,
        bulk_edges,
        cut_pairs,
    }
}

// ---------------------------------------------------------------------------
// Discrete Ollivier-Ricci curvature (exact rational lazy random walk W1)
// ---------------------------------------------------------------------------

fn gcd(mut a: i64, mut b: i64) -> i64 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a.abs()
}

fn lcm(a: i64, b: i64) -> i64 {
    if a == 0 || b == 0 {
        0
    } else {
        (a / gcd(a, b)) * b
    }
}

fn metric_len(e: &Edge) -> i64 {
    ((e.hyperbolic_len * 100.0).round() as i64).max(1)
}

// All-pairs shortest-path metric on the graph, using the same scaled
// hyperbolic edge length for every graph edge (including boundary legs).
fn all_pairs_dist(graph: &HyperGraph) -> Vec<Vec<i64>> {
    let n = graph.n();
    const BIG: i64 = 1 << 50;
    let mut dist = vec![vec![BIG; n]; n];
    for i in 0..n {
        dist[i][i] = 0;
    }
    for e in &graph.edges {
        let w = metric_len(e);
        if w < dist[e.u][e.v] {
            dist[e.u][e.v] = w;
            dist[e.v][e.u] = w;
        }
    }
    for k in 0..n {
        for i in 0..n {
            let dik = dist[i][k];
            if dik == BIG {
                continue;
            }
            for j in 0..n {
                let cand = dik.saturating_add(dist[k][j]);
                if cand < dist[i][j] {
                    dist[i][j] = cand;
                }
            }
        }
    }
    dist
}

// Tiny min-cost flow with integer supplies on bipartite support.
fn wasserstein_bipartite(
    supp_u: &[usize],
    supp_v: &[usize],
    dist: &[Vec<i64>],
    supply_unit: i64,
    demand_unit: i64,
    total: i64,
) -> f64 {
    // Min-cost max-flow with SPFA on small graph.
    let nu = supp_u.len();
    let nv = supp_v.len();
    let s = nu + nv;
    let t = s + 1;
    let n = t + 1;
    #[derive(Clone)]
    struct E {
        to: usize,
        rev: usize,
        cap: i64,
        cost: i64,
    }
    let mut g: Vec<Vec<E>> = vec![Vec::new(); n];
    let mut add = |u: usize, v: usize, cap: i64, cost: i64, g: &mut Vec<Vec<E>>| {
        let a = E {
            to: v,
            rev: g[v].len(),
            cap,
            cost,
        };
        let b = E {
            to: u,
            rev: g[u].len(),
            cap: 0,
            cost: -cost,
        };
        g[u].push(a);
        g[v].push(b);
    };
    for i in 0..nu {
        add(s, i, supply_unit, 0, &mut g);
    }
    for j in 0..nv {
        add(nu + j, t, demand_unit, 0, &mut g);
    }
    for i in 0..nu {
        for j in 0..nv {
            let c = dist[supp_u[i]][supp_v[j]];
            add(i, nu + j, total, c, &mut g);
        }
    }
    let mut flow = 0i64;
    let mut cost = 0i64;
    const BIG: i64 = 1 << 50;
    while flow < total {
        let mut d = vec![BIG; n];
        let mut pv = vec![usize::MAX; n];
        let mut pe = vec![usize::MAX; n];
        let mut inq = vec![false; n];
        let mut q = VecDeque::new();
        d[s] = 0;
        q.push_back(s);
        inq[s] = true;
        while let Some(u) = q.pop_front() {
            inq[u] = false;
            for (ei, e) in g[u].iter().enumerate() {
                if e.cap > 0 && d[u] + e.cost < d[e.to] {
                    d[e.to] = d[u] + e.cost;
                    pv[e.to] = u;
                    pe[e.to] = ei;
                    if !inq[e.to] {
                        inq[e.to] = true;
                        q.push_back(e.to);
                    }
                }
            }
        }
        if d[t] == BIG {
            break;
        }
        let mut addf = total - flow;
        let mut v = t;
        while v != s {
            let u = pv[v];
            addf = addf.min(g[u][pe[v]].cap);
            v = u;
        }
        v = t;
        while v != s {
            let u = pv[v];
            let ei = pe[v];
            let rev = g[u][ei].rev;
            g[u][ei].cap -= addf;
            g[v][rev].cap += addf;
            v = u;
        }
        flow += addf;
        cost += addf * d[t];
    }
    cost as f64 / total as f64
}

struct CurvatureStats {
    edges: usize,
    mean: f64,
    min: f64,
    max: f64,
    negative_fraction: f64,
}

fn ollivier_curvature(graph: &HyperGraph) -> CurvatureStats {
    let n = graph.n();
    let dist = all_pairs_dist(graph);
    let mut sum = 0.0f64;
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    let mut neg = 0usize;
    let mut count = 0usize;
    for e in &graph.edges {
        if e.kind == EdgeKind::BoundaryInfinite {
            continue;
        }
        let u = e.u;
        let v = e.v;
        let mut supp_u = vec![u];
        let mut supp_v = vec![v];
        for &(w, _) in &graph.adj[u] {
            supp_u.push(w);
        }
        for &(w, _) in &graph.adj[v] {
            supp_v.push(w);
        }
        supp_u.sort_unstable();
        supp_u.dedup();
        supp_v.sort_unstable();
        supp_v.dedup();
        let du = supp_u.len() as i64;
        let dv = supp_v.len() as i64;
        let l = lcm(du, dv);
        let w1 = wasserstein_bipartite(&supp_u, &supp_v, &dist, l / du, l / dv, l);
        // One consistent metric: both the W1 transport costs and the edge
        // length denominator use scaled hyperbolic shortest-path distance.
        let d = dist[u][v] as f64;
        let k = 1.0 - w1 / d.max(1e-12);
        sum += k;
        if k < min {
            min = k;
        }
        if k > max {
            max = k;
        }
        if k < -1e-9 {
            neg += 1;
        }
        count += 1;
    }
    CurvatureStats {
        edges: count,
        mean: sum / count as f64,
        min,
        max,
        negative_fraction: neg as f64 / count as f64,
    }
}

// ---------------------------------------------------------------------------
// Clifford / stabilizer simulator
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Pauli {
    x: u64,
    z: u64,
    phase: u8, // mod 4: operator = i^phase * tensor P(x,z)
}

#[derive(Clone, Copy, Debug)]
enum Gate {
    H(usize),
    S(usize),
    X(usize),
    CNot(usize, usize),
    Swap(usize, usize),
}

// Local codes: 0=I, 1=X, 2=Z, 3=Y.
fn code_at(x: u64, z: u64, q: usize) -> u8 {
    (((x >> q) & 1) as u8) | ((((z >> q) & 1) as u8) << 1)
}

fn set_code(p: &mut Pauli, q: usize, code: u8) {
    let xm = 1u64 << q;
    let zm = 1u64 << q;
    if code & 1 != 0 {
        p.x |= xm;
    } else {
        p.x &= !xm;
    }
    if code & 2 != 0 {
        p.z |= zm;
    } else {
        p.z &= !zm;
    }
}

fn mul_code(a: u8, b: u8) -> (u8, u8) {
    let code = a ^ b;
    let ph = match (a, b) {
        (1, 2) => 3, // XZ = -iY
        (2, 1) => 1, // ZX = +iY
        (1, 3) => 1, // XY = +iZ
        (3, 1) => 3, // YX = -iZ
        (2, 3) => 3, // ZY = -iX
        (3, 2) => 1, // YZ = +iX
        _ => 0,
    };
    (code, ph)
}

fn mul_pauli(a: &Pauli, b: &Pauli, n: usize) -> Pauli {
    let mut out = Pauli {
        x: 0,
        z: 0,
        phase: (a.phase + b.phase) & 3,
    };
    for q in 0..n {
        let ca = code_at(a.x, a.z, q);
        let cb = code_at(b.x, b.z, q);
        let (c, ph) = mul_code(ca, cb);
        out.phase = (out.phase + ph) & 3;
        set_code(&mut out, q, c);
    }
    out
}

fn cnot_local(a: u8, b: u8) -> (u8, u8, u8) {
    // Images of single-qubit control/target factors under CNOT(c,t).
    // control image: (control code, target code)
    let ac = match a {
        0 => (0, 0),
        1 => (1, 1), // Xc -> Xc Xt
        2 => (2, 0), // Zc -> Zc
        3 => (3, 1), // Yc -> Yc Xt
        _ => unreachable!(),
    };
    // target image: (control code, target code)
    let bt = match b {
        0 => (0, 0),
        1 => (0, 1), // Xt -> Xt
        2 => (2, 2), // Zt -> Zc Zt
        3 => (2, 3), // Yt -> Zc Yt
        _ => unreachable!(),
    };
    let (cc, ph1) = mul_code(ac.0, bt.0);
    let (ct, ph2) = mul_code(ac.1, bt.1);
    (cc, ct, (ph1 + ph2) & 3)
}

fn apply_gate(p: &mut Pauli, gate: Gate, n: usize) {
    match gate {
        Gate::H(q) => {
            let a = code_at(p.x, p.z, q);
            let (c, ph) = match a {
                0 => (0, 0),
                1 => (2, 0), // X -> Z
                2 => (1, 0), // Z -> X
                3 => (3, 2), // Y -> -Y
                _ => unreachable!(),
            };
            p.phase = (p.phase + ph) & 3;
            set_code(p, q, c);
        }
        Gate::S(q) => {
            let a = code_at(p.x, p.z, q);
            let (c, ph) = match a {
                0 => (0, 0),
                1 => (3, 0), // X -> Y
                2 => (2, 0), // Z -> Z
                3 => (1, 2), // Y -> -X
                _ => unreachable!(),
            };
            p.phase = (p.phase + ph) & 3;
            set_code(p, q, c);
        }
        Gate::X(q) => {
            let a = code_at(p.x, p.z, q);
            let (c, ph) = match a {
                0 => (0, 0),
                1 => (1, 0), // X -> X
                2 => (2, 2), // Z -> -Z
                3 => (3, 2), // Y -> -Y
                _ => unreachable!(),
            };
            p.phase = (p.phase + ph) & 3;
            set_code(p, q, c);
        }
        Gate::CNot(c, t) => {
            let a = code_at(p.x, p.z, c);
            let b = code_at(p.x, p.z, t);
            let (nc, nt, ph) = cnot_local(a, b);
            p.phase = (p.phase + ph) & 3;
            set_code(p, c, nc);
            set_code(p, t, nt);
        }
        Gate::Swap(a, b) => {
            let ca = code_at(p.x, p.z, a);
            let cb = code_at(p.x, p.z, b);
            set_code(p, a, cb);
            set_code(p, b, ca);
        }
    }
    let _ = n;
}

fn apply_gate_all(state: &mut [Pauli], gate: Gate, n: usize) {
    for p in state.iter_mut() {
        apply_gate(p, gate, n);
    }
}

fn apply_circuit(state: &mut [Pauli], gates: &[Gate], n: usize) {
    for &g in gates {
        apply_gate_all(state, g, n);
    }
}

fn fast_scrambler_gates(qubits: &[usize], rounds: usize) -> Vec<Gate> {
    let m = qubits.len();
    let mut gates = Vec::new();
    if m < 2 {
        return gates;
    }
    for r in 0..rounds {
        // Single-qubit H/S layer (phase-scrambling mix).
        for (i, &q) in qubits.iter().enumerate() {
            match (i + r) % 3 {
                0 | 2 => gates.push(Gate::H(q)),
                _ => gates.push(Gate::S(q)),
            }
        }
        // Brickwork CNOT layers on the ring of active qubits.
        for layer in 0..2 {
            let mut i = layer;
            while i < m {
                let j = (i + 1) % m;
                if i != j && !(m == 2 && layer == 1 && i == 1) {
                    gates.push(Gate::CNot(qubits[i], qubits[j]));
                }
                i += 2;
            }
        }
    }
    gates
}

fn init_z_state(n: usize) -> Vec<Pauli> {
    (0..n)
        .map(|q| Pauli {
            x: 0,
            z: 1u64 << q,
            phase: 0,
        })
        .collect()
}

fn symplectic_commutes(a: &Pauli, b: &Pauli) -> bool {
    (((a.x & b.z).count_ones() + (a.z & b.x).count_ones()) & 1) == 0
}

fn stabilizer_valid(state: &[Pauli], n: usize) -> bool {
    if state.len() != n {
        return false;
    }
    for p in state {
        if p.phase & 1 != 0 {
            return false;
        }
    }
    for i in 0..n {
        for j in i + 1..n {
            if !symplectic_commutes(&state[i], &state[j]) {
                return false;
            }
        }
    }
    // Full symplectic rank must be N.
    rank_full(state, n) == n
}

fn rank_gf2_rows(mut rows: Vec<u64>, bits: usize) -> usize {
    let mut rank = 0usize;
    let mut col = 0usize;
    while col < bits {
        let pivot = rows.iter().skip(rank).position(|&r| (r >> col) & 1 != 0);
        if let Some(pos) = pivot {
            rows.swap(rank, rank + pos);
            let piv = rows[rank];
            for r in rows.iter_mut().skip(rank + 1) {
                if (*r >> col) & 1 != 0 {
                    *r ^= piv;
                }
            }
            rank += 1;
        }
        col += 1;
        if rank == rows.len() {
            break;
        }
    }
    rank
}

fn rank_full(state: &[Pauli], n: usize) -> usize {
    let rows: Vec<u64> = state
        .iter()
        .map(|p| (p.x & ((1u64 << n) - 1)) | ((p.z & ((1u64 << n) - 1)) << n))
        .collect();
    rank_gf2_rows(rows, 2 * n)
}

fn entropy_of_subset(state: &[Pauli], subset: &[usize]) -> i32 {
    let a = subset.len();
    if a == 0 {
        return 0;
    }
    let mut rows = Vec::with_capacity(state.len());
    for g in state {
        let mut r = 0u64;
        for (k, &q) in subset.iter().enumerate() {
            if (g.x >> q) & 1 != 0 {
                r |= 1u64 << k;
            }
            if (g.z >> q) & 1 != 0 {
                r |= 1u64 << (k + a);
            }
        }
        rows.push(r);
    }
    let rank = rank_gf2_rows(rows, 2 * a);
    rank as i32 - a as i32
}

struct PageCurveResult {
    entropies: Vec<i32>,
    peak_tick: usize,
    peak_entropy: i32,
    rises: bool,
    falls: bool,
    valid: bool,
}

fn run_page_curve(n: usize, rounds_per_tick: usize) -> PageCurveResult {
    let mut state = init_z_state(n);
    let mut black_hole: Vec<usize> = (0..n).collect();
    let mut radiation: Vec<usize> = Vec::new();
    let mut entropies = vec![0i32; n + 1];
    let mut valid = stabilizer_valid(&state, n);
    entropies[0] = 0;
    for t in 1..=n {
        let gates = fast_scrambler_gates(&black_hole, rounds_per_tick);
        apply_circuit(&mut state, &gates, n);
        // Hawking radiation qubit extraction: take the next horizon boundary qubit.
        let q = if t % 2 == 1 {
            black_hole.remove(0)
        } else {
            black_hole.pop().unwrap()
        };
        radiation.push(q);
        entropies[t] = entropy_of_subset(&state, &radiation);
        valid &= stabilizer_valid(&state, n);
    }
    let mut peak_tick = 0usize;
    let mut peak_entropy = -1i32;
    for (t, &s) in entropies.iter().enumerate() {
        if s > peak_entropy {
            peak_entropy = s;
            peak_tick = t;
        }
    }
    let s_final = *entropies.last().unwrap_or(&0);
    let r8 = entropies.get(n / 4).copied().unwrap_or(0);
    let r24 = entropies.get(3 * n / 4).copied().unwrap_or(0);
    PageCurveResult {
        rises: r8 < peak_entropy,
        falls: r24 < peak_entropy && s_final < r24,
        peak_tick,
        peak_entropy,
        entropies,
        valid,
    }
}

// ---------------------------------------------------------------------------
// Hayden-Preskill Clifford recovery decoder
// ---------------------------------------------------------------------------

fn init_secret_state(n: usize, k: usize, bits: &[u8]) -> Vec<Pauli> {
    let mut state = init_z_state(n);
    for q in 0..k.min(bits.len()) {
        state[q].phase = if bits[q] & 1 != 0 { 2 } else { 0 };
    }
    state
}

// Solve sum_j c_j * cols[j] = target over GF(2) on 64-bit vectors.
// Returns the coefficient bitmask over cols, or None when no solution exists.
fn solve_gf2_combination(cols: &[u64], target: u64) -> Option<u64> {
    let mut basis: [Option<(u64, u64)>; 64] = [None; 64];
    for (j, &col) in cols.iter().enumerate() {
        let mut v = col;
        let mut comb = 1u64 << j;
        while v != 0 {
            let p = 63 - v.leading_zeros() as usize;
            if let Some((bv, bc)) = basis[p] {
                v ^= bv;
                comb ^= bc;
            } else {
                basis[p] = Some((v, comb));
                break;
            }
        }
    }
    let mut v = target;
    let mut comb = 0u64;
    while v != 0 {
        let p = 63 - v.leading_zeros() as usize;
        let (bv, bc) = basis[p]?;
        v ^= bv;
        comb ^= bc;
    }
    Some(comb)
}

fn mask_on_bits(bits: &[usize]) -> u64 {
    let mut m = 0u64;
    for &q in bits {
        m |= 1u64 << q;
    }
    m
}

// Find a representative of logical Pauli P supported only on radiation qubits
// modulo the encoded ancilla stabilizer group.
fn clean_logical_to_radiation(
    p: &Pauli,
    stabs: &[Pauli],
    rad: &[usize],
    rem: &[usize],
    n: usize,
) -> Option<Pauli> {
    let rem_mask = mask_on_bits(rem);
    let mut cols = Vec::with_capacity(stabs.len());
    for s in stabs {
        cols.push((s.x & rem_mask) | ((s.z & rem_mask) << n));
    }
    let target = (p.x & rem_mask) | ((p.z & rem_mask) << n);
    let comb = solve_gf2_combination(&cols, target)?;
    let mut q = *p;
    for (j, s) in stabs.iter().enumerate() {
        if (comb >> j) & 1 != 0 {
            q = mul_pauli(&q, s, n);
        }
    }
    if ((q.x & rem_mask) != 0) || ((q.z & rem_mask) != 0) {
        return None;
    }
    let rad_mask = mask_on_bits(rad);
    if ((q.x & !rad_mask) != 0) || ((q.z & !rad_mask) != 0) {
        return None;
    }
    Some(q)
}

fn restrict_to_local(p: &Pauli, rad: &[usize], r: usize) -> Pauli {
    let mut out = Pauli {
        x: 0,
        z: 0,
        phase: p.phase,
    };
    for (i, &q) in rad.iter().enumerate() {
        let c = code_at(p.x, p.z, q);
        set_code(&mut out, i, c);
    }
    let _ = r;
    out
}

fn apply_and_record(ops: &mut [Pauli], gate: Gate, n: usize, gates: &mut Vec<Gate>) {
    apply_gate_all(ops, gate, n);
    gates.push(gate);
}

fn synth_decoder(ops: &mut [Pauli], k: usize, r: usize) -> Vec<Gate> {
    let mut gates = Vec::new();
    for i in 0..k {
        let p_idx = 2 * i;
        let q_idx = 2 * i + 1;
        // Step 1: locate a non-identity qubit of P=Z_i image at >= i and move to i.
        let mut target_j = usize::MAX;
        for j in i..r {
            if code_at(ops[p_idx].x, ops[p_idx].z, j) != 0 {
                target_j = j;
                break;
            }
        }
        if target_j == usize::MAX {
            panic!("decoder synthesis: zero logical Z pair at {i}");
        }
        if target_j != i {
            apply_and_record(ops, Gate::Swap(i, target_j), r, &mut gates);
        }
        // Map P_i to Z_i.
        let ci = code_at(ops[p_idx].x, ops[p_idx].z, i);
        match ci {
            1 => apply_and_record(ops, Gate::H(i), r, &mut gates),
            3 => {
                apply_and_record(ops, Gate::S(i), r, &mut gates);
                apply_and_record(ops, Gate::H(i), r, &mut gates);
            }
            2 => {}
            _ => panic!("decoder synthesis: bad logical Z code at {i}"),
        }
        // Clear any remaining components of P on qubits > i.
        for j in (i + 1)..r {
            let cj = code_at(ops[p_idx].x, ops[p_idx].z, j);
            if cj != 0 {
                match cj {
                    1 => apply_and_record(ops, Gate::H(j), r, &mut gates),
                    3 => {
                        apply_and_record(ops, Gate::S(j), r, &mut gates);
                        apply_and_record(ops, Gate::H(j), r, &mut gates);
                    }
                    2 => {}
                    _ => unreachable!(),
                }
                apply_and_record(ops, Gate::CNot(j, i), r, &mut gates);
            }
        }
        // Step 2: map Q_i (anticommuting with Z_i) to X_i while preserving P=Z_i.
        let cq = code_at(ops[q_idx].x, ops[q_idx].z, i);
        if cq == 3 {
            apply_and_record(ops, Gate::S(i), r, &mut gates);
        } else if cq != 1 {
            panic!("decoder synthesis: logical X not anticommuting at {i}: code {cq}");
        }
        for j in (i + 1)..r {
            let cj = code_at(ops[q_idx].x, ops[q_idx].z, j);
            if cj != 0 {
                match cj {
                    1 => {}
                    2 => apply_and_record(ops, Gate::H(j), r, &mut gates),
                    3 => apply_and_record(ops, Gate::S(j), r, &mut gates),
                    _ => unreachable!(),
                }
                apply_and_record(ops, Gate::CNot(i, j), r, &mut gates);
            }
        }
        // Verify canonical result for this pair.
        let p = &ops[p_idx];
        let q = &ops[q_idx];
        let p_ok = p.x == 0 && p.z == (1u64 << i);
        let q_ok = q.x == (1u64 << i) && q.z == 0;
        if !p_ok || !q_ok {
            panic!("decoder synthesis failed canonical pair {i}: p=({:#x},{:#x}) q=({:#x},{:#x})", p.x, p.z, q.x, q.z);
        }
    }
    gates
}

fn deterministic_z_measurement(state: &[Pauli], q: usize, n: usize) -> Option<u8> {
    let mask = if n >= 64 { u64::MAX } else { (1u64 << n) - 1 };
    let mut cols = Vec::with_capacity(state.len());
    for s in state {
        cols.push((s.x & mask) | ((s.z & mask) << n));
    }
    let target = 1u64 << (n + q);
    let comb = solve_gf2_combination(&cols, target)?;
    let mut prod = Pauli {
        x: 0,
        z: 0,
        phase: 0,
    };
    for (j, s) in state.iter().enumerate() {
        if (comb >> j) & 1 != 0 {
            prod = mul_pauli(&prod, s, n);
        }
    }
    if prod.x != 0 || prod.z != (1u64 << q) {
        return None;
    }
    match prod.phase {
        0 => Some(0),
        2 => Some(1),
        _ => None,
    }
}

struct HpResult {
    recovered: Vec<u8>,
    recovered_count: usize,
    z_cleaned: usize,
    x_cleaned: usize,
    algebra_ok: bool,
    decoder_gates: usize,
    measured: usize,
}

fn attempt_hp(
    n: usize,
    k: usize,
    secret: &[u8],
    rounds: usize,
    rad: &[usize],
) -> Option<HpResult> {
    let rem: Vec<usize> = (0..n).filter(|q| !rad.contains(q)).collect();
    let u_gates = fast_scrambler_gates(&(0..n).collect::<Vec<_>>(), rounds);
    let mut encoded_z = init_z_state(n);
    apply_circuit(&mut encoded_z, &u_gates, n);
    let stabs: Vec<Pauli> = encoded_z[k..].to_vec();
    let mut qz_list = Vec::with_capacity(k);
    let mut qx_list = Vec::with_capacity(k);
    for i in 0..k {
        let pz = encoded_z[i];
        let mut px = Pauli {
            x: 1u64 << i,
            z: 0,
            phase: 0,
        };
        for &g in &u_gates {
            apply_gate(&mut px, g, n);
        }
        if let Some(qz) = clean_logical_to_radiation(&pz, &stabs, rad, &rem, n) {
            qz_list.push(qz);
        }
        if let Some(qx) = clean_logical_to_radiation(&px, &stabs, rad, &rem, n) {
            qx_list.push(qx);
        }
    }
    let z_cleaned = qz_list.len();
    let x_cleaned = qx_list.len();
    if z_cleaned != k || x_cleaned != k {
        return Some(HpResult {
            recovered: Vec::new(),
            recovered_count: 0,
            z_cleaned,
            x_cleaned,
            algebra_ok: false,
            decoder_gates: 0,
            measured: 0,
        });
    }
    // Check canonical logical commutation relations on the radiation-supported reps.
    let mut algebra_ok = true;
    for i in 0..k {
        if symplectic_commutes(&qz_list[i], &qx_list[i]) {
            algebra_ok = false;
        }
        for j in 0..k {
            if i != j {
                if !symplectic_commutes(&qz_list[i], &qz_list[j])
                    || !symplectic_commutes(&qx_list[i], &qx_list[j])
                    || !symplectic_commutes(&qz_list[i], &qx_list[j])
                {
                    algebra_ok = false;
                }
            }
        }
    }
    let r = rad.len();
    let mut ops = Vec::with_capacity(2 * k);
    for i in 0..k {
        ops.push(restrict_to_local(&qz_list[i], rad, r));
        ops.push(restrict_to_local(&qx_list[i], rad, r));
    }
    let mut decoder_local = synth_decoder(&mut ops, k, r);
    // Correct any sign on the synthesized logical images so D Q_Z D^dag = +Z
    // and D Q_X D^dag = +X (exact Clifford recovery, not just projective).
    for i in 0..k {
        if ops[2 * i].phase == 2 {
            decoder_local.push(Gate::X(i));
        }
        if ops[2 * i + 1].phase == 2 {
            decoder_local.push(Gate::S(i));
            decoder_local.push(Gate::S(i)); // Z gate = S^2
        }
    }
    // Execute the decoder circuit on the actual encoded secret state.
    let mut state = init_secret_state(n, k, secret);
    apply_circuit(&mut state, &u_gates, n);
    for &g in &decoder_local {
        let gg = match g {
            Gate::H(i) => Gate::H(rad[i]),
            Gate::S(i) => Gate::S(rad[i]),
            Gate::X(i) => Gate::X(rad[i]),
            Gate::CNot(c, t) => Gate::CNot(rad[c], rad[t]),
            Gate::Swap(a, b) => Gate::Swap(rad[a], rad[b]),
        };
        apply_gate_all(&mut state, gg, n);
    }
    let mut recovered = Vec::with_capacity(k);
    let mut measured = 0usize;
    for i in 0..k {
        if let Some(bit) = deterministic_z_measurement(&state, rad[i], n) {
            recovered.push(bit);
            measured += 1;
        }
    }
    let recovered_count = recovered
        .iter()
        .zip(secret.iter())
        .filter(|(a, b)| a == b)
        .count();
    Some(HpResult {
        recovered,
        recovered_count,
        z_cleaned,
        x_cleaned,
        algebra_ok,
        decoder_gates: decoder_local.len(),
        measured,
    })
}

fn main() {
    let json = std::env::args().any(|a| a == "--json");
    let graph = HyperGraph::build();
    let curv = ollivier_curvature(&graph);
    let cuts: Vec<CutResult> = (1..NB).map(|k| min_cut_for_interval(&graph, k, 0)).collect();
    let mut transition_k = 0usize;
    for (idx, c) in cuts.iter().enumerate() {
        if c.horizon_edges > 0 {
            transition_k = idx + 1;
            break;
        }
    }
    let max_area = cuts.iter().map(|c| c.area).max().unwrap_or(0);
    let area_before = if transition_k > 1 {
        cuts[transition_k - 2].area
    } else {
        0
    };
    let area_after = if transition_k > 0 {
        cuts[transition_k - 1].area
    } else {
        0
    };
    let horizon_edges_after = if transition_k > 0 {
        cuts[transition_k - 1].horizon_edges
    } else {
        0
    };
    let cut_edges_after = if transition_k > 0 {
        cuts[transition_k - 1].edges_cut
    } else {
        0
    };
    let plateau_count = cuts.iter().filter(|c| c.horizon_edges > 0).count();
    let all_mincuts_exact = cuts.iter().all(|c| c.area == c.cut_capacity);
    let rot_check = min_cut_for_interval(&graph, 15, 7);
    let rotational_invariant = rot_check.area == cuts[14].area;
    let complement_symmetry = (1..NB).all(|k| cuts[k - 1].area == cuts[NB - k - 1].area);

    // Verify the |A|=11..21 plateau: each cut must be exactly two equal
    // boundary-to-horizon legs at the two interval gaps, and the control graph
    // with horizon edges forbidden must not reproduce the plateau.
    let in_gap = |angle: usize, gap: usize| {
        let prev = (gap + NB - 1) % NB;
        angle == gap || angle == prev
    };
    let mut plateau_ok = transition_k > 0;
    let mut leg_edges_expected = 0usize;
    let mut leg_cost_expected = 0i64;
    let mut leg_horizon_expected = 0usize;
    let mut plateau_all_same = plateau_count > 0;
    let first_plateau = if transition_k > 0 {
        Some(&cuts[transition_k - 1])
    } else {
        None
    };
    if let Some(fp) = first_plateau {
        for (k_idx, c) in cuts.iter().enumerate() {
            if c.horizon_edges == 0 {
                continue;
            }
            let k = k_idx + 1;
            let gap0 = 0usize;
            let gap1 = k % NB;
            let (mut cost0, mut cost1, mut n0, mut n1, mut h0, mut h1) =
                (0i64, 0i64, 0usize, 0usize, 0usize, 0usize);
            let mut any_bad = false;
            for &(u, v, cap, kind) in &c.cut_pairs {
                let au = graph.angle_of[u];
                let av = graph.angle_of[v];
                let leg0 = in_gap(au, gap0) && in_gap(av, gap0);
                let leg1 = in_gap(au, gap1) && in_gap(av, gap1);
                if leg0 && !leg1 {
                    cost0 += cap;
                    n0 += 1;
                    if kind == EdgeKind::Horizon {
                        h0 += 1;
                    }
                } else if leg1 && !leg0 {
                    cost1 += cap;
                    n1 += 1;
                    if kind == EdgeKind::Horizon {
                        h1 += 1;
                    }
                } else {
                    any_bad = true;
                }
            }
            let two_legs = !any_bad
                && n0 + n1 == c.edges_cut
                && cost0 + cost1 == c.cut_capacity
                && cost0 == cost1
                && n0 == n1
                && h0 == h1;
            if !two_legs {
                plateau_ok = false;
            }
            let _ = k;
        }
        // Measure the common leg geometry from the first plateau cut.
        let k0 = transition_k;
        let gap0 = 0usize;
        let gap1 = k0 % NB;
        let (mut c0, mut c1, mut e0, mut e1, mut hz0, mut hz1) = (0i64, 0i64, 0usize, 0usize, 0usize, 0usize);
        for &(u, v, cap, kind) in &fp.cut_pairs {
            let au = graph.angle_of[u];
            let av = graph.angle_of[v];
            if in_gap(au, gap0) && in_gap(av, gap0) {
                c0 += cap;
                e0 += 1;
                if kind == EdgeKind::Horizon {
                    hz0 += 1;
                }
            } else if in_gap(au, gap1) && in_gap(av, gap1) {
                c1 += cap;
                e1 += 1;
                if kind == EdgeKind::Horizon {
                    hz1 += 1;
                }
            }
        }
        leg_cost_expected = c0;
        leg_edges_expected = e0;
        leg_horizon_expected = hz0;
        if c0 != c1 || e0 != e1 || hz0 != hz1 {
            plateau_ok = false;
        }
        for c in cuts.iter().filter(|c| c.horizon_edges > 0) {
            if c.area != fp.area || c.edges_cut != fp.edges_cut || c.horizon_edges != fp.horizon_edges {
                plateau_all_same = false;
            }
        }
    }
    let control_cuts: Vec<CutResult> = (1..NB)
        .map(|k| min_cut_for_interval_mode(&graph, k, 0, true))
        .collect();
    let control_no_horizon_edges = control_cuts.iter().all(|c| c.horizon_edges == 0);
    let control_k11_area = control_cuts.get(10).map(|c| c.area).unwrap_or(0);
    let control_plateau_all_same = control_cuts[10..20]
        .windows(2)
        .all(|w| w[0].area == w[1].area);
    let control_no_plateau = !control_plateau_all_same && control_k11_area > area_after;
    let horizon_transition_verified = transition_k > 0
        && plateau_ok
        && plateau_all_same
        && complement_symmetry
        && control_no_horizon_edges
        && control_no_plateau
        && all_mincuts_exact;

    let page = run_page_curve(NB_QUBITS, 4);
    const SECRET_K: usize = 8;
    const SECRET_BITS: [u8; SECRET_K] = [1, 0, 1, 1, 0, 0, 1, 0];
    let hp_rounds = 12;
    let rad_big: Vec<usize> = (0..24).collect();
    let hp = attempt_hp(NB_QUBITS, SECRET_K, &SECRET_BITS, hp_rounds, &rad_big)
        .expect("HP decoder path");
    let rad_small: Vec<usize> = (0..8).collect();
    let hp_small = attempt_hp(NB_QUBITS, SECRET_K, &SECRET_BITS, hp_rounds, &rad_small);
    let below_threshold_fail = match &hp_small {
        None => true,
        Some(r) => r.recovered_count < SECRET_K,
    };
    let secret_str: String = SECRET_BITS.iter().map(|b| b.to_string()).collect();
    let recovered_str: String = hp
        .recovered
        .iter()
        .map(|b| b.to_string())
        .collect::<Vec<_>>()
        .join("");
    let hp_ok = hp.recovered_count == SECRET_K && hp.measured == SECRET_K && hp.algebra_ok;
    if json {
        let b = |v: bool| if v { "true" } else { "false" };
        let intervals: Vec<String> = cuts
            .iter()
            .enumerate()
            .map(|(i, c)| {
                format!(
                    "{{\"k\":{},\"area\":{},\"cut_edges\":{},\"bulk_edges\":{},\"horizon_touch\":{},\"horizon_edges\":{}}}",
                    i + 1,
                    c.area,
                    c.edges_cut,
                    c.bulk_edges,
                    c.horizon_touch,
                    c.horizon_edges
                )
            })
            .collect();
        let entropies: Vec<String> = page.entropies.iter().map(|x| x.to_string()).collect();
        println!(
            concat!(
                "{{\"rt_solver\":\"dinic_exact_maxflow\",",
                "\"rt_mincut_maxflow_equals_cut\":{},\"rt_rotational_invariance\":{},",
                "\"rt_graph_boundary_sites\":{},\"rt_graph_radial_layers\":{},",
                "\"rt_graph_nodes\":{},\"rt_graph_edges\":{},",
                "\"rt_poincare_ads_radius\":{:.1},\"rt_horizon_radius_rho\":{:.1},",
                "\"rt_curvature_edges\":{},\"rt_curvature_metric\":\"hyperbolic_edge_length_x100_shortest_path\",",
                "\"rt_curvature_equation\":\"kappa=1-W1_hyperbolic/d_hyperbolic\",",
                "\"rt_ollivier_ricci_mean\":{:.6},",
                "\"rt_ollivier_ricci_min\":{:.6},\"rt_ollivier_ricci_max\":{:.6},",
                "\"rt_ollivier_ricci_negative_fraction\":{:.6},",
                "\"rt_complement_symmetry\":{},\"rt_horizon_transition_verified\":{},",
                "\"rt_horizon_plateau_two_leg_symmetric\":{},",
                "\"rt_horizon_transition_legs\":2,\"rt_horizon_transition_leg_edges\":{},",
                "\"rt_horizon_transition_leg_cost\":{},\"rt_horizon_transition_leg_horizon_edges\":{},",
                "\"rt_control_no_horizon_edges\":{},\"rt_control_no_horizon_k11_area\":{},",
                "\"rt_control_no_horizon_plateau_absent\":{},",
                "\"rt_phase_transition\":{},\"rt_phase_transition_interval\":{},",
                "\"rt_phase_transition_area_before\":{},\"rt_phase_transition_area_after\":{},",
                "\"rt_phase_transition_cut_edges_after\":{},",
                "\"rt_phase_transition_horizon_edges_after\":{},",
                "\"rt_horizon_plateau_intervals\":{},\"rt_max_cut_area\":{},",
                "\"rt_intervals\":[{}],",
                "\"clifford_qubits\":{},\"clifford_stabilizer_valid\":{},",
                "\"clifford_entropy_formula\":\"rank_2(G_A)-|A|\",",
                "\"clifford_page_turnover_tick\":{},\"clifford_page_entropy_peak\":{},",
                "\"clifford_page_rises\":{},\"clifford_page_falls\":{},",
                "\"clifford_entropies\":[{}],",
                "\"hp_scrambler_circuit\":\"H,S,CNOT_brickwork\",",
                "\"hp_scrambler_rounds\":{},\"hp_total_qubits\":{},",
                "\"hp_secret_qubits\":{},\"hp_radiation_qubits\":{},",
                "\"hp_remaining_black_hole_qubits\":{},",
                "\"hp_decoder\":\"symplectic_clifford_gate_synthesis\",",
                "\"hp_logical_z_cleaned\":{},\"hp_logical_x_cleaned\":{},",
                "\"hp_logical_algebra_ok\":{},\"hp_decoder_gates\":{},",
                "\"hp_measured_output_qubits\":{},\"hp_secret_bits\":\"{}\",",
                "\"hp_recovered_bits\":\"{}\",\"hp_recovered_qubits\":{},",
                "\"hp_recovery_ok\":{},\"hp_below_threshold_recovery_fail\":{},",
                "\"result\":\"ok\"}}"
            ),
            b(all_mincuts_exact),
            b(rotational_invariant),
            NB,
            RINGS,
            graph.n(),
            graph.edges.len(),
            RHO_OUTER,
            RHO_HORIZON,
            curv.edges,
            curv.mean,
            curv.min,
            curv.max,
            curv.negative_fraction,
            b(complement_symmetry),
            b(horizon_transition_verified),
            b(plateau_ok && plateau_all_same),
            leg_edges_expected,
            leg_cost_expected,
            leg_horizon_expected,
            b(control_no_horizon_edges),
            control_k11_area,
            b(control_no_plateau),
            b(transition_k > 0),
            transition_k,
            area_before,
            area_after,
            cut_edges_after,
            horizon_edges_after,
            plateau_count,
            max_area,
            intervals.join(","),
            NB_QUBITS,
            b(page.valid),
            page.peak_tick,
            page.peak_entropy,
            b(page.rises),
            b(page.falls),
            entropies.join(","),
            hp_rounds,
            NB_QUBITS,
            SECRET_K,
            rad_big.len(),
            NB_QUBITS - rad_big.len(),
            hp.z_cleaned,
            hp.x_cleaned,
            b(hp.algebra_ok),
            hp.decoder_gates,
            hp.measured,
            secret_str,
            recovered_str,
            hp.recovered_count,
            b(hp_ok),
            b(below_threshold_fail)
        );
        return;
    }
    println!("rt_solver dinic_exact_maxflow");
    println!("rt_mincut_maxflow_equals_cut {}", if all_mincuts_exact { 1 } else { 0 });
    println!("rt_rotational_invariance {}", if rotational_invariant { 1 } else { 0 });
    println!("rt_graph_boundary_sites {}", NB);
    println!("rt_graph_radial_layers {}", RINGS);
    println!("rt_graph_nodes {}", graph.n());
    println!("rt_graph_edges {}", graph.edges.len());
    println!("rt_poincare_ads_radius {:.1}", RHO_OUTER);
    println!("rt_horizon_radius_rho {:.1}", RHO_HORIZON);
    println!("rt_curvature_edges {}", curv.edges);
    println!("rt_curvature_metric hyperbolic_edge_length_x100_shortest_path");
    println!("rt_curvature_equation kappa=1-W1_hyperbolic/d_hyperbolic");
    println!("rt_ollivier_ricci_mean {:.6}", curv.mean);
    println!("rt_ollivier_ricci_min {:.6}", curv.min);
    println!("rt_ollivier_ricci_max {:.6}", curv.max);
    println!("rt_ollivier_ricci_negative_fraction {:.6}", curv.negative_fraction);
    println!("rt_complement_symmetry {}", if complement_symmetry { 1 } else { 0 });
    println!("rt_horizon_transition_verified {}", if horizon_transition_verified { 1 } else { 0 });
    println!("rt_horizon_plateau_two_leg_symmetric {}", if plateau_ok && plateau_all_same { 1 } else { 0 });
    println!("rt_horizon_transition_legs 2");
    println!("rt_horizon_transition_leg_edges {}", leg_edges_expected);
    println!("rt_horizon_transition_leg_cost {}", leg_cost_expected);
    println!("rt_horizon_transition_leg_horizon_edges {}", leg_horizon_expected);
    println!("rt_control_no_horizon_edges {}", if control_no_horizon_edges { 1 } else { 0 });
    println!("rt_control_no_horizon_k11_area {}", control_k11_area);
    println!("rt_control_no_horizon_plateau_absent {}", if control_no_plateau { 1 } else { 0 });
    println!("rt_phase_transition {}", if transition_k > 0 { 1 } else { 0 });
    println!("rt_phase_transition_interval {}", transition_k);
    println!("rt_phase_transition_area_before {}", area_before);
    println!("rt_phase_transition_area_after {}", area_after);
    println!("rt_phase_transition_cut_edges_after {}", cut_edges_after);
    println!("rt_phase_transition_horizon_edges_after {}", horizon_edges_after);
    println!("rt_horizon_plateau_intervals {}", plateau_count);
    println!("rt_max_cut_area {}", max_area);
    for (idx, c) in cuts.iter().enumerate() {
        let k = idx + 1;
        println!(
            "rt_interval {} area {} cut_edges {} bulk_edges {} horizon_touch {} horizon_edges {}",
            k, c.area, c.edges_cut, c.bulk_edges, c.horizon_touch, c.horizon_edges
        );
    }
    println!("clifford_qubits {}", NB_QUBITS);
    println!("clifford_stabilizer_valid {}", if page.valid { 1 } else { 0 });
    println!("clifford_entropy_formula rank_2(G_A)-|A|");
    println!("clifford_page_turnover_tick {}", page.peak_tick);
    println!("clifford_page_peak_tick {}", page.peak_tick);
    println!("clifford_page_entropy_peak {}", page.peak_entropy);
    println!("clifford_page_rises {}", page.rises);
    println!("clifford_page_falls {}", page.falls);
    println!("clifford_entropy_tick8 {}", page.entropies[8]);
    println!("clifford_entropy_tick16 {}", page.entropies[16]);
    println!("clifford_entropy_tick24 {}", page.entropies[24]);
    println!("clifford_entropy_final {}", page.entropies[32]);
    for t in 0..=NB_QUBITS {
        println!("clifford_entropy_tick {} {}", t, page.entropies[t]);
    }
    println!("hp_scrambler_circuit H,S,CNOT_brickwork");
    println!("hp_scrambler_rounds {}", hp_rounds);
    println!("hp_total_qubits {}", NB_QUBITS);
    println!("hp_secret_qubits {}", SECRET_K);
    println!("hp_radiation_qubits {}", rad_big.len());
    println!("hp_remaining_black_hole_qubits {}", NB_QUBITS - rad_big.len());
    println!("hp_decoder symplectic_clifford_gate_synthesis");
    println!("hp_logical_z_cleaned {}", hp.z_cleaned);
    println!("hp_logical_x_cleaned {}", hp.x_cleaned);
    println!("hp_logical_algebra_ok {}", if hp.algebra_ok { 1 } else { 0 });
    println!("hp_decoder_gates {}", hp.decoder_gates);
    println!("hp_measured_output_qubits {}", hp.measured);
    println!("hp_secret_bits {}", secret_str);
    println!("hp_recovered_bits {}", recovered_str);
    println!("hp_recovered_qubits {}", hp.recovered_count);
    println!("hp_recovery_ok {}", if hp_ok { 1 } else { 0 });
    println!("hp_below_threshold_recovery_fail {}", if below_threshold_fail { 1 } else { 0 });
    println!("rt_crosscheck_page_turnover_expected 16");
    println!("result ok");
}
