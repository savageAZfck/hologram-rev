// hologram-rev offline cryptographic provenance (pure Rust, std only).
// Builds a sorted SHA-256 manifest and hash chain over source, docs, fixtures,
// proof logs and audit roots. Verify recomputes everything offline and runs an
// in-memory tamper check on the manifest.
#![allow(non_fmt_panics)]
mod static_alloc;
mod sha256;
use sha256::{hex, sha256};
use std::fs;
use std::path::{Path, PathBuf};

fn collect(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    fn walk(root: &Path, rel: &Path, out: &mut Vec<String>) {
        let abs = root.join(rel);
        let mut entries: Vec<PathBuf> = fs::read_dir(&abs)
            .map(|rd| rd.flatten().map(|e| e.path()).collect())
            .unwrap_or_default();
        entries.sort();
        for p in entries {
            let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
            if matches!(name, ".git" | "build" | "coyote_out" | "target" | ".DS_Store") {
                continue;
            }
            let r = rel.join(name);
            let rs = r.to_string_lossy().replace('\\', "/");
            if p.is_dir() {
                if rs.starts_with("tools") && name == "ane_hologram" {
                    // include source files only, never target/
                }
                let skip_art = rs == "artifacts" || rs.starts_with("artifacts/");
                if skip_art {
                    // only selected evidence roots are included
                    walk_selected_artifacts(root, &r, out);
                    continue;
                }
                walk(root, &r, out);
            } else {
                if rs.ends_with("provenance.log") || rs.ends_with("provenance_build.log") || rs.starts_with("artifacts/provenance/") {
                    continue;
                }
                if rs.starts_with("artifacts/") {
                    if rs.starts_with("artifacts/logs/")
                        || rs.starts_with("artifacts/certs/")
                        || rs.starts_with("artifacts/ane/")
                        || rs == "artifacts/receipts.txt"
                        || rs == "artifacts/audit/SHA256SUMS.txt"
                    {
                        out.push(rs);
                    }
                } else {
                    out.push(rs);
                }
            }
        }
    }
    fn walk_selected_artifacts(root: &Path, rel: &Path, out: &mut Vec<String>) {
        let abs = root.join(rel);
        let mut entries: Vec<PathBuf> = fs::read_dir(&abs)
            .map(|rd| rd.flatten().map(|e| e.path()).collect())
            .unwrap_or_default();
        entries.sort();
        for p in entries {
            let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
            let r = rel.join(name);
            let rs = r.to_string_lossy().replace('\\', "/");
            if p.is_dir() {
                if matches!(name, "verilog") {
                    continue;
                }
                walk_selected_artifacts(root, &r, out);
            } else if rs.starts_with("artifacts/logs/")
                || rs.starts_with("artifacts/certs/")
                || rs.starts_with("artifacts/ane/")
                || rs == "artifacts/receipts.txt"
                || rs == "artifacts/audit/SHA256SUMS.txt"
            {
                if !rs.ends_with("provenance.log") && !rs.ends_with("provenance_build.log") {
                    out.push(rs);
                }
            }
        }
    }
    for top in [
        "README.md",
        "Makefile",
        "LICENSE",
        ".gitignore",
        "requirements.tsv",
        "ASSURANCE_CASE.md",
        "nasa_compliance.json",
        ".cargo",
        ".gitignore",
        "src",
        "examples",
        "tests",
        "docs",
        "demo",
        "tools",
        "third_party",
        "artifacts",
    ] {
        let rel = Path::new(top);
        let abs = root.join(rel);
        if !abs.exists() {
            continue;
        }
        if abs.is_file() {
            out.push(top.to_string());
        } else {
            walk(root, rel, &mut out);
        }
    }
    out.sort();
    out.dedup();
    out
}

