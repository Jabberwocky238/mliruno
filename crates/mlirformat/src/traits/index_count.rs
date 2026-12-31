//! 大小、下标操作数的个数（上游 `Dialect/Utils/VerificationUtils.cpp`、memref 的 `IndexedAccessOpInterface`）。

use alloc::{format, string::String};

use mlircontext::{Attr, Dim, Context, Ty};

use crate::shaped::Shaped;
use crate::{Const, Constraint};

/// 有秩类型的动态维个数
fn dynamic_dims(ctx: &Context, ty: Ty) -> Option<usize> {
    Some(Shaped::of(ty, ctx)?.shape?.iter().filter(|d| matches!(d, Dim::Dynamic)).count())
}

/// `DynamicSizes(sizes, result)`：动态大小操作数的个数等于结果类型的动态维数（`verifyDynamicDimensionCount`）
pub struct DynamicSizes;

impl Constraint<(&[Ty], Ty)> for DynamicSizes {
    fn check(ctx: &Context, (sizes, ty): (&[Ty], Ty)) -> Result<(), String> {
        match dynamic_dims(ctx, ty) {
            Some(n) if n != sizes.len() => Err(format!("incorrect number of dynamic sizes, has {}, expected {n}", sizes.len())),
            _ => Ok(()),
        }
    }
}

/// `DynamicMarkers(values, static_values)`：动态值的个数等于静态数组里动态标记的个数（没写的静态数组当空的）
pub struct DynamicMarkers;

impl Constraint<(&[Ty], &Attr)> for DynamicMarkers {
    fn check(ctx: &Context, (values, statics): (&[Ty], &Attr)) -> Result<(), String> {
        let marks = Const::ints_of(ctx, *statics).map_or(0, |v| v.iter().filter(|n| **n == Shaped::DYNAMIC).count());
        if marks != values.len() {
            return Err(format!("mismatch between dynamic and static values (kDynamic marker but no corresponding dynamic value): {marks} markers vs {} values", values.len()));
        }
        Ok(())
    }
}

impl Constraint<(&[Ty], &Option<Attr>)> for DynamicMarkers {
    fn check(ctx: &Context, (values, statics): (&[Ty], &Option<Attr>)) -> Result<(), String> {
        Self::check(ctx, (values, statics.as_ref().unwrap_or(&Attr::UNIT)))
    }
}

/// `IndexedAccess(memref, indices)`：下标个数等于 memref 的秩（memref 的 `IndexedAccessOpInterface`）
pub struct IndexedAccess;

impl Constraint<(Ty, &[Ty])> for IndexedAccess {
    fn check(ctx: &Context, (memref, indices): (Ty, &[Ty])) -> Result<(), String> {
        let Some(m) = Shaped::memref(memref, ctx) else { return Ok(()) };
        match m.rank() {
            Some(r) if r != indices.len() => Err(format!("invalid number of indices for accessed memref, expected {r} but got {}", indices.len())),
            _ => Ok(()),
        }
    }
}
