//! op 自己的约束（SPEC 12.13）：写在 `#[mlir::op(.., traits(..))]` 里，宏生成检查，运行时用这里的类型。
//!
//! - 类型约束项 `约束名(字段, ..)`：[`TypeConstraint`]。
//! - 无参的 trait 位（`SameOperandsAndResultShape` 等）：[`OpTypes`] 的方法。
//! - 带参数的结构约束：[`Constraint`]。

mod op_types;
mod shaped;
mod type_constraint;

pub use op_types::OpTypes;
pub use shaped::{DynamicSizes, IndexedAccess, OffsetSizeStride, SingleOffsetSizeStride};
pub(crate) use shaped::{in_bounds_slice, rank_reduction_mask, reassociation};
pub use type_constraint::TypeConstraint;


use alloc::string::String;

use mlircontext::{Context, OpId};

use crate::SsaCfg;

/// 带参数的结构约束：`traits(..)` 里的 `名字(字段, ..)`（不是类型约束名、也不是 `AllTypesMatch` 的），宏生成
/// `<名字 as Constraint<_>>::check(ctx, ssa, op, (&self.字段, ..))`（`op` 是被校验的 op 自己，查父 op、相邻 op 时用）。
/// 实现者是零大小的标记结构体：通用的放这里，只一个方言用的放该方言；`A` 是字段引用的元组，由编译器核对字段类型。
/// 报错的文字不带 op 名
pub trait Constraint<A> {
    fn check(ctx: &Context, ssa: &SsaCfg<'_>, op: OpId, args: A) -> Result<(), String>;
}
