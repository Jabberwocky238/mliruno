//! mlirpass's side of MLIR 23.1.5's `tensor` dialect: the folds of its ops and its canonicalization
//! patterns (one file per op, sharing `_canonicalize.rs`); its constants are arith's. Not yet:
//! `FoldTensorCastProducerOp` and `DimOfDestStyleOp`, which need DestinationStyleOpInterface.

use mlirformat::tensor;

use crate::dialects::arith::ArithConstants;
use crate::rewrite::{BothPatterns, Canonicalize, DialectRewrites};

mod _canonicalize;
mod bitcast;
mod cast;
mod collapse_shape;
mod concat;
mod dim;
mod empty;
mod expand_shape;
mod extract;
mod extract_slice;
mod from_elements;
mod gather;
mod generate;
mod insert;
mod insert_slice;
mod pad;
mod parallel_insert_slice;
mod rank;
mod reshape;
mod splat;

use _canonicalize::TensorRegistry;

impl<'a, O: TensorRegistry<'a>> DialectRewrites<'a, O> for mlirformat::tensor::TensorDialect<'a> {
    type Folds = (tensor::ConcatOp<'a>, (tensor::DimOp<'a>, (tensor::ExtractOp<'a>, (tensor::FromElementsOp<'a>, (tensor::GatherOp<'a>, (tensor::InsertOp<'a>, (tensor::RankOp<'a>, (tensor::ReshapeOp<'a>, (tensor::ExpandShapeOp<'a>, (tensor::CollapseShapeOp<'a>, (tensor::ExtractSliceOp<'a>, (tensor::InsertSliceOp<'a>, (tensor::PadOp<'a>, (tensor::SplatOp<'a>, ()))))))))))))));
    type Canonicalizations = BothPatterns<<tensor::BitcastOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<tensor::CastOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<tensor::CollapseShapeOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<tensor::ConcatOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<tensor::DimOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<tensor::EmptyOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<tensor::ExpandShapeOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<tensor::ExtractOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<tensor::ExtractSliceOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<tensor::GenerateOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<tensor::InsertSliceOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<tensor::PadOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<tensor::ParallelInsertSliceOp<'a> as Canonicalize<'a, O>>::Patterns, ()>>>>>>>>>>>>>;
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
mlirpass::interfaces!(mlirformat::tensor::TensorDialect {});
