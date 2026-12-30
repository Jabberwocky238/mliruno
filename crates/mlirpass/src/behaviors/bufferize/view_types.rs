//! 视图类 memref op 的结果类型（上游 `SubViewOp::inferRankReducedResultType`、`CollapseShapeOp::computeCollapsedType`、
//! `ExpandShapeOp::computeExpandedType`）。大小、步长、偏移用 `Dim::DYNAMIC` 表示动态，乘加遇到动态即动态（`SaturatedInteger`）。

use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Dim, ShapedKind, Ty, TypeData, Context, AttrTrait};
use mlirformat::{Shaped, StridedLayout, AffineMap};


/// 视图类 op 的结果类型
pub(crate) struct ViewTypes;

impl ViewTypes {
    /// 重组分组 `[[0, 1], [2]]`（上游 `getReassociationIndices`）
    pub(super) fn groups(ctx: &Context, a: Attr) -> Option<Vec<Vec<usize>>> {
        let AttrData::Array(gs) = ctx.attr_data(a) else { return None };
        gs.iter()
            .map(|g| match ctx.attr_data(*g) {
                AttrData::Array(xs) => xs.iter().map(|x| ctx.attr_data(*x).as_i64().and_then(|v| usize::try_from(v).ok())).collect(),
                _ => None,
            })
            .collect()
    }

    /// 形状（动态为 `Dim::DYNAMIC`）
    pub(super) fn shape_of(ctx: &Context, ty: Ty) -> Option<Vec<i64>> {
        Self::shape(ctx, ty)
    }

    fn add(a: i64, b: i64) -> i64 {
        if a == Shaped::DYNAMIC || b == Shaped::DYNAMIC { Shaped::DYNAMIC } else { a + b }
    }

    fn mul(a: i64, b: i64) -> i64 {
        if a == 0 || b == 0 {
            0
        } else if a == Shaped::DYNAMIC || b == Shaped::DYNAMIC {
            Shaped::DYNAMIC
        } else {
            a * b
        }
    }

    fn dims(shape: &[i64]) -> Vec<Dim> {
        shape.iter().map(|&n| if n == Shaped::DYNAMIC { Dim::Dynamic } else { Dim::Static(n) }).collect()
    }

    fn shape(ctx: &Context, ty: Ty) -> Option<Vec<i64>> {
        Some(Shaped::of(ty, ctx).and_then(|s| s.shape)?.iter().map(|d| if let Dim::Static(n) = d { n } else { &Shaped::DYNAMIC }).copied().collect())
    }

    /// 同元素、内存空间的 memref；`layout` 为 `None` 时恒等布局
    fn memref(ctx: &Context, src: Ty, shape: &[i64], layout: Option<StridedLayout>) -> Ty {
        let s = Shaped::of(src, ctx).expect("memref");
        let mut extras: Vec<Attr> = layout.into_iter().map(|m| m.attr(ctx)).collect();
        extras.extend(s.memory_space(ctx));
        ctx.ty(TypeData::Shaped { kind: ShapedKind::MemRef, shape: Some(Self::dims(shape).into()), elem: s.elem, extras: extras.into() })
    }

    /// 布局是恒等（没写，或等于按形状行主序的 `strided`，偏移 0）
    pub(crate) fn identity(ctx: &Context, ty: Ty) -> bool {
        let Some(m) = Shaped::memref(ty, ctx) else { return false };
        match m.layout(ctx) {
            None => true,
            Some(l) if AffineMap::of(l, ctx).is_some_and(|m| m.is_identity()) => true,
            Some(_) => {
                let (Some(s), Some(shape)) = (m.strided(ctx), Self::shape(ctx, ty)) else { return false };
                let mut acc = 1i64;
                for i in (0..shape.len()).rev() {
                    if s.strides[i] != acc || acc == Shaped::DYNAMIC {
                        return false;
                    }
                    acc = Self::mul(acc, shape[i]);
                }
                s.offset == 0
            }
        }
    }

    /// `memref.subview` 的结果类型，降秩到 `result_shape`
    pub(crate) fn subview(ctx: &Context, src: Ty, offsets: &[i64], sizes: &[i64], strides: &[i64], result_shape: &[i64]) -> Option<Ty> {
        let (src_strides, src_offset) = crate::behaviors::strides_and_offset(ctx, src)?;
        let mut offset = src_offset;
        for (&o, &s) in offsets.iter().zip(&src_strides) {
            offset = Self::add(offset, Self::mul(o, s));
        }
        let mut new_strides: Vec<i64> = src_strides.iter().zip(strides).map(|(&a, &b)| Self::mul(a, b)).collect();
        let mut shape = sizes.to_vec();
        if shape.len() != result_shape.len() {
            // 上游 `computeRankReductionMask`：从左往右贪心对齐，对不上的维必须是 1
            let mut keep = Vec::new();
            let mut j = 0;
            for (i, &n) in shape.iter().enumerate() {
                if j < result_shape.len() && n == result_shape[j] {
                    keep.push(i);
                    j += 1;
                } else if n != 1 {
                    return None;
                }
            }
            if j != result_shape.len() {
                return None;
            }
            new_strides = keep.iter().map(|&i| new_strides[i]).collect();
            shape = result_shape.to_vec();
        }
        Some(Self::memref(ctx, src, &shape, Some(StridedLayout { strides: new_strides, offset })))
    }

