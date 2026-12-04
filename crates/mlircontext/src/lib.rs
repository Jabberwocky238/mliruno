//! mlircontext: the core of MLIR in Rust, upstream's `mlir/IR`.
//!
//! * [`SSA`]: the one IR, to read and to change, with use-def. A reader builds it, a printer, a
//!   verifier, a pass and an exporter work on it.
//! * An op set: an enum of every op a program knows ([`DialectSet`]). It is the registry: which
//!   dialects there are and what each op can do is fixed by its type when the program compiles.
//!   A dialect is declared once, `#[dialect(..)]`; a set of dialects is `#[derive(DialectSet)]`
//!   (both of `mliruno-macros`, the macros of every crate of mliruno).
//!
//! No dynamic dispatch, no reflection: no `dyn Op`, no `TypeId`, no `Any`, no registry looked up
//! at run time.

#![no_std]

extern crate alloc;

extern crate self as mlircontext;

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
pub use op::{Arity, Contains, Dialect, Embed, Group, Leaf, Op, DialectSet, OpSpec};
pub use ssa::{At, BlockOps, Def, Ids, Mapping, New, Part, Preorder, Resource, SsaError, Use, SSA};
pub use values::{AffineBin, AffineExpr, AffineMap, ApFloat, ApInt, Const, Error, IntegerSet, IntoStatic, Loc, Reborrow, Scalar, Sep, Signature, StridedLayout, Untyped, WideFloat, UNKNOWN_LOC};
pub use traits::{Effect, EffectKind, EffectOn, Effects, OpRef, OpTraits, TraitSet, Traits};

#[doc(hidden)]
pub use op::__in_dialect;
#[doc(hidden)]
pub use {alloc::boxed::Box as __Box, alloc::vec as __vec, alloc::vec::Vec as __Vec};
