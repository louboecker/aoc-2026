use criterion::{criterion_group, black_box, criterion_main, Criterion};

#[path = "../../src/bin/day04.rs"]
mod day04;

pub fn criterion_benchmark(c: &mut Criterion) {
    c.bench_function("day 04", |b| b.iter(|| day04::solve(black_box(day04::INPUT))));
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);

