#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

pub use perceptual_core::Rgb;

mod algorithm;
pub use algorithm::features;

/// Fingerprint a packed RGB8 image with 1 to 1024 pixels on each axis.
pub fn hash(image: &Rgb<'_>) -> Result<Vec<String>, &'static str> {
    image.validate()?;
    Ok(algorithm::hash(image))
}

/// Match the eight C++ ThreatExchange orientations with single-precision RGB
/// conversion. Use [`hash`] for indexes built with the pdqhash Python binding.
pub fn hash_threat_exchange(image: &Rgb<'_>) -> Result<Vec<String>, &'static str> {
    image.validate()?;
    Ok(algorithm::threat_exchange(image))
}

#[test]
fn rejects_incomplete_rgb_data() {
    let frame = Rgb {
        width: 1,
        height: 1,
        pixels: &[0, 1],
    };
    assert!(hash(&frame).is_err());
}

#[test]
fn native_and_python_rgb_rounding_are_distinct() {
    let pixels: Vec<_> = (0..64 * 64)
        .flat_map(|i| {
            let x = i % 64;
            [(13 * x) as u8, (5 * x) as u8, 0]
        })
        .collect();
    let image = Rgb {
        width: 64,
        height: 64,
        pixels: &pixels,
    };

    let hashes = hash_threat_exchange(&image).unwrap();
    assert_eq!(hashes.len(), 8);
    assert_eq!(
        hashes[0],
        "2eb4b949614b65ad12906d9c673bd3c39b7bb325c592b24cbb363c276b091896"
    );
    assert_eq!(
        hash(&image).unwrap()[0],
        "4db4b0b4d258b8b5eccc6369b82b99b4252db0d91626bb3bc91b499fc91e6c29"
    );
    assert!(hash_threat_exchange(&Rgb {
        pixels: &[],
        ..image
    })
    .is_err());
}
