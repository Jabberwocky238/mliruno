//! 大小、下标操作数的个数（上游 `Dialect/Utils/VerificationUtils.cpp`、memref 的 `IndexedAccessOpInterface`）。

use alloc::{format, string::String};

use mlircontext::{Dim, Interners, Ty};

use crate::shaped::Shaped;
use crate::Constraint;

/// 有秩类型的动态维个数
fn dynamic_dims(itn: &Interners, ty: Ty) -> Option<usize> {
    Some(Shaped::of(ty, itn)?.shape?.iter().filter(|d| matches!(d, Dim::Dynamic)).count())
}

/// `DynamicSizes(sizes, result)`：动态大小操作数的个数等于结果类型的动态维数（`verifyDynamicDimensionCount`）
pub struct DynamicSizes;

impl Constraint<(&[Ty], Ty)> for DynamicSizes {
    fn check(itn: &Interners, (sizes, ty): (&[Ty], Ty)) -> Result<(), String> {
        match dynamic_dims(itn, ty) {
            Some(n) if n != sizes.len() => Err(format!("incorrect number of dynamic sizes, has {}, expected {n}", sizes.len())),
            _ => Ok(()),
        }
    }
}

/// `IndexedAccess(memref, indices)`：下标个数等于 memref 的秩（memref 的 `IndexedAccessOpInterface`）
pub struct IndexedAccess;

impl Constraint<(Ty, &[Ty])> for IndexedAccess {
    fn check(itn: &Interners, (memref, indices): (Ty, &[Ty])) -> Result<(), String> {
        let Some(m) = Shaped::memref(memref, itn) else { return Ok(()) };
        match m.rank() {
            Some(r) if r != indices.len() => Err(format!("invalid number of indices for accessed memref, expected {r} but got {}", indices.len())),
            _ => Ok(()),
        }
    }
}
