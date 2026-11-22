/*
Portions Copyright 2021-2025 Technology Concepts & Design, Inc.

All rights reserved.

Use of this source code is governed by the PostgreSQL license that can be found in the LICENSE.md file.
*/

//! End-to-end benchmarks for the plrustc driver: process startup, parsing,
//! and the plrust lint passes over a fixture "user crate". This is the hot
//! path every PL/Rust function creation pays, measured without a PostgreSQL
//! server. Scope is driver + lints over dependency-free fixtures; it does
//! not measure a full user-crate build against pgrx.
//!
//! Measurement configuration is fixed for reproducibility: sample size 10,
//! warm-up 2s, measurement time 20s. See `perf/baseline.json` at the
//! repository root for the recorded baseline and `perf/run-perf.sh` for the
//! rerun/compare harness.

use criterion::{criterion_group, criterion_main, Criterion};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::time::Duration;

fn sysroot() -> &'static Path {
    static SYSROOT: OnceLock<PathBuf> = OnceLock::new();
    SYSROOT.get_or_init(|| {
        if let Ok(from_env) = std::env::var("PLRUST_PERF_SYSROOT") {
            return PathBuf::from(from_env);
        }
        let output = Command::new("rustup")
            .args(["run", "1.72.0", "rustc", "--print", "sysroot"])
            .output()
            .expect("rustup run 1.72.0 rustc --print sysroot");
        assert!(
            output.status.success(),
            "could not determine 1.72.0 sysroot"
        );
        PathBuf::from(String::from_utf8(output.stdout).unwrap().trim())
    })
}

fn fixture_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("benches")
        .join("fixtures")
}

fn out_dir() -> PathBuf {
    let dir = std::env::temp_dir().join("plrustc-perf-out");
    std::fs::create_dir_all(&dir).expect("create bench out dir");
    dir
}

/// Runs plrustc once over `fixture`, in user-crate mode so the plrust lint
/// passes and the restricted file loader are active. Panics on failure.
fn run_plrustc(crate_name: &str, fixture: &Path) {
    let sysroot = sysroot();
    let mut lib_path = sysroot.join("lib").to_string_lossy().into_owned();
    if let Ok(existing) = std::env::var("LD_LIBRARY_PATH") {
        lib_path = format!("{lib_path}:{existing}");
    }
    let status = Command::new(env!("CARGO_BIN_EXE_plrustc"))
        .env("LD_LIBRARY_PATH", lib_path)
        .env("PLRUSTC_USER_CRATE_NAME", crate_name)
        .env(
            "PLRUSTC_USER_CRATE_ALLOWED_SOURCE_PATHS",
            fixture_dir().to_string_lossy().into_owned(),
        )
        .arg(fixture)
        .args(["--crate-name", crate_name])
        .args(["--crate-type", "rlib"])
        .args(["--edition", "2021"])
        .arg("--sysroot")
        .arg(sysroot)
        .args(["--emit", "metadata"])
        .arg("--out-dir")
        .arg(out_dir())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .expect("spawn plrustc");
    assert!(
        status.success(),
        "plrustc failed on fixture {}",
        fixture.display()
    );
}

fn bench_plrustc(c: &mut Criterion) {
    // Fail fast with a clear message if the driver or fixtures are broken,
    // instead of timing a failing invocation.
    run_plrustc("perf_fixture_small", &fixture_dir().join("small.rs"));
    run_plrustc("perf_fixture_large", &fixture_dir().join("large.rs"));

    c.bench_function("plrustc_compile_small", |b| {
        b.iter(|| run_plrustc("perf_fixture_small", &fixture_dir().join("small.rs")));
    });
    c.bench_function("plrustc_compile_large", |b| {
        b.iter(|| run_plrustc("perf_fixture_large", &fixture_dir().join("large.rs")));
    });
}

fn config() -> Criterion {
    Criterion::default()
        .sample_size(10)
        .warm_up_time(Duration::from_secs(2))
        .measurement_time(Duration::from_secs(20))
}

criterion_group!(name = benches; config = config(); targets = bench_plrustc);
criterion_main!(benches);
