# fast-b58

`fast-b58` is a high-performance, zero-allocation, and portable Base58 codec for Rust. It is designed to be significantly faster than existing crates while maintaining a simple and safe API.

## Features

- **Blazing Fast**: Up to 7.5x faster than `bs58` and orders of magnitude faster than `base58`.
- **Zero Allocation**: Encodes and decodes directly into provided buffers.
- **Portable**: Pure Rust implementation with no dependencies.
- **Custom Alphabets**: Supports any 58-character alphabet (Bitcoin is the default).
- **Safe**: No `unsafe` code.

## Performance

The following benchmarks were conducted using Criterion, measuring the time to process 32 bytes (a common size for public keys and hashes).

### Decoding (32 Bytes)

| Library | Time | Slowdown vs `fast-b58` |
|---------|------|------------------------|
| **fast-b58** | **79.85 ns** | **1.0x** |
| `bs58` | 579.40 ns | ~7.5x slower |
| `base58` | 1.313 µs | ~16.4x slower |

### Encoding (32 Bytes)

| Library | Time | Slowdown vs `fast-b58` |
|---------|------|------------------------|
| **fast-b58** | **352.06 ns** | **1.0x** |
| `bs58` | 1.44 µs | ~4.1x slower |
| `base58` | 1.60 µs | ~4.5x slower |

*Benchmarks conducted on 32-byte inputs.*

## Usage

Add `fast-b58` to your `Cargo.toml`:

```toml
[dependencies]
fast-b58 = "0.1.0"
```

### Encoding

```rust
use fast_b58::encode;

let input = b"Hello World!";
let mut output = [0u8; 64];
let len = encode(input, &mut output).unwrap();

assert_eq!(&output[..len], b"2NEpo7TZRRrLZSi2U");
```

### Decoding

```rust
use fast_b58::decode;

let input = b"2NEpo7TZRRrLZSi2U";
let mut output = [0u8; 64];
let len = decode(input, &mut output).unwrap();

assert_eq!(&output[..len], b"Hello World!");
```

### Custom Alphabets

```rust
use fast_b58::{encode_with_alphabet, alphabet::BITCOIN};

let input = b"Hello World!";
let mut output = [0u8; 64];
// You can define your own Alphabet or use BITCOIN
let len = encode_with_alphabet(input, &mut output, &BITCOIN).unwrap();
```

## License

This project is licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.
