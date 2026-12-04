//! AArch64's intrinsics (`IntrinsicsAArch64.td`), with the `target.aarch64` feature.

#[cfg(feature = "target.aarch64")]
mod neon_saddv;
#[cfg(feature = "target.aarch64")]
mod neon_uaddv;

use alloc::boxed::Box;
use alloc::vec::Vec;

use super::Intrinsic;

/// AArch64's intrinsics the targets built in have.
pub(super) fn intrinsics<'i>() -> Vec<Box<dyn Intrinsic + 'i>> {
    #[cfg(feature = "target.aarch64")]
    {
        alloc::vec![Box::new(neon_saddv::NeonSaddv) as Box<dyn Intrinsic + 'i>, Box::new(neon_uaddv::NeonUaddv)]
    }
    #[cfg(not(feature = "target.aarch64"))]
    {
        Vec::new()
    }
}
