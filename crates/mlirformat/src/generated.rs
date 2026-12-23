//! `#[mlir::op]` 生成的代码调用的公共部分：几千个 op 各写一行调用，不各抄一份。

use crate::{Interners, Operation, Part, Slot, SlotArity};

/// 分组字段（operand / 结果 / successor / region）的槽
#[doc(hidden)]
pub const fn group_slot(part: Part, name: &'static str, arity: SlotArity, rust: &'static str) -> Slot {
    Slot { part: Some(part), arity, rust, ..Slot::prop(name) }
}

/// 没有另写写法（方言、缺省值、整数类型等）的属性槽
#[doc(hidden)]
pub const fn attr_slot(name: &'static str, arity: SlotArity, rust: &'static str) -> Slot {
    Slot { arity, rust, ..Slot::prop(name) }
}

/// `part` 的 `N` 组各自的区间：自带的分组个数对得上（通常如此）就直接累加，不收集各组个数、不按名字找分段属性
#[doc(hidden)]
#[inline]
pub fn field_groups<const N: usize>(op: &Operation<'_>, itn: &Interners, part: Part, slots: &[Slot], segments: &str) -> Option<[(usize, usize); N]> {
    let sizes = op.group_sizes(part);
    if sizes.len() == N {
        let mut at = 0;
        return Some(core::array::from_fn(|k| {
            let start = at;
            at += sizes[k] as usize;
            (start, at)
        }));
    }
    let groups = op.groups(itn, part, slots, segments)?;
    Some(core::array::from_fn(|k| groups[k]))
}
