//! mlirpass's side of MLIR 23.1.5's `vector` dialect: the folds of its ops and its canonicalization
//! patterns (one file per op, sharing `_canonicalize.rs` and `_ir.rs`), the patterns it adds to
//! arith's adds; its constants are arith's

use mlirformat::vector;

use crate::dialects::arith::ArithConstants;
use crate::rewrite::{BothPatterns, Canonicalize, DialectRewrites};

mod _canonicalize;
mod _cast_consumer;
mod _ir;
mod bitcast;
mod broadcast;
mod compressstore;
mod constant_mask;
mod create_mask;
mod expandload;
mod extract;
mod extract_strided_slice;
mod from_elements;
mod gather;
mod insert;
mod insert_strided_slice;
mod interleave;
mod load;
mod mask;
mod maskedload;
mod maskedstore;
mod multi_reduction;
mod reduction;
mod scatter;
mod shape_cast;
mod shuffle;
mod step;
mod store;
mod to_elements;
mod transfer_read;
mod transfer_write;
mod transpose;

use _canonicalize::{CanonicalizeContractAddF, CanonicalizeContractAddI};
use _ir::VectorRegistry;

impl<'a, O: VectorRegistry<'a>> DialectRewrites<'a, O> for mlirformat::vector::VectorDialect<'a> {
    type Folds = (vector::ExtractOp<'a>, (vector::InsertOp<'a>, (vector::BroadcastOp<'a>, (vector::Shuffle<'a>, (vector::ShapeCastOp<'a>, (vector::BitCastOp<'a>, (vector::TransposeOp<'a>, (vector::FromElementsOp<'a>, (vector::ToElementsOp<'a>, (vector::ConstantMaskOp<'a>, (vector::MaskOp<'a>, (vector::MultiDimReductionOp<'a>, (vector::InsertStridedSliceOp<'a>, (vector::ExtractStridedSliceOp<'a>, (vector::LoadOp<'a>, (vector::MaskedLoadOp<'a>, (vector::StoreOp<'a>, (vector::MaskedStoreOp<'a>, (vector::TransferReadOp<'a>, (vector::TransferWriteOp<'a>, ()))))))))))))))))))));
    type Canonicalizations = BothPatterns<<vector::BroadcastOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<vector::CompressStoreOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<vector::CreateMaskOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<vector::ExpandLoadOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<vector::ExtractOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<vector::ExtractStridedSliceOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<vector::FromElementsOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<vector::GatherOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<vector::InsertOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<vector::InsertStridedSliceOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<vector::InterleaveOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<vector::MaskOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<vector::MaskedLoadOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<vector::MaskedStoreOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<vector::MultiDimReductionOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<vector::ReductionOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<vector::ScatterOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<vector::ShapeCastOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<vector::Shuffle<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<vector::StepOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<vector::ToElementsOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<vector::TransferReadOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<vector::TransferWriteOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<vector::TransposeOp<'a> as Canonicalize<'a, O>>::Patterns, (CanonicalizeContractAddI, (CanonicalizeContractAddF, ()))>>>>>>>>>>>>>>>>>>>>>>>>;
    type Constants = ArithConstants;

    // upstream's inliner interface of the dialect: its ops may be inlined anywhere

    fn is_legal_to_inline_op(_: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, _: mlircontext::RegionId, _: bool) -> bool {
        true
    }

    fn is_legal_to_inline_region(_: &mlircontext::SSA<'a, O>, _: mlircontext::RegionId, _: mlircontext::RegionId, _: bool) -> bool {
        true
    }
}

// The dialect's ops of mlirpass's interfaces
mlirpass::interfaces!(mlirformat::vector::VectorDialect {
    MemorySpaceCastConsumerOpInterface(TransferReadOp, TransferWriteOp, LoadOp, StoreOp, MaskedLoadOp, MaskedStoreOp, GatherOp, ScatterOp, ExpandLoadOp, CompressStoreOp)
});
