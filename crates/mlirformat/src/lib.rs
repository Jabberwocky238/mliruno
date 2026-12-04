#![no_std]
#![feature(negative_impls)]

extern crate alloc;

extern crate self as mlirformat;

pub use ir::*;
pub use op::*;
pub use interfaces::*;
#[macro_use]
mod ir;
mod op;
mod interfaces;
mod dialects;



mod values;

mod print;
mod parse;

// the proc macros, `crate::mlir::op` in the crate (not exported: users name mliruno-macros)
use mliruno_macros as mlir;
// The IR's data and values are mlircontext's (SPEC phase 4): named here for the crate's own paths
// (`crate::Type`), not exported
#[allow(unused_imports)]
use mlircontext::{AffineBin, AffineExpr, AffineMap, ApFloat, ApInt, Attribute, BlockId, Const, Dim, Error, Extended, FloatKind, FunctionType, Id, IntegerSet, IntoStatic, Loc, NamedAttr, OpId, Reborrow, RegionId, Scalar, Sep, Shaped, ShapedKind, Signature, Signedness, Str, StridedLayout, Type, UNKNOWN_LOC, Untyped, ValueId, WideFloat};
pub use ir::{DenseBlock, DenseBlockId, DenseOp, DenseOpId, DenseRegion, DenseRegionId, DenseValue, DenseValueId, Index};
pub use ir::{BlockNode, Ir, Source};
pub use ir::{Head, IdVec, Name, NameTable, StrAt};
pub use op::Plugin;
pub use op::{never_ahead, Directive};
pub use parse::{ParseAttr, ParseExtended, Read, Slots, View};

pub use op::{Effect, EffectKind, EffectOn, Effects, OpRef, OpTraits, TraitSet, Traits};
pub use values::*;
pub use ir::{GroupCheck, Invalid, VerifyCx, VerifyDialect, VerifyGroup, VerifyOp};
pub use op::{OdsElem, Order as OdsOrder, Pick as OdsPick, Sign as OdsSign, TypeOf as OdsTypeOf, C as OdsAttr, K as OdsKind, Cmp as OdsCmp, Tp as OdsType, Match as OdsMatch, What as OdsWhat, Xf as OdsXf};

#[doc(hidden)]
pub use {alloc::boxed::Box as __Box, alloc::vec as __vec, alloc::vec::Vec as __Vec, serde as __serde};
