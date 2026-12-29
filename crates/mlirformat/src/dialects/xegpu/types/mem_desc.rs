use alloc::vec::Vec;

use mlircontext::{Context, Ty};

use crate::mlir;
use crate::dialects::xegpu::MemLayout;

/// `!xegpu.mem_desc<形状x元素, #xegpu.mem_layout<..>>`
#[mlir::ty(
    "xegpu.mem_desc",
    format = "`<` shape($shape, $elem) (`,` qualified($mem_layout)^)? `>`"
)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemDesc {
    /// 各维；动态维为 [`Shaped::DYNAMIC`](crate::Shaped::DYNAMIC)
    pub shape: Vec<i64>,
    pub elem: Ty,
    pub mem_layout: Option<MemLayout>,
}

impl MemDesc {
    /// `mem_layout` 里某项的整数数组（`stride`、`block`）
    pub fn layout_ints(&self, ctx: &Context, key: &str) -> Option<Vec<i64>> {
        self.mem_layout?.ints(ctx, key)
    }
}
