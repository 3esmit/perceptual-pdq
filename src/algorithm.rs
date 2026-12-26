//! PDQ image and video frame fingerprints, compatible with pdqhash 0.2.9.
use crate::Rgb;
use perceptual_core::pixels::pack_hex;
use std::array;
use std::f64::consts::PI;
use std::sync::LazyLock;

pub fn hash(image: &Rgb<'_>) -> Vec<String> {
    let (variants, quality) = compute(image, Luma::Pdqhash);
    if quality >= 50 {
        variants
    } else {
        Vec::new()
    }
}

// Conversion precedes every filtering stage. Rounding can change the median.
#[derive(Clone, Copy)]
enum Luma {
    Pdqhash,
    ThreatExchange,
}

pub(crate) fn threat_exchange(image: &Rgb<'_>) -> Vec<String> {
    let (hashes, quality) = compute(image, Luma::ThreatExchange);
    if quality < 50 {
        Vec::new()
    } else {
        hashes
    }
}

fn compute(image: &Rgb<'_>, luma: Luma) -> (Vec<String>, i32) {
    if image.width.min(image.height) < 5 {
        return (vec!["0".repeat(64); 8], 0);
    }
    let samples = downsample(image, luma);
    let quality = quality(&samples);
    let coefficients = dct(&samples);
    (variants(&coefficients), quality)
}

fn native_luma(p: &[u8]) -> f32 {
    0.299_f32 * p[0] as f32 + 0.587_f32 * p[1] as f32 + 0.114_f32 * p[2] as f32
}

// Sliding box with clipped edges. A row uses one running sum, while a
// vertical pass updates all column sums together in contiguous memory.
// Add before subtracting even for a one-pixel window to preserve f32 rounding.
#[inline]
fn box_filter(src: &[f32], dst: &mut [f32], sums: &mut [f32]) {
    sums.fill(0.0);
    let stride = sums.len();
    let len = src.len() / stride;
    let window = len.div_ceil(128);
    let half = window / 2;
    for right in 0..len + half {
        if right < len {
            let row = &src[right * stride..][..stride];
            for (sum, value) in sums.iter_mut().zip(row) {
                *sum += value;
            }
        }
        if right >= window {
            let row = &src[(right - window) * stride..][..stride];
            for (sum, value) in sums.iter_mut().zip(row) {
                *sum -= value;
            }
        }
        if right >= half {
            let size = (right + 1).min(len) - (right + 1).saturating_sub(window);
            let row = &mut dst[(right - half) * stride..][..stride];
            for (out, sum) in row.iter_mut().zip(sums.iter()) {
                *out = *sum / size as f32;
            }
        }
    }
}

fn downsample(image: &Rgb<'_>, mode: Luma) -> [[f32; 64]; 64] {
    let (w, h) = (image.width, image.height);
    // The bindings convert the NumPy luma expression to f32 after addition.
    let mut luma: Vec<f32> = image
        .pixels
        .chunks_exact(3)
        .map(|p| match mode {
            Luma::Pdqhash => {
                (0.299 * p[0] as f64 + 0.587 * p[1] as f64 + 0.114 * p[2] as f64) as f32
            }
            Luma::ThreatExchange => native_luma(p),
        })
        .collect();
    let mut tmp = vec![0.0; w * h];
    let mut sums = vec![0.0; w];
    for _ in 0..2 {
        for (src, dst) in luma.chunks_exact(w).zip(tmp.chunks_exact_mut(w)) {
            box_filter(src, dst, &mut [0.0]);
        }
        box_filter(&tmp, &mut luma, &mut sums);
    }
    // Select the centers of the 64x64 cells, also when upsampling.
    array::from_fn(|y| {
        let row = (2 * y + 1) * h / 128 * w;
        array::from_fn(|x| luma[row + (2 * x + 1) * w / 128])
    })
}

fn quality(samples: &[[f32; 64]; 64]) -> i32 {
    let gradient = |a: f32, b: f32| ((a - b).abs() * 100.0 / 255.0) as i32;
    let mut total = 0;
    for row in samples {
        for pair in row.windows(2) {
            total += gradient(pair[0], pair[1]);
        }
    }
    for rows in samples.windows(2) {
        for x in 0..64 {
            total += gradient(rows[0][x], rows[1][x]);
        }
    }
    (total / 90).min(100)
}

