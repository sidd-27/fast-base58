use criterion::{black_box, criterion_group, criterion_main, Criterion};
use turbo_b58::{encode, decode};
use bs58;
use base58::FromBase58;

fn bench_decode(c: &mut Criterion) {
    // 32 bytes (256-bit all ones)
    let input_large = [0xffu8; 32];
    let mut large_b58 = [0u8; 128];
    let len = encode(&input_large, &mut large_b58).unwrap();
    let large_b58_str = &large_b58[..len];
    let mut output = [0u8; 128];

    let mut group_32 = c.benchmark_group("Decode 32 Bytes");
    group_32.bench_function("turbo-b58", |b| {
        b.iter(|| {
            decode(black_box(large_b58_str), black_box(&mut output)).unwrap()
        })
    });
    group_32.bench_function("bs58", |b| {
        b.iter(|| {
            bs58::decode(black_box(large_b58_str)).into_vec().unwrap()
        })
    });
    group_32.bench_function("base58", |b| {
        b.iter(|| {
            std::str::from_utf8(black_box(large_b58_str)).unwrap().from_base58().unwrap()
        })
    });
    group_32.finish();

    let input_small = b"2NEpo7TZRRrLZSi2U";
    let mut group_small = c.benchmark_group("Decode Small");
    group_small.bench_function("turbo-b58", |b| {
        b.iter(|| {
            decode(black_box(input_small), black_box(&mut output)).unwrap()
        })
    });
    group_small.finish();
}

criterion_group!(benches, bench_decode);
criterion_main!(benches);
