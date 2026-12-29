//! region 用到了哪些外面定义的值 [`used_values_defined_above`]。

use alloc::vec::Vec;

use mlircontext::{IdSet, OpId, RegionId, ValueId};
use mlircontext::StaticSingleAssignment;

/// region 里（含嵌套）的 op，后序（上游 `Region::walk` 的缺省次序）
pub(crate) fn region_postorder(ssa: &StaticSingleAssignment<'_>, region: RegionId) -> Vec<OpId> {
    let mut out = Vec::new();
    for &b in ssa.region(region).blocks() {
        for o in ssa.block(b).ops() {
            out.extend(ssa.op(o).postorder());
        }
    }
    out
}

/// 上游 `getUsedValuesDefinedAbove`：region 里用到、在它外面（外层 region）定义的值，按后序遍历时第一次用到的次序
pub(crate) fn used_values_defined_above(ssa: &StaticSingleAssignment<'_>, region: RegionId) -> Vec<ValueId> {
    let inside: IdSet<RegionId> = region_postorder(ssa, region).iter().flat_map(|&o| ssa.op(o).regions().to_vec()).chain(core::iter::once(region)).collect();
    let mut out = Vec::new();
    for o in region_postorder(ssa, region) {
        for &v in ssa.op(o).operands() {
            let defined_in = ssa.value(v).block().and_then(|b| ssa.block(b).parent());
            if defined_in.is_some_and(|r| !inside.contains(&r)) && !out.contains(&v) {
                out.push(v);
            }
        }
    }
    out
}
