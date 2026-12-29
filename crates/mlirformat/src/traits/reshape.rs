//! 展开、合并维度的 reassociation 属性，memref、tensor 共用。

use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Context};

/// `[[0, 1], [2]]` 形式的 reassociation 属性
pub(crate) fn reassociation(ctx: &Context, a: Attr) -> Vec<Vec<i64>> {
    let AttrData::Array(groups) = ctx.attr_data(a) else { return Vec::new() };
    groups
        .iter()
        .map(|&g| match ctx.attr_data(g) {
            AttrData::Array(xs) => xs.iter().filter_map(|&x| ctx.attr_data(x).as_i64()).collect(),
            _ => Vec::new(),
        })
        .collect()
}
