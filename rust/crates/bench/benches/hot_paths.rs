// SPDX-License-Identifier: GPL-3.0-or-later
//! Criterion benchmarks for the C# baseline comparison (card V10-R0-04).
#![allow(missing_docs)]

use std::hint::black_box;

use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use fpm_bench::{make_fixture, scan_tree, scroll_model, sha256_file, walk_tree};

fn fixture() -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("temp dir");
    let payload = dir.path().join("payload.bin");
    std::fs::write(&payload, vec![b'h'; 1024 * 1024]).expect("payload");
    make_fixture(dir.path(), 50, 100, 256).expect("fixture");
    dir
}

fn bench_hot_paths(c: &mut Criterion) {
    let dir = fixture();
    let root = dir.path();
    let walk = walk_tree(root).expect("walk fixture");
    let scan = scan_tree(root, &["tmp"]).expect("scan fixture");
    assert_eq!(walk.files, scan.files);
    assert_eq!(scan.matched, 5000);

    let mut walk_group = c.benchmark_group("walk");
    walk_group.throughput(Throughput::Elements(walk.files));
    walk_group.bench_function("walk_fixture", |b| {
        b.iter(|| walk_tree(black_box(root)).expect("walk"));
    });
    walk_group.finish();

    let mut scan_group = c.benchmark_group("scan");
    scan_group.throughput(Throughput::Elements(scan.files));
    scan_group.bench_function("scan_fixture", |b| {
        b.iter(|| scan_tree(black_box(root), &["tmp"]).expect("scan"));
    });
    scan_group.finish();

    let payload = root.join("payload.bin");
    let mut hash_group = c.benchmark_group("hash");
    hash_group.throughput(Throughput::Bytes(1024 * 1024));
    hash_group.bench_with_input(BenchmarkId::new("sha256", "1MiB"), &payload, |b, path| {
        b.iter(|| sha256_file(black_box(path)).expect("hash"));
    });
    hash_group.finish();

    let mut scroll_group = c.benchmark_group("scroll_model");
    scroll_group.bench_function(BenchmarkId::new("rows_10000_px", 360), |b| {
        b.iter(|| scroll_model(black_box(10_000), black_box(900), black_box(360)));
    });
    scroll_group.finish();
}

criterion_group!(benches, bench_hot_paths);
criterion_main!(benches);
