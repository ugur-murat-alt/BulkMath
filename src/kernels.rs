//! Allocation-free floating-point kernels with explicit runtime SIMD dispatch.
//! `Auto` uses a provisional threshold (not yet calibrated by benchmarks).
//! General lazy expressions do NOT automatically dispatch into these kernels.
use crate::error::check_len;
use crate::{Error, Result};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Backend {
    #[default]
    Auto,
    Scalar,
    Avx,
    Neon,
}

/// Below this length, `Auto` uses the portable loop. This is an initial policy,
/// not a measured universal crossover point. Scalar may auto-vectorize in LLVM.
pub const AUTO_SIMD_MIN_LEN: usize = 128;

pub fn is_available(backend: Backend) -> bool {
    match backend {
        Backend::Auto | Backend::Scalar => true,
        Backend::Avx => {
            #[cfg(all(feature = "simd", any(target_arch = "x86", target_arch = "x86_64")))]
            {
                std::is_x86_feature_detected!("avx")
            }
            #[cfg(not(all(feature = "simd", any(target_arch = "x86", target_arch = "x86_64"))))]
            {
                false
            }
        }
        Backend::Neon => {
            #[cfg(all(feature = "simd", target_arch = "aarch64"))]
            {
                std::arch::is_aarch64_feature_detected!("neon")
            }
            #[cfg(not(all(feature = "simd", target_arch = "aarch64")))]
            {
                false
            }
        }
    }
}

pub fn resolve_backend(request: Backend, len: usize) -> Result<Backend> {
    if request == Backend::Auto {
        if len < AUTO_SIMD_MIN_LEN {
            return Ok(Backend::Scalar);
        }
        if is_available(Backend::Avx) {
            return Ok(Backend::Avx);
        }
        if is_available(Backend::Neon) {
            return Ok(Backend::Neon);
        }
        return Ok(Backend::Scalar);
    }
    if is_available(request) {
        Ok(request)
    } else {
        Err(Error::UnsupportedBackend)
    }
}

// Each entry point checks all lengths before selecting the backend or writing.
// The unsafe blocks are isolated here and in architecture-specific modules.
macro_rules! binary_kernel {
    ($name:ident, $ty:ty, $op:tt, $avx:ident, $neon:ident) => {
        pub fn $name(a: &[$ty], b: &[$ty], out: &mut [$ty], backend: Backend) -> Result<()> {
            check_len(a.len(), b.len())?;
            check_len(a.len(), out.len())?;
            match resolve_backend(backend, a.len())? {
                #[cfg(all(feature = "simd", any(target_arch = "x86", target_arch = "x86_64")))]
                Backend::Avx => {
                    // SAFETY: equal lengths, valid nonaliasing output slice, runtime AVX check.
                    unsafe { avx::$avx(a, b, out) };
                }
                #[cfg(all(feature = "simd", target_arch = "aarch64"))]
                Backend::Neon => {
                    // SAFETY: equal lengths, valid nonaliasing output slice, runtime NEON check.
                    unsafe { neon::$neon(a, b, out) };
                }
                Backend::Scalar => {
                    for ((x, y), dst) in a.iter().zip(b).zip(out) { *dst = *x $op *y; }
                }
                _ => return Err(Error::UnsupportedBackend),
            }
            Ok(())
        }
    };
}
binary_kernel!(add_f32_into, f32, +, add_f32, add_f32);
binary_kernel!(sub_f32_into, f32, -, sub_f32, sub_f32);
binary_kernel!(mul_f32_into, f32, *, mul_f32, mul_f32);
binary_kernel!(div_f32_into, f32, /, div_f32, div_f32);
binary_kernel!(add_f64_into, f64, +, add_f64, add_f64);
binary_kernel!(sub_f64_into, f64, -, sub_f64, sub_f64);
binary_kernel!(mul_f64_into, f64, *, mul_f64, mul_f64);
binary_kernel!(div_f64_into, f64, /, div_f64, div_f64);

