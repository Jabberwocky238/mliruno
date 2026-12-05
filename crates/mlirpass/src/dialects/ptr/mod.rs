//! mlirpass's side of MLIR 23.1.5's `ptr` dialect: the folds of its ops (one file each, sharing
//! `_fold.rs`); no canonicalization patterns, no constants made

use mlircontext::Contains;
use mlirformat::ptr::{ConstantOp, FromPtrOp, PtrAddOp, ToPtrOp};

use crate::rewrite::{DialectRewrites, NoConstants};

mod _fold;
mod constant;
mod from_ptr;
mod ptr_add;
mod to_ptr;

use _fold::PtrRegistry;

impl<'a, O: PtrRegistry<'a> + Contains<PtrAddOp<'a>>> DialectRewrites<'a, O> for mlirformat::ptr::PtrDialect<'a> {
    type Folds = (ConstantOp<'a>, (FromPtrOp<'a>, (ToPtrOp<'a>, (PtrAddOp<'a>, ()))));
    type Canonicalizations = ();
    type Constants = NoConstants;
}

// The dialect's ops of mlirpass's interfaces (none listed yet)
mlirpass::interfaces!(mlirformat::ptr::PtrDialect {});
