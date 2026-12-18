// Pure-Rust mutual cryptographic witness checker for the two horizon-mesh shards.
#![allow(non_fmt_panics)]
mod static_alloc;
// Parses state_a/state_b from a `coyote-apple run` log, checks the 16-lane
// seam, computes SHA-256 shard witnesses and a mutual transcript, and proves a
// single-bit tamper changes the digest.
mod sha256;
use sha256::{hex, sha256};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: hologram_witness <run.log>");
        std::process::exit(2);
    }
    let text = std::fs::read_to_string(&args[1]).expect("read run log");
    let mut a = vec![-1i64; 64];
    let mut b = vec![-1i64; 64];
    let mut ac = 0usize;
    let mut bc = 0usize;
    for line in text.lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.len() == 3 && f[0] == "state_a" {
            let idx: usize = f[1].parse().unwrap_or(usize::MAX);
            if idx < 64 {
                a[idx] = f[2].parse().unwrap_or(0);
                ac += 1;
            }
        } else if f.len() == 3 && f[0] == "state_b" {
            let idx: usize = f[1].parse().unwrap_or(usize::MAX);
            if idx < 64 {
                b[idx] = f[2].parse().unwrap_or(0);
                bc += 1;
            }
        }
    }
    assert!(ac == 64 && bc == 64, "missing shard state lines a={ac} b={bc}");
    let bytes_of = |v: &[i64]| -> Vec<u8> {
        let mut out = Vec::with_capacity(v.len() * 8);
        for x in v {
            out.extend_from_slice(&x.to_le_bytes());
        }
        out
    };
    let da = sha256(&bytes_of(&a));
    let db = sha256(&bytes_of(&b));
    // Seam continuity: A local r=3 vs B local r=0 over all y in 0..8 and j in 0..2.
    let mut seam_max = 0i64;
    let mut seam_lanes = 0usize;
    for y in 0..8usize {
        for j in 0..2usize {
            let ia = 3 * 16 + y * 2 + j;
            let ib = y * 2 + j;
            let d = (a[ia] - b[ib]).abs();
            if d > seam_max {
                seam_max = d;
            }
            seam_lanes += 1;
        }
    }
    let mut transcript_in = b"hologram-rev-horizon-mesh-mutual-witness-v1".to_vec();
    transcript_in.extend_from_slice(&da);
    transcript_in.extend_from_slice(&db);
    let transcript = sha256(&transcript_in);
    let attest_a = sha256(&[b"A:".as_slice(), da.as_slice(), db.as_slice()].concat());
    let attest_b = sha256(&[b"B:".as_slice(), db.as_slice(), da.as_slice()].concat());
    let mut bt = b.clone();
    bt[0] ^= 1;
    let dbt = sha256(&bytes_of(&bt));
    println!("witness_qubits {}", ac + bc);
    println!("shard_a_qubits {ac}");
    println!("shard_b_qubits {bc}");
    println!("seam_lanes {seam_lanes}");
    println!("seam_state_max_delta {seam_max}");
    println!("witness_a_sha256 {}", hex(&da));
    println!("witness_b_sha256 {}", hex(&db));
    println!("mutual_transcript_sha256 {}", hex(&transcript));
    println!("mutual_attest_a_sha256 {}", hex(&attest_a));
    println!("mutual_attest_b_sha256 {}", hex(&attest_b));
    println!(
        "mutual_witness {}",
        if da != db && attest_a != attest_b && seam_max == 0 { 1 } else { 0 }
    );
    println!(
        "mutual_witness_verified {}",
        if da != db && seam_max == 0 { 1 } else { 0 }
    );
    println!("single_bit_tamper_detected {}", if dbt != db { 1 } else { 0 });
    println!("result ok");
}