macro_rules! affine_kernel {
    ($name:ident, $ty:ty, $inner:ident) => {
        /// Computes `(x * scale) + offset` without explicitly contracting to FMA.
        pub fn $name(
            input: &[$ty],
            scale: $ty,
            offset: $ty,
            out: &mut [$ty],
            backend: Backend,
        ) -> Result<()> {
            check_len(input.len(), out.len())?;
            match resolve_backend(backend, input.len())? {
                #[cfg(all(feature = "simd", any(target_arch = "x86", target_arch = "x86_64")))]
                Backend::Avx => {
                    // SAFETY: lengths checked, runtime AVX support checked, exclusive output.
                    unsafe { avx::$inner(input, scale, offset, out) };
                }
                #[cfg(all(feature = "simd", target_arch = "aarch64"))]
                Backend::Neon => {
                    // SAFETY: lengths checked, runtime NEON support checked, exclusive output.
                    unsafe { neon::$inner(input, scale, offset, out) };
                }
                Backend::Scalar => {
                    for (x, dst) in input.iter().zip(out) {
                        *dst = (*x * scale) + offset;
                    }
                }
                _ => return Err(Error::UnsupportedBackend),
            }
            Ok(())
        }
    };
}
affine_kernel!(affine_f32_into, f32, affine_f32);
affine_kernel!(affine_f64_into, f64, affine_f64);

#[cfg(all(feature = "simd", any(target_arch = "x86", target_arch = "x86_64")))]
mod avx {
    #[cfg(target_arch = "x86")]
    use core::arch::x86::*;
    #[cfg(target_arch = "x86_64")]
    use core::arch::x86_64::*;

    macro_rules! binary {
        ($name:ident, $ty:ty, $lanes:expr, $load:ident, $store:ident, $intr:ident, $op:tt) => {
            #[target_feature(enable = "avx")]
            pub(super) unsafe fn $name(a: &[$ty], b: &[$ty], out: &mut [$ty]) {
                let full = a.len() / $lanes * $lanes;
                let mut i = 0;
                while i < full {
                    // SAFETY: caller validated lengths; i..i+lanes in bounds;
                    // loadu/storeu have no alignment requirement; AVX enabled.
                    unsafe {
                        let x = $load(a.as_ptr().add(i));
                        let y = $load(b.as_ptr().add(i));
                        $store(out.as_mut_ptr().add(i), $intr(x, y));
                    }
                    i += $lanes;
                }
                for i in full..a.len() { out[i] = a[i] $op b[i]; }
            }
        };
    }
    binary!(add_f32, f32, 8, _mm256_loadu_ps, _mm256_storeu_ps, _mm256_add_ps, +);
    binary!(sub_f32, f32, 8, _mm256_loadu_ps, _mm256_storeu_ps, _mm256_sub_ps, -);
    binary!(mul_f32, f32, 8, _mm256_loadu_ps, _mm256_storeu_ps, _mm256_mul_ps, *);
    binary!(div_f32, f32, 8, _mm256_loadu_ps, _mm256_storeu_ps, _mm256_div_ps, /);
    binary!(add_f64, f64, 4, _mm256_loadu_pd, _mm256_storeu_pd, _mm256_add_pd, +);
    binary!(sub_f64, f64, 4, _mm256_loadu_pd, _mm256_storeu_pd, _mm256_sub_pd, -);
    binary!(mul_f64, f64, 4, _mm256_loadu_pd, _mm256_storeu_pd, _mm256_mul_pd, *);
    binary!(div_f64, f64, 4, _mm256_loadu_pd, _mm256_storeu_pd, _mm256_div_pd, /);
    macro_rules! affine {
        ($name:ident, $ty:ty, $lanes:expr, $load:ident, $store:ident, $set:ident, $mul:ident, $add:ident) => {
            #[target_feature(enable = "avx")]
            pub(super) unsafe fn $name(a: &[$ty], scale: $ty, offset: $ty, out: &mut [$ty]) {
                let full = a.len() / $lanes * $lanes;
                // SAFETY: AVX enabled by target_feature and checked by caller.
                #[allow(unused_unsafe)]
                let (s, o) = unsafe { ($set(scale), $set(offset)) };
                let mut i = 0;
                while i < full {
                    // SAFETY: full lanes in bounds; loadu/storeu support unaligned addresses.
                    unsafe {
                        let x = $load(a.as_ptr().add(i));
                        $store(out.as_mut_ptr().add(i), $add($mul(x, s), o));
                    }
                    i += $lanes;
                }
                for i in full..a.len() {
                    out[i] = (a[i] * scale) + offset;
                }
            }
        };
    }
    affine!(
        affine_f32,
        f32,
        8,
        _mm256_loadu_ps,
        _mm256_storeu_ps,
        _mm256_set1_ps,
        _mm256_mul_ps,
        _mm256_add_ps
    );
    affine!(
        affine_f64,
        f64,
        4,
        _mm256_loadu_pd,
        _mm256_storeu_pd,
        _mm256_set1_pd,
        _mm256_mul_pd,
        _mm256_add_pd
    );
}

