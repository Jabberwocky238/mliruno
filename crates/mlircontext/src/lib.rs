//! mliruno 上下文：IR 的通用数据与基础 trait，不认识任何具体方言。
//!
//! - 存储：[`Operation`]（op 的无类型原始状态）、[`TypeData`]、[`AttrData`]；
//! - 句柄：[`Ty`]、[`Attr`]、[`Sym`]，内容在 [`Interners`] 里各存一份；
//! - trait：[`Op`]、[`TypeTrait`]、[`AttrTrait`]，结构化的 op、类型、属性经它们与原始数据互转。
//!
//! 文字的解析与打印、常量运算、仿射运算都不在这里。

extern crate alloc;

mod attr_data;
mod bit_wide;
mod context;
mod handle;
mod hash;
mod id;
mod interner;
mod interners;
mod op;
mod operation;
mod slot;
mod trait_names;
mod traits;
mod type_data;

pub use attr_data::AttrData;
pub use bit_wide::BitWide;
pub use context::Context;
pub use handle::{Attr, Sym, Ty};
pub use hash::{IdHasher, IdMap, IdSet};
pub use id::{BlockId, Id, OpId, RegionId, ValueId};
pub use interner::Interner;
pub use interners::Interners;
pub use op::Op;
pub use operation::{Ids, Operation, OperationState, Part};
pub use slot::{KindSlots, Slot, SlotArity};
pub use trait_names::Traits;
pub use traits::{AttrTrait, TypeTrait};
pub use type_data::{Dim, FloatKind, ShapedKind, Signedness, TypeData};
