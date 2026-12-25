# perceptual-pdq

PDQ image hashing in Rust with eight orientations and a minimum quality score.

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/perceptual-pdq.git perceptual-pdq
```

```rust
use perceptual_pdq::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = perceptual_pdq::hash(&image).unwrap();
```

Pass one decoded `Rgb` image with each dimension between 1 and 1024 pixels. Supply exactly `width * height * 3` bytes of packed RGB8 in row-major order, with orientation already applied.

The `Vec<String>` is empty for quality scores below 50. Otherwise it contains eight 256-bit hexadecimal hashes. Compare one image’s original against all orientations of the other and take the smallest Hamming distance.

The original comes first, followed by rotations of 90°, 180° and 270° and reflections across the X axis, Y axis, diagonal and antidiagonal. A side shorter than five pixels gives a quality score of zero.

## Development

Run `cargo test --all-features` with Rust 1.90 or later. This library can be built and used independently of PhotoPrism.

## References

- <https://github.com/facebook/ThreatExchange/tree/6f969578753cb3b772f2cf0005584d7c90beac16>

## Origin and license

Extracted from the Rust similarity implementation in `3esmit/photoprism` at `cf2593cf24a7f5633393ce2afda87690086749eb`. See [AGPL-3.0-or-later](LICENSE).
