//! mliruno 上下文：`Context`（相对单例）、`Operation`，以及 `Op` / `Dialect` / `TypeTrait` / `AttrTrait`
//! 等基础 trait；IR 的原始数据（id、字符串、类型、属性、常量等）也在这里。

#![no_std]

extern crate alloc;

mod context;
// borrowed from the old mliruno mlircontext as it is: its keywords read by `TryFrom<&str>`
#[allow(clippy::try_from_instead_of_from_str)]
mod data;
mod diag;
mod dialect;
mod op;
mod operation;
mod traits;
// borrowed from the old mliruno mlircontext as they are
#[allow(clippy::should_implement_trait, clippy::needless_range_loop, clippy::result_unit_err, clippy::manual_div_ceil)]
mod values;

pub use context::Context;
pub use data::{Attribute, BlockId, Dim, Extended, FloatKind, FunctionType, Id, NamedAttr, OpId, RegionId, Shaped, ShapedKind, Signedness, Str, Type, ValueId};
pub use diag::{Diagnostic, Diagnostics, Severity};
pub use dialect::{Dialect, OpTable};
pub use op::Op;
pub use operation::{Ids, Operation, Part};
pub use traits::{AttrTrait, TypeTrait};
pub use values::{AffineBin, AffineExpr, AffineMap, ApFloat, ApInt, Const, Error, IntegerSet, IntoStatic, Loc, Reborrow, Scalar, Sep, Signature, StridedLayout, Untyped, WideFloat, UNKNOWN_LOC};
