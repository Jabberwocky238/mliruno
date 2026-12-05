//! mlirpass's side of MLIR 23.1.5's `quant` dialect: the folds of its casts (one file each, sharing
//! `_fold.rs`); it has no canonicalization patterns and makes no constants

use mlircontext::{Contains, Registry};
use mlirformat::quant::{DequantizeCastOp, QuantizeCastOp, StorageCastOp};

use crate::rewrite::{DialectRewrites, NoConstants};

mod _fold;
mod dcast;
mod qcast;
mod scast;

impl<'a, O: Registry + Contains<DequantizeCastOp<'a>> + Contains<QuantizeCastOp<'a>> + Contains<StorageCastOp<'a>>> DialectRewrites<'a, O> for mlirformat::quant::QuantDialect<'a> {
    type Folds = (DequantizeCastOp<'a>, (QuantizeCastOp<'a>, (StorageCastOp<'a>, ())));
    type Canonicalizations = ();
    type Constants = NoConstants;
}

// The dialect's ops of mlirpass's interfaces (none listed yet)
mlirpass::interfaces!(mlirformat::quant::QuantDialect {});
