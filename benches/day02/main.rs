use criterion::{Criterion, black_box, criterion_group, criterion_main};

#[path = "../../src/bin/day02.rs"]
mod day02;

pub fn criterion_benchmark(c: &mut Criterion) {
    c.bench_function("day 02", |b| b.iter(|| day02::solve(black_box(day02::INPUT))));
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);

