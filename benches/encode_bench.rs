use criterion::{black_box, criterion_group, criterion_main, Criterion};
use turbo_b58::encode;
use bs58;
use base58::ToBase58;

fn bench_encode(c: &mut Criterion) {
    let input_32 = [0xffu8; 32];
    let mut output = [0u8; 128];

    let mut group_32 = c.benchmark_group("Encode 32 Bytes");
    group_32.bench_function("turbo-b58", |b| {
        b.iter(|| {
            encode(black_box(&input_32), black_box(&mut output)).unwrap()
        })
    });
    group_32.bench_function("bs58", |b| {
        b.iter(|| {
            bs58::encode(black_box(&input_32)).into_string()
        })
    });
    group_32.bench_function("base58", |b| {
        b.iter(|| {
            black_box(&input_32).to_base58()
        })
    });
    group_32.finish();

    let input_small = b"Hello World!";
    let mut group_small = c.benchmark_group("Encode Small");
    group_small.bench_function("turbo-b58", |b| {
        b.iter(|| {
            encode(black_box(input_small), black_box(&mut output)).unwrap()
        })
    });
    group_small.finish();
}

criterion_group!(benches, bench_encode);
criterion_main!(benches);