#[cfg(all(feature = "simd", target_arch = "aarch64"))]
mod neon {
    use core::arch::aarch64::*;
    macro_rules! binary {
        ($name:ident, $ty:ty, $lanes:expr, $load:ident, $store:ident, $intr:ident, $op:tt) => {
            #[target_feature(enable = "neon")]
            pub(super) unsafe fn $name(a: &[$ty], b: &[$ty], out: &mut [$ty]) {
                let full = a.len() / $lanes * $lanes;
                let mut i = 0;
                while i < full {
                    // SAFETY: full lanes in bounds, caller verified NEON support;
                    // vld1q/vst1q accept ordinary element-aligned addresses.
                    unsafe {
                        let x = $load(a.as_ptr().add(i));
                        let y = $load(b.as_ptr().add(i));
                        $store(out.as_mut_ptr().add(i), $intr(x, y));
                    }
                    i += $lanes;
                }
                for i in full..a.len() { out[i] = a[i] $op b[i]; }
            }
        };
    }
    binary!(add_f32, f32, 4, vld1q_f32, vst1q_f32, vaddq_f32, +);
    binary!(sub_f32, f32, 4, vld1q_f32, vst1q_f32, vsubq_f32, -);
    binary!(mul_f32, f32, 4, vld1q_f32, vst1q_f32, vmulq_f32, *);
    binary!(div_f32, f32, 4, vld1q_f32, vst1q_f32, vdivq_f32, /);
    binary!(add_f64, f64, 2, vld1q_f64, vst1q_f64, vaddq_f64, +);
    binary!(sub_f64, f64, 2, vld1q_f64, vst1q_f64, vsubq_f64, -);
    binary!(mul_f64, f64, 2, vld1q_f64, vst1q_f64, vmulq_f64, *);
    binary!(div_f64, f64, 2, vld1q_f64, vst1q_f64, vdivq_f64, /);
    macro_rules! affine {
        ($name:ident, $ty:ty, $lanes:expr, $load:ident, $store:ident, $set:ident, $mul:ident, $add:ident) => {
            #[target_feature(enable = "neon")]
            pub(super) unsafe fn $name(a: &[$ty], scale: $ty, offset: $ty, out: &mut [$ty]) {
                let full = a.len() / $lanes * $lanes;
                // SAFETY: NEON enabled and checked by caller.
                #[allow(unused_unsafe)]
                let (s, o) = unsafe { ($set(scale), $set(offset)) };
                let mut i = 0;
                while i < full {
                    // SAFETY: full lanes in bounds, valid input/output addresses.
                    unsafe {
                        let x = $load(a.as_ptr().add(i));
                        $store(out.as_mut_ptr().add(i), $add($mul(x, s), o));
                    }
                    i += $lanes;
                }
                for i in full..a.len() {
                    out[i] = (a[i] * scale) + offset;
                }
            }
        };
    }
    affine!(
        affine_f32,
        f32,
        4,
        vld1q_f32,
        vst1q_f32,
        vdupq_n_f32,
        vmulq_f32,
        vaddq_f32
    );
    affine!(
        affine_f64,
        f64,
        2,
        vld1q_f64,
        vst1q_f64,
        vdupq_n_f64,
        vmulq_f64,
        vaddq_f64
    );
}