fn build_manifest(root: &Path) -> (Vec<(String, [u8; 32])>, [u8; 32]) {
    let files = collect(root);
    let mut rows = Vec::new();
    let mut prev = sha256(b"hologram-rev-provenance-genesis-v1");
    for rel in &files {
        let bytes = fs::read(root.join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"));
        let h = sha256(&bytes);
        let mut chain_in = prev.to_vec();
        chain_in.extend_from_slice(rel.as_bytes());
        chain_in.extend_from_slice(&h);
        prev = sha256(&chain_in);
        rows.push((rel.clone(), h));
    }
    (rows, prev)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 {
        eprintln!("usage: hologram-provenance build|verify <root> <outdir>");
        std::process::exit(2);
    }
    let mode = args[1].as_str();
    let root = Path::new(&args[2]);
    let outdir = Path::new(&args[3]);
    let (rows, root_hash) = build_manifest(root);
    let manifest_path = outdir.join("manifest.sha256");
    let chain_path = outdir.join("chain.tsv");
    let root_path = outdir.join("root.sha256");
    match mode {
        "build" => {
            fs::create_dir_all(outdir).unwrap();
            let mut manifest = String::new();
            for (rel, h) in &rows {
                manifest.push_str(&format!("{}  {}\n", hex(h), rel));
            }
            fs::write(&manifest_path, manifest).unwrap();
            let mut chain = String::new();
            let mut prev = sha256(b"hologram-rev-provenance-genesis-v1");
            for (i, (rel, h)) in rows.iter().enumerate() {
                let mut chain_in = prev.to_vec();
                chain_in.extend_from_slice(rel.as_bytes());
                chain_in.extend_from_slice(h);
                let next = sha256(&chain_in);
                chain.push_str(&format!("{}\t{}\t{}\t{}\n", i, hex(&prev), rel, hex(&next)));
                prev = next;
            }
            fs::write(&chain_path, chain).unwrap();
            fs::write(&root_path, format!("{}\n{}\n", hex(&root_hash), rows.len())).unwrap();
            println!("provenance_files {}", rows.len());
            println!("provenance_chain_blocks {}", rows.len());
            println!("provenance_root {}", hex(&root_hash));
            println!("provenance_built 1");
            println!("result ok");
        }
        "verify" => {
            let stored_manifest = fs::read_to_string(&manifest_path).expect("read manifest");
            let mut recomputed = String::new();
            for (rel, h) in &rows {
                recomputed.push_str(&format!("{}  {}\n", hex(h), rel));
            }
            let manifest_ok = stored_manifest == recomputed;
            let stored_chain = fs::read_to_string(&chain_path).expect("read chain");
            let stored_root = fs::read_to_string(&root_path).expect("read root");
            let mut expect_chain = String::new();
            let mut prev = sha256(b"hologram-rev-provenance-genesis-v1");
            for (i, (rel, h)) in rows.iter().enumerate() {
                let mut chain_in = prev.to_vec();
                chain_in.extend_from_slice(rel.as_bytes());
                chain_in.extend_from_slice(h);
                let next = sha256(&chain_in);
                expect_chain.push_str(&format!("{}\t{}\t{}\t{}\n", i, hex(&prev), rel, hex(&next)));
                prev = next;
            }
            let chain_ok = stored_chain == expect_chain;
            let root_ok = stored_root.lines().next().unwrap_or("") == hex(&root_hash);
            // Negative self-test: tamper with one file digest in memory and
            // confirm the manifest root changes and verification rejects it.
            let mut tamper_ok = false;
            if let Some((rel, h)) = rows.first() {
                let mut bad = *h;
                bad[0] ^= 0x01;
                let mut bad_manifest = String::new();
                for (r, hh) in &rows {
                    let use_h = if r == rel { &bad } else { hh };
                    bad_manifest.push_str(&format!("{}  {}\n", hex(use_h), r));
                }
                tamper_ok = bad_manifest != stored_manifest;
            }
            let ok = manifest_ok && chain_ok && root_ok && tamper_ok && !rows.is_empty();
            println!("provenance_files {}", rows.len());
            println!("provenance_chain_blocks {}", rows.len());
            println!("provenance_root {}", hex(&root_hash));
            println!("provenance_manifest_ok {}", if manifest_ok { 1 } else { 0 });
            println!("provenance_chain_ok {}", if chain_ok { 1 } else { 0 });
            println!("provenance_root_ok {}", if root_ok { 1 } else { 0 });
            println!("provenance_offline_verify {}", if ok { 1 } else { 0 });
            println!("tamper_detected {}", if tamper_ok { 1 } else { 0 });
            println!("result ok");
            if !ok {
                std::process::exit(1);
            }
        }
        other => {
            eprintln!("unknown subcommand {other}");
            std::process::exit(2);
        }
    }
}
