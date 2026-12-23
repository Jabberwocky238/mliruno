//! `#[mlir::op]` 生成的代码调用的公共部分：几千个 op 各写一行调用，不各抄一份。

use crate::{Part, Slot, SlotArity};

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
