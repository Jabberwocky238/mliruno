//! mliruno 上下文：IR 的通用数据与基础 trait，不认识任何具体方言。
//!
//! - 存储：[`Operation`]（op 的无类型原始状态）、[`TypeData`]、[`AttrData`]；
//! - 句柄：[`Ty`]、[`Attr`]、[`Sym`]，内容在 [`Context`] 里各存一份；
//! - trait：[`Op`]、[`TypeTrait`]、[`AttrTrait`]，结构化的 op、类型、属性经它们与原始数据互转。
//!
//! 文字的解析与打印、常量运算、仿射运算都不在这里。

extern crate alloc;

mod attr;
mod cfg;
mod context;
mod dt;
mod errors;
mod hash;
mod id;
mod interner;
mod lazy;
mod operation;
mod slot;
mod ssa;
mod sym;
mod traits;
mod ty;

pub use attr::{Attr, AttrData, AttrTrait};
pub use cfg::{At, BlockRef, ControlFlowGraph, Loan, Mapping, OpRef, Preorder, RegionRef, Resource, Use};
pub use context::{Context, Syntax};
pub use dt::DominatorTree;
pub use errors::{LendError, Mismatch};
pub use hash::{IdHasher, IdMap, IdSet};
pub use id::{BlockId, Id, OpId, RegionId, ValueId};
pub use interner::Interner;
pub use operation::{Ids, Op, Operation, Part};
pub use slot::{KindSlots, Slot, SlotArity};
pub use ssa::{Def, StaticSingleAssignment, ValueRef};
pub use sym::Sym;
pub use traits::{BitWide, Fork, Lend, TraitNameType, Traits};
pub use ty::{Dim, FloatKind, ShapedKind, Signedness, Ty, TypeData, TypeTrait};
