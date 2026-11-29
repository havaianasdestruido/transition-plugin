use std::ffi::CStr;
use std::os::raw::{c_char, c_int};

#[no_mangle]
pub extern "C" fn RenderTransition(name: *const c_char, progress: f32, out_pixels: *mut u8) -> c_int {
    if name.is_null() || out_pixels.is_null() {
        return -1;
    }
    let c_str = unsafe { CStr::from_ptr(name) };
    let name_str = match c_str.to_str() {
        Ok(s) => s,
        Err(_) => return -2,
    };
    // Simple placeholder: fill with gradient based on progress
    // Real implementation would match name_str and compute per‑pixel math.
    let pixel_count = 1920 * 1080 * 4; // assume 1080p RGBA
    unsafe {
        for i in 0..pixel_count {
            let x: f32 = i as f32 * progress;
            // Bit-exact equivalent of `(x % 256.0) as u8`: scaling by 2^-8 / 2^8
            // only shifts the exponent (exact), and the subtraction is exact by
            // Sterbenz' lemma, avoiding a per-pixel libm `fmodf` loop/call and
            // allowing SIMD vectorization.
            let r = x - (x * (1.0f32 / 256.0f32)).trunc() * 256.0f32;
            *out_pixels.add(i) = r as u8;
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    fn reference_byte(i: usize, progress: f32) -> u8 {
        ((i as f32 * progress) % 256.0f32) as u8
    }

    #[test]
    fn output_matches_reference() {
        let pixel_count: usize = 1920 * 1080 * 4;
        let mut buf = vec![0u8; pixel_count];
        let name = CString::new("test").unwrap();
        let cases: &[f32] = &[
            0.0,
            0.5,
            1.0,
            -1.0,
            f32::from_bits(1),
            1e30,
            f32::INFINITY,
            f32::NAN,
        ];
        for &progress in cases {
            assert_eq!(RenderTransition(name.as_ptr(), progress, buf.as_mut_ptr()), 0);
            for (i, &actual) in buf.iter().enumerate() {
                assert_eq!(
                    actual,
                    reference_byte(i, progress),
                    "progress={} i={}",
                    progress,
                    i
                );
            }
        }
    }

    #[test]
    fn invalid_inputs_are_rejected() {
        let mut byte = 0u8;
        let name = CString::new("test").unwrap();
        assert_eq!(
            RenderTransition(std::ptr::null(), 0.5, &mut byte as *mut u8),
            -1
        );
        assert_eq!(
            RenderTransition(name.as_ptr(), 0.5, std::ptr::null_mut()),
            -1
        );
        let bad_utf8: [u8; 2] = [0xFF, 0x00];
        assert_eq!(
            RenderTransition(bad_utf8.as_ptr() as *const c_char, 0.5, &mut byte as *mut u8),
            -2
        );
    }
}