    /// `memref.transpose` 的结果类型（上游 `inferTransposeResultType`）：形状与步长按 `perm` 重排（结果第 i 维取源的
    /// 第 `perm[i]` 维），偏移不变
    pub(crate) fn transposed(ctx: &Context, src: Ty, perm: &[usize]) -> Option<Ty> {
        let (strides, offset) = crate::behaviors::strides_and_offset(ctx, src)?;
        let shape = Self::shape(ctx, src)?;
        let new_shape: Vec<i64> = perm.iter().map(|&p| shape[p]).collect();
        let new_strides: Vec<i64> = perm.iter().map(|&p| strides[p]).collect();
        Some(Self::memref(ctx, src, &new_shape, Some(StridedLayout { strides: new_strides, offset })))
    }

    /// 上游 `computeCollapsedLayoutMap(strict = true)`：各组连续时折叠后的跨步布局
    fn collapsed_layout(ctx: &Context, src: Ty, groups: &[Vec<usize>]) -> Option<StridedLayout> {
        let (strides, offset) = crate::behaviors::strides_and_offset(ctx, src)?;
        let shape = Self::shape(ctx, src)?;
        let mut out = Vec::with_capacity(groups.len());
        for g in groups {
            let mut r: &[usize] = g;
            while r.len() > 1 && shape[*r.last()?] == 1 {
                r = &r[..r.len() - 1];
            }
            let last = *r.last()?;
            out.push(if shape[last] != Shaped::DYNAMIC || r.len() == 1 { strides[last] } else { Shaped::DYNAMIC });
        }
        for (k, g) in groups.iter().enumerate().rev() {
            let mut stride = out[k];
            for w in g.windows(2).rev() {
                let (prev, idx) = (w[0], w[1]);
                stride = Self::mul(stride, shape[idx]);
                let src_stride = strides[prev];
                if stride == Shaped::DYNAMIC || src_stride == Shaped::DYNAMIC {
                    return None;
                }
                if shape[prev] == 1 {
                    continue;
                }
                if stride != src_stride {
                    return None;
                }
            }
        }
        Some(StridedLayout { strides: out, offset })
    }

    /// `memref.collapse_shape` 的结果类型；不能保证可折叠时为 `None`（上游 `isGuaranteedCollapsible` 不成立）
    pub(crate) fn collapsed(ctx: &Context, src: Ty, groups: &[Vec<usize>]) -> Option<Ty> {
        let shape = Self::shape(ctx, src)?;
        let result: Vec<i64> = groups.iter().map(|g| g.iter().fold(1, |acc, &i| Self::mul(acc, shape[i]))).collect();
        if Self::identity(ctx, src) {
            return Some(Self::memref(ctx, src, &result, None));
        }
        let layout = Self::collapsed_layout(ctx, src, groups)?;
        Some(Self::memref(ctx, src, &result, Some(layout)))
    }

    /// 行主序恒等布局的 memref
    pub(super) fn identity_of(ctx: &Context, src: Ty, shape: &[i64]) -> Ty {
        Self::memref(ctx, src, shape, None)
    }

    /// `memref.expand_shape` 的结果类型（上游 `computeExpandedType` / `computeExpandedLayoutMap`）
    pub(crate) fn expanded(ctx: &Context, src: Ty, result_shape: &[i64], groups: &[Vec<usize>]) -> Option<Ty> {
        if Self::identity(ctx, src) {
            return Some(Self::memref(ctx, src, result_shape, None));
        }
        let (strides, offset) = crate::behaviors::strides_and_offset(ctx, src)?;
        let mut rev = Vec::with_capacity(result_shape.len());
        let mut at = result_shape.len();
        for (g, &s) in groups.iter().zip(&strides).rev() {
            let mut cur = s;
            for _ in 0..g.len() {
                rev.push(cur);
                at = at.checked_sub(1)?;
                cur = Self::mul(cur, result_shape[at]);
            }
        }
        rev.reverse();
        rev.resize(result_shape.len(), 1);
        Some(Self::memref(ctx, src, result_shape, Some(StridedLayout { strides: rev, offset })))
    }
}
