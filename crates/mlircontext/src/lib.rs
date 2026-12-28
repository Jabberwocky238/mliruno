//! mliruno 上下文：`Context`（相对单例）、`Operation`，以及 `Op` / `TypeTrait` / `AttrTrait`
//! 等基础 trait；IR 的原始数据（id、字符串、类型、属性、常量等）也在这里。

extern crate alloc;

mod abi;
// borrowed from the old mliruno mlircontext as it is
#[allow(clippy::should_implement_trait, clippy::needless_range_loop, clippy::result_unit_err)]
mod affine;
mod bit_wide;
mod constant;
mod context;
// borrowed from the old mliruno mlircontext as it is: its keywords read by `TryFrom<&str>`
#[allow(clippy::try_from_instead_of_from_str)]
mod data;
mod diag;
mod error;
mod hash;
mod interned;
mod interner;
mod loc;
// borrowed from the old mliruno mlircontext as it is
#[allow(clippy::should_implement_trait, clippy::needless_range_loop, clippy::manual_div_ceil)]
mod num;
mod op;
mod operation;
mod owned;
mod shaped;
mod slot;
mod text;
mod trait_names;
mod traits;

pub use abi::{ABI, AbiArgs, AbiCall, AbiClass, AbiLoc};
pub use affine::{AffineExpr, AffineMap, AffineSet, Bin as AffineBin};
pub use bit_wide::BitWide;
pub use constant::{Const, FloatBits, IntBits, Scalar};
pub use context::{Context, Interners};
pub use data::{Attribute, BlockId, Dim, Extended, FloatKind, FunctionType, Id, NamedAttr, OpId, RegionId, Shaped, ShapedKind, Signedness, Str, Type, ValueId};
pub use diag::{Diagnostic, Diagnostics, Severity};
pub use error::Error;
pub use hash::{IdHasher, IdMap, IdSet};
pub use interned::{Attr, KindSlots, Sym, Ty, TypeData};
pub use interner::Interner;
pub use loc::{Loc, UNKNOWN_LOC};
pub use num::{ApFloat, ApInt, WideFloat};
pub use op::Op;
pub use operation::{Ids, Operation, OperationState, Part};
pub use owned::{IntoStatic, Reborrow};
pub use shaped::{MemRefType, ShapedType, StridedLayout, TensorType, VectorType};
pub use slot::{Slot, SlotArity};
pub use text::{Sep, Signature, Untyped};
pub use trait_names::Traits;
pub use traits::{AttrTrait, TypeTrait};
