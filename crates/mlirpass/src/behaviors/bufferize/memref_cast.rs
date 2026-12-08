//! memref 之间能否 `memref.cast`（上游 `memref::CastOp::areCastCompatible` 与 `castOrReallocMemRefValue` 里的保证判定）。

use alloc::vec::Vec;

use mlircontext::{AffineMap, Dim, MemRefType, ShapedType, Type};

/// memref 类型间的转换判定
pub(super) struct MemRefCast;

impl MemRefCast {
    /// 有秩 memref 的步长与偏移：`strided<..>` 布局照写，线性的 `affine_map` 布局按系数，没有布局按恒等推（遇到动态维后更外层的步长都是动态）；
    /// 其他布局为 `None`
    pub(super) fn strides_offset(ty: &Type<'_>) -> Option<(Vec<i64>, i64)> {
        let m = MemRefType::try_from(ty).ok()?;
        let shape = m.shape()?;
        if let Some(l) = m.layout().filter(|l| !l.is_identity_map()) {
            if let Some(s) = m.strided() {
                return Some((s.strides, s.offset));
            }
            // `affine_map` 布局：只有一个结果、没有符号、展平后没有局部量时就是线性的（上游 `getStridesAndOffset`）
            let map = AffineMap::try_from(l).ok()?;
            let [e] = &map.results[..] else { return None };
            if map.syms != 0 || map.dims as usize != shape.len() {
                return None;
            }
            let (flat, locals) = e.flatten(map.dims, 0)?;
            if locals != 0 {
                return None;
            }
            return Some((flat[..shape.len()].to_vec(), *flat.last()?));
        }
        let mut strides = alloc::vec![0; shape.len()];
        let mut acc = 1i64;
        for (i, d) in shape.iter().enumerate().rev() {
            strides[i] = acc;
            acc = match (acc, d) {
                (Dim::DYNAMIC, _) | (_, Dim::Dynamic | Dim::Scalable(_)) => Dim::DYNAMIC,
                (a, Dim::Static(n)) => a * n,
            };
        }
        Some((strides, 0))
    }

    /// 两个有秩 memref 可以互相 `memref.cast`：元素、内存空间、秩相同，各维、步长、偏移相同或有一边动态
    pub(super) fn compatible(a: &Type<'_>, b: &Type<'_>) -> bool {
        let (Ok(x), Ok(y)) = (MemRefType::try_from(a), MemRefType::try_from(b)) else { return false };
        if x.elem() != y.elem() || x.memory_space() != y.memory_space() {
            return false;
        }
        let ok = |p: i64, q: i64| p == q || p == Dim::DYNAMIC || q == Dim::DYNAMIC;
        if x.layout() != y.layout() {
            let (Some((sa, oa)), Some((sb, ob))) = (Self::strides_offset(a), Self::strides_offset(b)) else { return false };
            if sa.len() != sb.len() || !ok(oa, ob) || !sa.iter().zip(&sb).all(|(&p, &q)| ok(p, q)) {
                return false;
            }
        }
        let (Some(da), Some(db)) = (x.shape(), y.shape()) else { return false };
        da.len() == db.len() && da.iter().zip(db).all(|(p, q)| p == q || matches!(p, Dim::Dynamic) || matches!(q, Dim::Dynamic))
    }

    /// 转换一定成功：步长、偏移没有从动态变成静态的
    pub(super) fn guaranteed(a: &Type<'_>, b: &Type<'_>) -> bool {
        let (Some((sa, oa)), Some((sb, ob))) = (Self::strides_offset(a), Self::strides_offset(b)) else { return false };
        let to_static = |p: i64, q: i64| p == Dim::DYNAMIC && q != Dim::DYNAMIC;
        !to_static(oa, ob) && !sa.iter().zip(&sb).any(|(&p, &q)| to_static(p, q))
    }
}
