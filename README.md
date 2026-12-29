# pdq

Version 0.1.0

PDQ image hashing in Rust with eight orientations and a minimum quality score.

| API | Reference | Median time saved | Speedup range | Rust faster | Exact matches |
| --- | --- | ---: | ---: | ---: | ---: |
| `hash` | pdqhash 0.2.9 | **75.17%** | 3.04×–7.09× | 5/5 | 5/5 |
| `hash_threat_exchange` | ThreatExchange | **52.04%** | 1.31×–2.32× | 5/5 | 5/5 |

Each case counts equally in the median. [See per-input timings and resource use](#performance).

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/rust-pdq.git --branch release/0.1 pdq
```

```rust
use pdq::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = pdq::hash(&image).unwrap();
```

Pass one decoded `Rgb` image with each dimension between 1 and 1024 pixels. Supply exactly `width * height * 3` bytes of packed RGB8 in row-major order, with orientation already applied.

The `Vec<String>` is empty for quality scores below 50. Otherwise it contains eight 256-bit hexadecimal hashes. Compare one image’s original against all orientations of the other and take the smallest Hamming distance.

The original comes first, followed by rotations of 90°, 180° and 270° and reflections across the X axis, Y axis, diagonal and antidiagonal. A side shorter than five pixels gives a quality score of zero.

Use `hash` for pdqhash 0.2.9 or `hash_threat_exchange` for the C++ ThreatExchange dihedral hashes. Both are pure Rust and apply the same quality cutoff. The binding rounds luminance after adding the three channels in double precision. The C++ profile uses single precision throughout. Choose the same function for indexing and lookup.

## Release builds

The [release workflow](.github/workflows/release.yml) builds and tests this package with Rust 1.90.0 on Linux and macOS (x86-64 and ARM64) and Windows (x86-64 MSVC). Pull requests and manual runs produce one archive per target in GitHub Actions.

Every target uses the same generated `Cargo.lock` for a given run. Each archive contains the source tree and lockfile in `source/`, the library and its Rust dependencies in `lib/`, and the compiler details in `rustc.txt`. Prebuilt `.rlib` files require the matching target and Rust toolchain. To rebuild from source, run `cargo build --release --locked --all-features` in `source/`.

Pushing a new tag matching the package version (for example, `v1.2.3` for version `1.2.3`) creates a draft GitHub release with all five archives and `SHA256SUMS` after all builds pass. Review the draft before publishing.

## Performance

Times are medians per call. Time saved is the difference between the reference and Rust times divided by the reference time. Speedup is the reference time divided by the Rust time. Values above 1× favor Rust.

### `hash` vs. pdqhash 0.2.9

| Input | Time vs. reference | Speedup | Rust (µs) | Reference (µs) |
| --- | ---: | ---: | ---: | ---: |
| 64×64 noise | **85.89% less** | 7.09× | 69.77 | 494.398 |
| 512×512 noise | **67.79% less** | 3.10× | 3,240.994 | 10,062.514 |
| 512×512 pattern | **67.08% less** | 3.04× | 3,337.08 | 10,136.271 |
| 640×480 noise | **76.49% less** | 4.25× | 3,653.514 | 15,537.716 |
| 1024×1024 noise | **75.17% less** | 4.03× | 15,111.277 | 60,866.593 |

### `hash_threat_exchange` vs. ThreatExchange

| Input | Time vs. reference | Speedup | Rust (µs) | Reference (µs) |
| --- | ---: | ---: | ---: | ---: |
| 64×64 noise | **52.51% less** | 2.11× | 68.366 | 143.963 |
| 512×512 noise | **52.04% less** | 2.09× | 3,009.205 | 6,274.455 |
| 512×512 pattern | **48.66% less** | 1.95× | 3,100.187 | 6,038.769 |
| 640×480 noise | **23.93% less** | 1.31× | 3,691.885 | 4,853.378 |
| 1024×1024 noise | **56.94% less** | 2.32× | 13,635.884 | 31,669.582 |

<details>
<summary>hash — latency, throughput, CPU, memory, allocations and I/O</summary>

Each row uses 51 warm Rust calls and 21 reference calls. CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations.

| Input | Rust p95 µs | Ref p95 µs | Rust calls/s |
| --- | ---: | ---: | ---: |
| 64×64 noise | 1312.4 | 6403.3 | 14,333 |
| 512×512 noise | 4030.9 | 14,014 | 308.5 |
| 512×512 pattern | 4485.6 | 12,264 | 299.7 |
| 640×480 noise | 4720.9 | 52,959 | 273.7 |
| 1024×1024 noise | 29,310 | 69,453 | 66.18 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 130.4 | 943.0 | 2.07 | 20.54 | 1.33 | 7.20 |
| 512×512 noise | 3217.0 | 10,525 | 4.79 | 27.34 | 2.15 | 10.22 |
| 512×512 pattern | 3151.3 | 10,175 | 4.66 | 27.26 | 2.08 | 10.22 |
| 640×480 noise | 4433.2 | 19,396 | 5.16 | 28.46 | 2.35 | 10.56 |
| 1024×1024 noise | 17,151 | 62,612 | 12.91 | 47.53 | 4.34 | 19.22 |

Each heap column is in bytes. The allocation counts separate new allocations and reallocations. Growth sums requests plus positive resize increments. Output is live heap held by the returned value.

| Input | Input B | First peak | Warm peak | Alloc / realloc | Growth | Output |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 12,288 | 33,024 | 33,024 | 20 / 16 | 33,984 | 704 |
| 512×512 noise | 786,432 | 2,099,200 | 2,099,200 | 20 / 16 | 2,100,160 | 704 |
| 512×512 pattern | 786,432 | 2,099,200 | 2,099,200 | 20 / 16 | 2,100,160 | 704 |
| 640×480 noise | 921,600 | 2,460,160 | 2,460,160 | 20 / 16 | 2,461,120 | 704 |
| 1024×1024 noise | 3,145,728 | 8,392,704 | 8,392,704 | 20 / 16 | 8,393,664 | 704 |

The first call includes lazy initialization. The last two columns count minor page faults and involuntary context switches across the CPU batch. The rate uses the supplied input bytes.

| Input | First µs | MiB/s | User µs | System µs | CPU use | Batch calls | Faults | Switches |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 180.2 | 168.0 | 130.4 | 0 | 100.00% | 716 | 0 | 0 |
| 512×512 noise | 3016.1 | 231.4 | 2202.9 | 1014.1 | 100.01% | 15 | 7215 | 0 |
| 512×512 pattern | 3355.5 | 224.7 | 2867.7 | 283.6 | 100.36% | 14 | 6734 | 0 |
| 640×480 noise | 4189.7 | 240.6 | 3141.2 | 1292.0 | 100.01% | 13 | 7397 | 0 |
| 1024×1024 noise | 13,833 | 198.5 | 11,705 | 5445.9 | 100.00% | 7 | 14119 | 0 |

Initial RSS includes the input. Private memory and the mapped stack are end-of-batch values. Retained bytes count live heap after dropping the first result, including any lazy tables.

| Input | Initial RSS MiB | End RSS MiB | Private MiB | Mapped stack KiB | Retained B |
| --- | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 1.75 | 2.07 | 1.29 | 132 | 0 |
| 512×512 noise | 2.62 | 2.89 | 2.11 | 132 | 0 |
| 512×512 pattern | 2.43 | 2.82 | 2.05 | 132 | 0 |
| 640×480 noise | 2.81 | 3.08 | 2.30 | 132 | 0 |
| 1024×1024 noise | 4.68 | 5.07 | 4.29 | 132 | 0 |

Disk traffic, block I/O operations and scheduling counters below cover the full CPU batch. Swap is measured at the end.

| Input | Read B | Write B | Blocks in / out | Major faults | Voluntary switches | Swap KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 pattern | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 640×480 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 1024×1024 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |

</details>

<details>
<summary>hash_threat_exchange — latency, throughput, CPU, memory, allocations and I/O</summary>

Each row uses 51 warm Rust calls and 21 reference calls. CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations.

| Input | Rust p95 µs | Ref p95 µs | Rust calls/s |
| --- | ---: | ---: | ---: |
| 64×64 noise | 390.6 | 287.0 | 14,627 |
| 512×512 noise | 4007.0 | 18,752 | 332.3 |
| 512×512 pattern | 4693.2 | 7436.8 | 322.6 |
| 640×480 noise | 5287.2 | 6811.4 | 270.9 |
| 1024×1024 noise | 18,448 | 37,551 | 73.34 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 79.53 | 171.4 | 2.18 | 1.86 | 1.45 | 7.20 |
| 512×512 noise | 3231.1 | 7546.0 | 4.66 | 4.48 | 2.12 | 10.22 |
| 512×512 pattern | 3274.3 | 6192.2 | 4.72 | 4.48 | 2.13 | 10.22 |
| 640×480 noise | 3363.1 | 5390.3 | 5.10 | 4.95 | 2.26 | 10.56 |
| 1024×1024 noise | 13,185 | 32,157 | 13.07 | 12.73 | 4.49 | 19.22 |

Each heap column is in bytes. The allocation counts separate new allocations and reallocations. Growth sums requests plus positive resize increments. Output is live heap held by the returned value.

| Input | Input B | First peak | Warm peak | Alloc / realloc | Growth | Output |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 12,288 | 33,024 | 33,024 | 20 / 16 | 33,984 | 704 |
| 512×512 noise | 786,432 | 2,099,200 | 2,099,200 | 20 / 16 | 2,100,160 | 704 |
| 512×512 pattern | 786,432 | 2,099,200 | 2,099,200 | 20 / 16 | 2,100,160 | 704 |
| 640×480 noise | 921,600 | 2,460,160 | 2,460,160 | 20 / 16 | 2,461,120 | 704 |
| 1024×1024 noise | 3,145,728 | 8,392,704 | 8,392,704 | 20 / 16 | 8,393,664 | 704 |

The first call includes lazy initialization. The last two columns count minor page faults and involuntary context switches across the CPU batch. The rate uses the supplied input bytes.

| Input | First µs | MiB/s | User µs | System µs | CPU use | Batch calls | Faults | Switches |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 132.9 | 171.4 | 79.53 | 0 | 100.00% | 731 | 0 | 1 |
| 512×512 noise | 3973.2 | 249.2 | 2946.8 | 284.2 | 99.99% | 16 | 7696 | 1 |
| 512×512 pattern | 3330.1 | 241.9 | 2991.2 | 283.1 | 100.01% | 16 | 7696 | 0 |
| 640×480 noise | 3600.8 | 238.1 | 2331.4 | 1031.7 | 100.00% | 13 | 7397 | 0 |
| 1024×1024 noise | 14,180 | 220.0 | 9519.7 | 3665.0 | 100.00% | 7 | 14119 | 0 |

Initial RSS includes the input. Private memory and the mapped stack are end-of-batch values. Retained bytes count live heap after dropping the first result, including any lazy tables.

| Input | Initial RSS MiB | End RSS MiB | Private MiB | Mapped stack KiB | Retained B |
| --- | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 1.88 | 2.18 | 1.40 | 132 | 0 |
| 512×512 noise | 2.43 | 2.86 | 2.07 | 132 | 0 |
| 512×512 pattern | 2.49 | 2.86 | 2.08 | 132 | 0 |
| 640×480 noise | 2.62 | 2.99 | 2.21 | 132 | 0 |
| 1024×1024 noise | 4.87 | 5.22 | 4.45 | 132 | 0 |

Disk traffic, block I/O operations and scheduling counters below cover the full CPU batch. Swap is measured at the end.

| Input | Read B | Write B | Blocks in / out | Major faults | Voluntary switches | Swap KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 pattern | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 640×480 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 1024×1024 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |

</details>

<details>
<summary>Measurement method</summary>

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process used one logical CPU. Different inputs could run concurrently.

Noise uses NumPy 2.3.5 with a fresh default_rng(51979) for each RGB size. The pattern combines gradients, XOR and products of pixel coordinates.

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. The CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable measures live heap bytes above the pre-call baseline. Input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the inputs and reference profiles shown.

</details>

## Implementation notes

The vertical box filter updates every column sum in one pass over contiguous rows. It adds incoming samples before subtracting outgoing ones, preserving single-precision rounding even for a one-pixel window. All eight orientations share one DCT, with transposition and sign changes applied to its coefficients.

### Lossless index storage

An index can store each 64-digit hexadecimal value as 32 bytes, halving the payload. Keep the original byte order and restore leading zeros when formatting the string. Preserve the sequence order and all associated metadata.

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- [ThreatExchange reference source](https://github.com/facebook/ThreatExchange/tree/6f969578753cb3b772f2cf0005584d7c90beac16)

## Origin and license

This Rust implementation is licensed under [AGPL-3.0-or-later](https://github.com/3esmit/rust-pdq/blob/main/LICENSE).
