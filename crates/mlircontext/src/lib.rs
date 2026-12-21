//! mliruno 上下文：`Context`（相对单例）、`Operation`，以及 `Op` / `TypeTrait` / `AttrTrait`
//! 等基础 trait；IR 的原始数据（id、字符串、类型、属性、常量等）也在这里。

extern crate alloc;

mod abi;
mod bit_wide;
mod context;
// borrowed from the old mliruno mlircontext as it is: its keywords read by `TryFrom<&str>`
#[allow(clippy::try_from_instead_of_from_str)]
mod data;
mod diag;
mod hash;
mod interned;
mod interner;
mod op;
mod operation;
mod slot;
mod trait_names;
mod traits;
// borrowed from the old mliruno mlircontext as they are
#[allow(clippy::should_implement_trait, clippy::needless_range_loop, clippy::result_unit_err, clippy::manual_div_ceil)]
mod values;

pub use abi::{ABI, AbiArgs, AbiCall, AbiClass, AbiLoc};
pub use bit_wide::BitWide;
pub use context::{Context, Interners};
pub use data::{Attribute, BlockId, Dim, Extended, FloatKind, FunctionType, Id, NamedAttr, OpId, RegionId, Shaped, ShapedKind, Signedness, Str, Type, ValueId};
pub use diag::{Diagnostic, Diagnostics, Severity};
pub use hash::{IdHasher, IdMap, IdSet};
pub use interned::{Attr, KindSlots, Sym, Ty, TypeData};
pub use interner::Interner;
pub use op::Op;
pub use operation::{Ids, Operation, OperationState, Part};
pub use slot::{Slot, SlotArity};
pub use trait_names::Traits;
pub use traits::{AttrTrait, TypeTrait};
pub use values::{AffineBin, AffineExpr, AffineMap, ApFloat, ApInt, Const, Error, FloatBits, IntBits, AffineSet, IntoStatic, Loc, MemRefType, Reborrow, Scalar, Sep, ShapedType, Signature, StridedLayout, TensorType, Untyped, VectorType, WideFloat, UNKNOWN_LOC};
