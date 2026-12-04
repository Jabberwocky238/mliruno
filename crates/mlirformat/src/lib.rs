#![no_std]
#![feature(negative_impls)]

extern crate alloc;

extern crate self as mlirformat;

macro_rules! ast {
    ($($(#[$m:meta])* $vis:vis $kw:ident $name:ident $(<$lt:lifetime>)? { $($body:tt)* })*) => {$(
        $(#[$m])*
        #[repr(C)]
        #[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
        $vis $kw $name $(<$lt>)? { $($body)* }
    )*};
}

macro_rules! keywords {
    ($($(#[$m:meta])* $vis:vis enum $name:ident { $($var:ident = $s:literal),* $(,)? })*) => {$(
        $(#[$m])*
        #[repr(C)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, ::serde::Serialize, ::serde::Deserialize)]
        $vis enum $name { $($var),* }

        impl ::core::fmt::Display for $name {
            #[inline]
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                f.write_str(match self { $(Self::$var => $s),* })
            }
        }

        impl TryFrom<&str> for $name {
            type Error = ();
            #[inline]
            fn try_from(s: &str) -> Result<Self, ()> {
                match s { $($s => Ok(Self::$var),)* _ => Err(()) }
            }
        }
    )*};
}

mod affine_expr;
pub use affine_expr::{Cmp as AffineCmpText, Expr as AffineExprText, Map as AffineMapText, Op as AffineOpText, Set as IntegerSetText};
mod interfaces;
pub use interfaces::*;
mod common;
mod dialects;
mod directives;
mod ids;
mod numbering;
mod ir;
mod mliropt;
mod names;
mod plugin;
mod text;

mod syntax;

mod traits;

mod values;

mod verifier;
mod print;
mod parse;

pub use mlirformat_macros as mlir;
pub use ids::{BlockId, OpId, RegionId, ValueId};
pub use numbering::{DenseBlock, DenseBlockId, DenseOp, DenseOpId, DenseRegion, DenseRegionId, DenseValue, DenseValueId, Index};
pub use ir::{BlockNode, Ir, Source};
pub use mliropt::*;
pub use names::{Head, Id, IdVec, Name, NameTable, StrAt};
pub use plugin::Plugin;
pub use directives::{never_ahead, Directive};
pub use parse::{Slots, View};

pub use traits::{Effect, EffectKind, EffectOn, Effects, OpRef, OpTraits, TraitSet, Traits};
pub use values::*;
pub use verifier::{DialectRules, Invalid, OdsAttr, OdsElem, OdsKind, OdsOrder, OdsPick, OdsSign, OdsTypeOf, Verifier, Verify};

#[doc(hidden)]
pub use {alloc::boxed::Box as __Box, alloc::vec as __vec, alloc::vec::Vec as __Vec, serde as __serde};
