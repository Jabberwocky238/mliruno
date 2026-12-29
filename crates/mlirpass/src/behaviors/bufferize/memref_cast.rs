//! memref 之间能否 `memref.cast`（上游 `memref::CastOp::areCastCompatible` 与 `castOrReallocMemRefValue` 里的保证判定）。

use alloc::vec::Vec;

use mlircontext::{Dim, Ty, TypeData, Context};
use mlirformat::Shaped;

/// memref 类型间的转换判定
pub(crate) struct MemRefCast;

impl MemRefCast {
    /// 有秩 memref 的步长与偏移（`MemRefType::strides_and_offset`）
    pub(crate) fn strides_offset(ctx: &Context, ty: Ty) -> Option<(Vec<i64>, i64)> {
        Shaped::memref(ty, ctx)?.strides_and_offset(ctx)
    }

    /// 两个有秩 memref 可以互相 `memref.cast`：元素、内存空间、秩相同，各维、步长、偏移相同或有一边动态
    pub(crate) fn compatible(ctx: &Context, a: Ty, b: Ty) -> bool {
        let (Some(x), Some(y)) = (Shaped::memref(a, ctx), Shaped::memref(b, ctx)) else { return false };
        if x.elem() != y.elem() || x.memory_space() != y.memory_space() {
            return false;
        }
        let ok = |p: i64, q: i64| p == q || p == Shaped::DYNAMIC || q == Shaped::DYNAMIC;
        if x.layout() != y.layout() {
            let (Some((sa, oa)), Some((sb, ob))) = (Self::strides_offset(ctx, a), Self::strides_offset(ctx, b)) else { return false };
            if sa.len() != sb.len() || !ok(oa, ob) || !sa.iter().zip(&sb).all(|(&p, &q)| ok(p, q)) {
                return false;
            }
        }
        let (Some(da), Some(db)) = (x.shape(), y.shape()) else { return false };
        da.len() == db.len() && da.iter().zip(db).all(|(p, q)| p == q || matches!(p, Dim::Dynamic) || matches!(q, Dim::Dynamic))
    }

    /// 转换一定成功：步长、偏移没有从动态变成静态的
    pub(super) fn guaranteed(ctx: &Context, a: Ty, b: Ty) -> bool {
        let (Some((sa, oa)), Some((sb, ob))) = (Self::strides_offset(ctx, a), Self::strides_offset(ctx, b)) else { return false };
        let to_static = |p: i64, q: i64| p == Shaped::DYNAMIC && q != Shaped::DYNAMIC;
        !to_static(oa, ob) && !sa.iter().zip(&sb).any(|(&p, &q)| to_static(p, q))
    }
}
