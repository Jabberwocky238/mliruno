//! mlircontext: the core of MLIR in Rust, upstream's `mlir/IR`.
//!
//! * [`SSA`]: the one IR, to read and to change, with use-def. A reader builds it, a printer, a
//!   verifier, a pass and an exporter work on it.
//! * A registry ([`Registry`]): an enum of every op a program knows. Which dialects there are and
//!   what each op can do is fixed by its type when the program compiles; `Contains<T>`: it has op
//!   `T`. mlirformat's `#[mlir::dialect]` and `#[mlir::registry]` write them.
//!
//! No dynamic dispatch, no reflection: no `dyn Op`, no `TypeId`, no `Any`, no registry looked up
//! at run time.

#![no_std]

extern crate alloc;

// copied from mlirformat as it is: its keywords read by `TryFrom<&str>`, as mlirformat's callers do
#[allow(clippy::try_from_instead_of_from_str)]
mod data;
mod diag;
mod op;
mod ssa;
mod traits;
// moved from mlirformat as they are: their own arithmetic by name (`AffineExpr::add`), as mlirformat's
// callers write it
#[allow(clippy::should_implement_trait, clippy::needless_range_loop, clippy::result_unit_err, clippy::manual_div_ceil)]
mod values;

pub use data::{Attribute, BlockId, Dim, Extended, FloatKind, FunctionType, Id, NamedAttr, OpId, RegionId, Shaped, ShapedKind, Signedness, Str, Type, ValueId};
pub use diag::{Diagnostic, Diagnostics, Severity};
pub use op::{Arity, Contains, Group, Op, OpSpec, Registry};
pub use ssa::{At, BlockOps, Def, Ids, Mapping, OperationState, Part, Preorder, Resource, SsaError, Use, SSA};
pub use values::{AffineBin, AffineExpr, AffineMap, ApFloat, ApInt, Const, Error, IntegerSet, IntoStatic, Loc, Reborrow, Scalar, Sep, Signature, StridedLayout, Untyped, WideFloat, UNKNOWN_LOC};
pub use traits::{Effect, EffectKind, EffectOn, Effects, OpRef, OpTraits, TraitSet, Traits};

#[doc(hidden)]
pub use {alloc::boxed::Box as __Box, alloc::vec as __vec, alloc::vec::Vec as __Vec};
