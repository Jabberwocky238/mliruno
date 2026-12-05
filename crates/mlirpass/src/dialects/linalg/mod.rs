//! mlirpass's side of MLIR 23.1.5's `linalg` dialect: the folds of its ops and its canonicalization
//! patterns (one file per op, sharing `_canonicalize.rs`; the named ops' folds in `_structured.rs`);
//! its constants are arith's. Not yet, waiting on mlirformat: the indexing maps of the named ops
//! (OpDSL) and DestinationStyleOpInterface, so the patterns over any structured op work on those
//! whose maps and inits are known here.

use mlirformat::linalg;

use crate::dialects::arith::ArithConstants;
use crate::rewrite::{BothPatterns, Canonicalize, DialectRewrites};

mod _canonicalize;
mod _structured;
mod broadcast;
mod copy;
mod fill;
mod generic;
mod index;
mod pack;
mod softmax;
mod transpose;
mod unpack;

use _canonicalize::{EraseDeadLinalgOp, FoldConcatsOfFill, FoldFillWithCollapse, FoldFillWithExpand, FoldFillWithPad, FoldFillWithTensorExtract, FoldInsertPadIntoFill, FoldTensorCastConsumerOp, InferStaticShapeOfOperands, LinalgRegistry};
use _structured::LinalgFolds;

impl<'a, O: LinalgRegistry<'a>> DialectRewrites<'a, O> for mlirformat::linalg::LinalgDialect<'a> {
    type Folds = LinalgFolds<'a>;
    type Canonicalizations = BothPatterns<<linalg::Broadcast<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<linalg::Copy<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<linalg::Generic<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<linalg::PackOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<linalg::Transpose<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<linalg::UnPackOp<'a> as Canonicalize<'a, O>>::Patterns, (EraseDeadLinalgOp, (FoldTensorCastConsumerOp, (InferStaticShapeOfOperands, (FoldConcatsOfFill, (FoldFillWithTensorExtract, (FoldFillWithPad, (FoldFillWithCollapse, (FoldFillWithExpand, (FoldInsertPadIntoFill, ())))))))))>>>>>>;
    type Constants = ArithConstants;

    // upstream's inliner interface of the dialect: its ops may be inlined anywhere

    fn is_legal_to_inline_op(_: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, _: mlircontext::RegionId, _: bool) -> bool {
        true
    }

    fn is_legal_to_inline_region(_: &mlircontext::SSA<'a, O>, _: mlircontext::RegionId, _: mlircontext::RegionId, _: bool) -> bool {
        true
    }
}

// The dialect's ops of mlirpass's interfaces (none listed yet)
mlirpass::interfaces!(mlirformat::linalg::LinalgDialect {});
