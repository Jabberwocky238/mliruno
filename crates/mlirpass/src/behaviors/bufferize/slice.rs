//! op 访问的超矩形切片（上游 `HyperrectangularSlice`）：偏移、大小、步长，各是静态数或 SSA 值。
//! 原地分析用它判断 `extract_slice` 与 `insert_slice` 是否访问同一子集。

use mlirformat::{Shaped, Const};
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Dim, ValueId, Context};
use mlircontext::StaticSingleAssignment;
use mlirformat::dialects::arith;

/// 切片的一维
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SliceDim {
    Static(i64),
    Value(ValueId),
}

/// 超矩形切片
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slice {
    pub offsets: Vec<SliceDim>,
    pub sizes: Vec<SliceDim>,
    pub strides: Vec<SliceDim>,
}

impl Slice {
    /// 静态数组（`Dim::DYNAMIC` 处取下一个动态值）与动态值合成（上游 `getMixedValues`）
    pub(super) fn mixed(ctx: &Context, statics: Attr, dynamic: &[ValueId]) -> Vec<SliceDim> {
        let mut it = dynamic.iter();
        Const::ints_of(ctx, statics).unwrap_or_default().into_iter().map(|s| if s == Shaped::DYNAMIC { it.next().map_or(SliceDim::Static(s), |&v| SliceDim::Value(v)) } else { SliceDim::Static(s) }).collect()
    }

    /// 从 op 的 `static_offsets` / `offsets` 等字段构造
    pub fn new(ctx: &Context, statics: [Attr; 3], dynamic: [&[ValueId]; 3]) -> Self {
        Self { offsets: Self::mixed(ctx, statics[0], dynamic[0]), sizes: Self::mixed(ctx, statics[1], dynamic[1]), strides: Self::mixed(ctx, statics[2], dynamic[2]) }
    }

    /// 一维的常量值：静态数，或 `arith.constant` 定义的值
    pub fn constant(ssa: &StaticSingleAssignment<'_>, d: SliceDim) -> Option<i64> {
        let ctx = ssa.ctx();
        match d {
            SliceDim::Static(n) => (n != Shaped::DYNAMIC).then_some(n),
            SliceDim::Value(v) => {
                let c = ssa.value(v).defining::<arith::Constant>()?;
                match ctx.attr_data(c.value) {
                    a @ AttrData::Int { .. } => a.as_i64(),
                    _ => None,
                }
            }
        }
    }

    fn same_dim(ssa: &StaticSingleAssignment<'_>, a: SliceDim, b: SliceDim) -> bool {
        a == b || matches!((Self::constant(ssa, a), Self::constant(ssa, b)), (Some(x), Some(y)) if x == y)
    }

    /// 与 `other` 是同一子集：各维相同（同一值或相等的常量）
    pub fn same(&self, other: &Slice, ssa: &StaticSingleAssignment<'_>) -> bool {
        let eq = |x: &[SliceDim], y: &[SliceDim]| x.len() == y.len() && x.iter().zip(y).all(|(&p, &q)| Self::same_dim(ssa, p, q));
        eq(&self.offsets, &other.offsets) && eq(&self.sizes, &other.sizes) && eq(&self.strides, &other.strides)
    }

    /// 覆盖形状为 `shape` 的整个张量：偏移全 0、大小等于各维、步长全 1
    pub fn whole(&self, ssa: &StaticSingleAssignment<'_>, shape: &[Dim]) -> bool {
        let is = |d: SliceDim, n: i64| Self::constant(ssa, d) == Some(n);
        self.offsets.iter().all(|&d| is(d, 0))
            && self.strides.iter().all(|&d| is(d, 1))
            && self.sizes.len() == shape.len()
            && self.sizes.iter().zip(shape).all(|(&d, s)| matches!(s, Dim::Static(n) if is(d, *n)))
    }

    /// 静态偏移、大小、步长（不是常量的为 `Dim::DYNAMIC`；值不看定义，同上游 `dispatchIndexOpFoldResults`）
    pub fn statics(&self) -> [Vec<i64>; 3] {
        let f = |xs: &[SliceDim]| xs.iter().map(|d| if let SliceDim::Static(n) = d { *n } else { Shaped::DYNAMIC }).collect();
        [f(&self.offsets), f(&self.sizes), f(&self.strides)]
    }
}
