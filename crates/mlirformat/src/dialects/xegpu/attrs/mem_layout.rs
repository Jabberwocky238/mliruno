use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Context};

use crate::{Const, mlir};

/// `#xegpu.mem_layout<block = [16, 16], stride = [1, 32]>`
#[mlir::attr(
    "xegpu.mem_layout",
    format = "`<` dict_attr($attrs) `>`"
)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MemLayout {
    /// 各项的字典，按名字排
    pub attrs: Attr,
}

impl MemLayout {
    /// 某项的整数数组（`stride`、`block`）
    pub fn ints(&self, ctx: &Context, key: &str) -> Option<Vec<i64>> {
        let AttrData::Dict(items) = ctx.attr_data(self.attrs) else { return None };
        Const::ints_of(ctx, items.iter().find(|(k, _)| ctx.sym_str(*k) == key)?.1)
    }
}
