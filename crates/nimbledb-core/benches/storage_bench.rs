//! Storage engine benchmarks — Phase 1 stub.
//!
//! ## Phase 1 TODOs
//! - [ ] Page serialization/deserialization round-trip
//! - [ ] BufferPool fetch cache-hit / cache-miss
//! - [ ] B-Tree insert / point lookup / range scan

use criterion::{criterion_group, criterion_main, Criterion};

fn bench_dummy(c: &mut Criterion) {
    c.bench_function("dummy", |b| b.iter(|| 1 + 1));
}

criterion_group!(benches, bench_dummy);
criterion_main!(benches);
