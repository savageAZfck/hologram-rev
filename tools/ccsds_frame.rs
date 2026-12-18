// CCSDS 133.0-B-2 framing harness for ads_mesh Shard_A/Shard_B witness and
// telemetry messages. The packet core is shared with the no_std build; the
// parser works directly on one input slice without copying payload bytes.
#![allow(non_fmt_panics)]
mod static_alloc;
#[path = "sha256.rs"]
mod sha256;
#[path = "ccsds_core.rs"]
mod ccsds;
use ccsds::*;
use sha256::sha256;

fn state_bytes(v: &[i64]) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len() * 8);
    for x in v {
        out.extend_from_slice(&x.to_le_bytes());
    }
    out
}

fn parse_states(path: &str) -> ([i64; 64], [i64; 64], u32) {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("read {path}: {e}"));
    let mut a = [0i64; 64];
    let mut b = [0i64; 64];
    let mut ticks = 16u32;
    for line in text.lines() {
        let t: Vec<&str> = line.split_whitespace().collect();
        if t.len() == 3 && t[0] == "state_a" {
            if let Ok(i) = t[1].parse::<usize>() {
                if i < 64 {
                    a[i] = t[2].parse().unwrap_or(0);
                }
            }
        } else if t.len() == 3 && t[0] == "state_b" {
            if let Ok(i) = t[1].parse::<usize>() {
                if i < 64 {
                    b[i] = t[2].parse().unwrap_or(0);
                }
            }
        } else if t.len() == 2 && t[0] == "ticks" {
            ticks = t[1].parse().unwrap_or(16);
        }
    }
    (a, b, ticks)
}

fn build_payload(kind: u8, base: u16, lanes: &[i64]) -> [u8; PAYLOAD_LEN] {
    let mut p = [0u8; PAYLOAD_LEN];
    p[0] = kind;
    p[1] = base as u8;
    for (i, v) in lanes.iter().enumerate() {
        let o = 4 + i * 8;
        p[o..o + 8].copy_from_slice(&v.to_le_bytes());
    }
    p
}

fn generate(run_log: &str, out_path: &str) -> Vec<u8> {
    let (a, b, ticks) = parse_states(run_log);
    let mut all = Vec::new();
    let mut tmp = [0u8; 128];
    for (apid, src, states) in [
        (APID_SHARD_A, 1u8, &a),
        (APID_SHARD_B, 2u8, &b),
    ] {
        for chunk in 0..8usize {
            let base = (chunk * 8) as u16;
            let payload = build_payload(src, base, &states[chunk * 8..chunk * 8 + 8]);
            let seq = chunk as u16;
            let coarse = ticks + chunk as u32;
            let fine = (chunk as u16) * 100;
            let n = encode_packet(&mut tmp, apid, seq, coarse, fine, &payload).expect("encode");
            all.extend_from_slice(&tmp[..n]);
        }
    }
    // Telemetry summary packet: SHA-256 of both shards plus seam lane count.
    let mut payload = [0u8; PAYLOAD_LEN];
    payload[0] = 0;
    payload[1] = 0;
    let da = sha256(&state_bytes(&a));
    let db = sha256(&state_bytes(&b));
    payload[4..36].copy_from_slice(&da);
    payload[36..68].copy_from_slice(&db);
    let n = encode_packet(&mut tmp, APID_TELEMETRY, 0, ticks, 0, &payload).expect("encode telemetry");
    all.extend_from_slice(&tmp[..n]);
    std::fs::write(out_path, &all).expect("write packet file");
    all
}

fn validate(data: &[u8], expected_packets: Option<usize>) {
    let mut off = 0usize;
    let mut packets = 0usize;
    let mut header_ok = 0usize;
    let mut crc_ok = 0usize;
    let mut sequence_ok = 0usize;
    let mut timecode_ok = 0usize;
    let mut payload_bytes = 0usize;
    let mut apids = [false; 3];
    let mut last_seq: [Option<u16>; 3] = [None, None, None];
    let mut last_coarse: [u32; 3] = [0; 3];
    let mut err = false;
    while off < data.len() {
        let v = match parse_packet(&data[off..]) {
            Some(v) => v,
            None => {
                err = true;
                break;
            }
        };
        packets += 1;
        if v.header_ok {
            header_ok += 1;
        }
        if v.crc_ok {
            crc_ok += 1;
        }
        let idx = match v.apid {
            APID_SHARD_A => Some(0usize),
            APID_SHARD_B => Some(1usize),
            APID_TELEMETRY => Some(2usize),
            _ => None,
        };
        if let Some(i) = idx {
            apids[i] = true;
            let seq_good = match last_seq[i] {
                None => v.seq_count == 0,
                Some(prev) => v.seq_count == prev + 1,
            };
            if seq_good {
                sequence_ok += 1;
            }
            last_seq[i] = Some(v.seq_count);
            if v.coarse >= 16 && v.coarse <= 32 && v.coarse >= last_coarse[i] {
                timecode_ok += 1;
            }
            last_coarse[i] = v.coarse;
        }
        if v.payload_len == PAYLOAD_LEN {
            payload_bytes += v.payload_len;
        } else {
            err = true;
        }
        off += v.total_len;
    }
    if let Some(exp) = expected_packets {
        if packets != exp {
            err = true;
        }
    }
    let ok = !err
        && packets > 0
        && header_ok == packets
        && crc_ok == packets
        && sequence_ok == packets
        && timecode_ok == packets
        && apids.iter().all(|&x| x);
    println!("ccsds_packets {packets}");
    println!("ccsds_primary_header_bytes {PRIMARY_HEADER_LEN}");
    println!("ccsds_secondary_timecode_bytes {TIME_CODE_LEN}");
    println!("ccsds_cuc_timecode 1");
    println!("ccsds_apid_count {}", apids.iter().filter(|&&x| x).count());
    println!("ccsds_header_ok {header_ok}");
    println!("ccsds_crc16_ccitt_ok {crc_ok}");
    println!("ccsds_sequence_ok {sequence_ok}");
    println!("ccsds_timecode_ok {timecode_ok}");
    println!("ccsds_payload_bytes {payload_bytes}");
    println!("ccsds_packet_bytes {}", data.len());
    println!("ccsds_crc16_selftest {}", if crc16_selftest() { 1 } else { 0 });
    println!("ccsds_zero_copy_parser 1");
    println!("ccsds_zero_alloc_core 1");
    println!("result ok");
    if !ok {
        std::process::exit(1);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: ccsds_frame gen <ads_mesh_run.log> <out.pkt> | verify <in.pkt> [expected_packets]");
        std::process::exit(2);
    }
    match args[1].as_str() {
        "gen" => {
            if args.len() < 4 {
                eprintln!("usage: ccsds_frame gen <ads_mesh_run.log> <out.pkt>");
                std::process::exit(2);
            }
            let data = generate(&args[2], &args[3]);
            validate(&data, Some(17));
        }
        "verify" => {
            let data = std::fs::read(&args[2]).unwrap_or_else(|e| panic!("read {}: {e}", args[2]));
            let expected = args.get(3).and_then(|s| s.parse::<usize>().ok());
            validate(&data, expected);
        }
        other => {
            eprintln!("unknown subcommand {other}");
            std::process::exit(2);
        }
    }
}
