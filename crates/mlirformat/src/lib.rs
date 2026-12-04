#![no_std]
#![feature(negative_impls)]

extern crate alloc;

extern crate self as mlirformat;

mod affine_expr;
pub use affine_expr::{Cmp as AffineCmpText, Expr as AffineExprText, Map as AffineMapText, Op as AffineOpText, Set as IntegerSetText};
pub use ir::*;
pub use op::*;
#[macro_use]
mod ir;
mod op;
mod dialects;



mod values;

mod print;
mod parse;

pub use mlirformat_macros as mlir;
pub use ir::{BlockId, OpId, RegionId, ValueId};
pub use ir::{DenseBlock, DenseBlockId, DenseOp, DenseOpId, DenseRegion, DenseRegionId, DenseValue, DenseValueId, Index};
pub use ir::{BlockNode, Ir, Source};
pub use ir::{Head, Id, IdVec, Name, NameTable, StrAt};
pub use op::Plugin;
pub use op::{never_ahead, Directive};
pub use parse::{Slots, View};

pub use op::{Effect, EffectKind, EffectOn, Effects, OpRef, OpTraits, TraitSet, Traits};
pub use values::*;
pub use ir::{DialectRules, Invalid, Verifier, Verify};
pub use op::{OdsElem, Order as OdsOrder, Pick as OdsPick, Sign as OdsSign, TypeOf as OdsTypeOf, C as OdsAttr, K as OdsKind};

#[doc(hidden)]
pub use {alloc::boxed::Box as __Box, alloc::vec as __vec, alloc::vec::Vec as __Vec, serde as __serde};