// Only frequencies 1 through 16 in each direction contribute to PDQ.
static BASIS: LazyLock<[[f32; 64]; 16]> = LazyLock::new(|| {
    let scale = (2.0_f32 / 64.0).sqrt() as f64;
    array::from_fn(|i| {
        array::from_fn(|j| {
            let angle = PI / 128.0 * (i + 1) as f64 * (2 * j + 1) as f64;
            (scale * angle.cos()) as f32
        })
    })
});

fn dct(samples: &[[f32; 64]; 64]) -> [[f32; 16]; 16] {
    array::from_fn(|y| {
        let mut row = [0.0; 64];
        for (&weight, values) in BASIS[y].iter().zip(samples) {
            for (v, sample) in row.iter_mut().zip(values) {
                *v += weight * sample;
            }
        }
        array::from_fn(|x| row.iter().zip(&BASIS[x]).map(|(v, w)| v * w).sum())
    })
}

/// TMK pools the unthresholded coefficients of each 64×64 frame.
pub fn features(rgb: &[u8; 64 * 64 * 3]) -> [f32; 256] {
    // TMK receives 64×64 RGB frames and computes luminance entirely
    // in f32. The pdqhash binding instead passes f64 luma through a filter.
    let samples = array::from_fn(|y| {
        array::from_fn(|x| {
            let p = &rgb[(64 * y + x) * 3..];
            native_luma(p)
        })
    });
    let coefficients = dct(&samples);
    std::array::from_fn(|i| coefficients[i / 16][i % 16])
}

fn variants(dct: &[[f32; 16]; 16]) -> Vec<String> {
    // Reflections negate odd frequencies. Index 0 represents frequency 1.
    let transform = |transpose: bool, flip_y: bool, flip_x: bool| {
        let values: [f32; 256] = array::from_fn(|i| {
            let (y, x) = (i / 16, i % 16);
            let v = if transpose { dct[x][y] } else { dct[y][x] };
            if (flip_y && y % 2 == 0) ^ (flip_x && x % 2 == 0) {
                -v
            } else {
                v
            }
        });
        // PDQ takes the lower median, and pdqhash exports bit 255 first.
        let mut sorted = values;
        let median = *sorted.select_nth_unstable_by(127, f32::total_cmp).1;
        pack_hex(values.iter().rev().map(|&v| v > median))
    };
    vec![
        transform(false, false, false), // original
        transform(true, true, false),   // 90 degrees
        transform(false, true, true),   // 180 degrees
        transform(true, false, true),   // 270 degrees
        transform(false, true, false),  // reflect across X
        transform(false, false, true),  // reflect across Y
        transform(true, false, false),  // diagonal
        transform(true, true, true),    // antidiagonal
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dihedral_hashes_and_quality_cutoff_match_pdqhash() {
        // pdqhash.compute_dihedral on an RGB8 pattern with unequal box widths.
        let mut pixels = Vec::new();
        for y in 0..188 {
            for x in 0..317 {
                let rgb = [13 * x + 7 * y, (5 * x) ^ (17 * y), x * y + 19 * y];
                pixels.extend(rgb.map(|v| v as u8 / 13));
            }
        }
        let image = Rgb {
            width: 317,
            height: 188,
            pixels: &pixels,
        };
        assert_eq!(compute(&image, Luma::Pdqhash).1, 50);
        assert_eq!(
            hash(&image),
            [
                "f020aff77020f0adf021b8aa30006f75f000f577f020f7ff70210ffff0008fff",
                "9c80561dbffa45054505befa0005beaa5415fefad55dfefa0400feaa0011feba",
                "a555a70a25551a0a25550a026555c7df2555dbcf2555db6f2555a55f2555a55d",
                "ddf7fcbfffefefaf1550145055545450515454509d7c54505155545055555c58",
                "f020f3df7000effff021ff773000baaaf000affff020cfff7021f2aaf000f00a",
                "a57558f52555e5f5a555fdfd65553820a5552470255564f365755aa025555aa2",
                "dcf3b9fafffabefa450541554115415554154155fd7d4155141551554455595d",
                "c1550350eaaf10501450ebaf5550ebff0140abff0010abaf5155abff5554abff",
            ]
        );
        let cropped = Rgb {
            width: 317,
            height: 187,
            pixels: &pixels[..317 * 187 * 3],
        };
        assert_eq!(compute(&cropped, Luma::Pdqhash).1, 49);
        assert!(hash(&cropped).is_empty());
    }
}
