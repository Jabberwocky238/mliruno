//! `memref.subview` 的混合偏移 / 大小 / 步长与降掉的维（上游 `SubViewOp::getMixed*`、`getDroppedDims`）。

use alloc::vec::Vec;

use mlircontext::{Dim, Ty, Context};
use mlirformat::Shaped;
use mlirformat::dialects::memref;
use mlircontext::StaticSingleAssignment;

use crate::passes::affine_apply::Ofr;

pub(crate) struct SubViewParts {
    pub(crate) offsets: Vec<Ofr>,
    pub(crate) sizes: Vec<Ofr>,
    pub(crate) strides: Vec<Ofr>,
    /// 结果形状（动态为 `None`）
    result: Vec<Option<i64>>,
}

impl SubViewParts {
    pub(crate) fn of(ssa: &StaticSingleAssignment<'_>, x: &memref::SubViewOp) -> Option<Self> {
        let ctx = ssa.ctx();
        let result = Shaped::memref(x.result, ctx)?.shape?.iter().map(|d| if let Dim::Static(n) = d { Some(*n) } else { None }).collect();
        Some(Self {
            offsets: Ofr::mixed_attr(ctx, x.static_offsets, &x.offsets),
            sizes: Ofr::mixed_attr(ctx, x.static_sizes, &x.sizes),
            strides: Ofr::mixed_attr(ctx, x.static_strides, &x.strides),
            result,
        })
    }

    /// 由偏移、尺寸、步长与降维后的类型（extract_slice 的结果 / insert_slice 的源）给出（张量的切片用）
    pub(crate) fn new(ctx: &Context, offsets: Vec<Ofr>, sizes: Vec<Ofr>, strides: Vec<Ofr>, reduced: Ty) -> Self {
        let result = Shaped::dims_of(reduced, ctx).unwrap_or_default().into_iter().map(|d| (d != i64::MIN).then_some(d)).collect();
        Self { offsets, sizes, strides, result }
    }

    /// 降掉的维：从左往右与结果形状对齐，对得上就对上，对不上的大小为 1 的维降掉
    pub(crate) fn dropped_dims(&self) -> Vec<usize> {
        let (sub_sizes, result) = (&self.sizes, &self.result);
        if sub_sizes.len() <= result.len() {
            return Vec::new();
        }
        let mut dropped = Vec::new();
        let mut j = 0usize;
        for (i, &s) in sub_sizes.iter().enumerate() {
            let matches = j < result.len()
                && match (s, result[j]) {
                    (Ofr::C(a), Some(b)) => a == b,
                    (Ofr::V(_), None) => true,
                    _ => false,
                };
            // 余下的源维数比结果维数多出的部分只能降
            let must_drop = sub_sizes.len() - i > result.len() - j.min(result.len()) && s == Ofr::C(1) && !matches;
            if matches && !(s == Ofr::C(1) && sub_sizes.len() - i > result.len() - j && result[j..].iter().all(|r| *r != Some(1))) {
                j += 1;
            } else if s == Ofr::C(1) || must_drop {
                dropped.push(i);
            } else {
                j += 1;
            }
        }
        dropped
    }
}
