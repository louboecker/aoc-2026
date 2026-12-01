use criterion::{Criterion, black_box, criterion_group, criterion_main};

#[path = "../../src/bin/day01.rs"]
mod day01;

pub fn criterion_benchmark(c: &mut Criterion) {
    c.bench_function("day 01", |b| b.iter(|| day01::solve(black_box(day01::INPUT))));
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);

