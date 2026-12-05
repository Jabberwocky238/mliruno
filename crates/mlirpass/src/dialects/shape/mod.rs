//! mlirpass's side of MLIR 23.1.5's `shape` dialect: the folds of its ops and its canonicalization
//! patterns (one file per op, sharing `_canonicalize.rs`), its constants

use mlircontext::Contains;
use mlirformat::shape;

use crate::rewrite::{BothPatterns, Canonicalize, DialectRewrites};

mod _canonicalize;
mod add;
mod any;
mod assuming;
mod assuming_all;
mod broadcast;
mod concat;
mod const_shape;
mod const_size;
mod const_witness;
mod cstr_broadcastable;
mod cstr_eq;
mod cstr_require;
mod dim;
mod div;
mod from_extents;
mod get_extent;
mod index_to_size;
mod is_broadcastable;
mod max;
mod min;
mod mul;
mod num_elements;
mod rank;
mod shape_eq;
mod shape_of;
mod size_to_index;
mod split_at;
mod to_extent_tensor;

use _canonicalize::{ExtractFromShapeOfExtentTensor, ShapeConstants, ShapeOfCastExtentTensor, ShapeRegistry, TensorCastConstShape};

impl<'a, O: ShapeRegistry<'a> + Contains<shape::AnyOp<'a>> + Contains<shape::AddOp<'a>> + Contains<shape::MulOp<'a>> + Contains<shape::DivOp<'a>> + Contains<shape::AssumingAllOp<'a>> + Contains<shape::BroadcastOp<'a>> + Contains<shape::ConcatOp<'a>> + Contains<shape::ConstShapeOp<'a>> + Contains<shape::ConstSizeOp<'a>> + Contains<shape::ConstWitnessOp<'a>> + Contains<shape::CstrBroadcastableOp<'a>> + Contains<shape::CstrEqOp<'a>> + Contains<shape::CstrRequireOp<'a>> + Contains<shape::IndexToSizeOp<'a>> + Contains<shape::SizeToIndexOp<'a>> + Contains<shape::DimOp<'a>> + Contains<shape::ShapeEqOp<'a>> + Contains<shape::FromExtentsOp<'a>> + Contains<shape::GetExtentOp<'a>> + Contains<shape::IsBroadcastableOp<'a>> + Contains<shape::RankOp<'a>> + Contains<shape::NumElementsOp<'a>> + Contains<shape::MaxOp<'a>> + Contains<shape::MinOp<'a>> + Contains<shape::SplitAtOp<'a>> + Contains<shape::ToExtentTensorOp<'a>>> DialectRewrites<'a, O> for mlirformat::shape::ShapeDialect<'a> {
    type Folds = (shape::AnyOp<'a>, (shape::AddOp<'a>, (shape::MulOp<'a>, (shape::DivOp<'a>, (shape::AssumingAllOp<'a>, (shape::BroadcastOp<'a>, (shape::ConcatOp<'a>, (shape::ConstShapeOp<'a>, (shape::ConstSizeOp<'a>, (shape::ConstWitnessOp<'a>, (shape::CstrBroadcastableOp<'a>, (shape::CstrEqOp<'a>, (shape::CstrRequireOp<'a>, (shape::IndexToSizeOp<'a>, (shape::SizeToIndexOp<'a>, (shape::DimOp<'a>, (shape::ShapeEqOp<'a>, (shape::FromExtentsOp<'a>, (shape::GetExtentOp<'a>, (shape::IsBroadcastableOp<'a>, (shape::RankOp<'a>, (shape::NumElementsOp<'a>, (shape::MaxOp<'a>, (shape::MinOp<'a>, (shape::SplitAtOp<'a>, (shape::ToExtentTensorOp<'a>, ()))))))))))))))))))))))))));
    type Canonicalizations = BothPatterns<<shape::AssumingOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<shape::AssumingAllOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<shape::BroadcastOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<shape::CstrBroadcastableOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<shape::CstrEqOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<shape::IndexToSizeOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<shape::IsBroadcastableOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<shape::RankOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<shape::ShapeOfOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<shape::SizeToIndexOp<'a> as Canonicalize<'a, O>>::Patterns, (TensorCastConstShape, (ShapeOfCastExtentTensor, (ExtractFromShapeOfExtentTensor, ())))>>>>>>>>>>;
    type Constants = ShapeConstants;

    // upstream's inliner interface of the dialect: its ops may be inlined anywhere

    fn is_legal_to_inline_op(_: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, _: mlircontext::RegionId, _: bool) -> bool {
        true
    }

    fn is_legal_to_inline_region(_: &mlircontext::SSA<'a, O>, _: mlircontext::RegionId, _: mlircontext::RegionId, _: bool) -> bool {
        true
    }
}

// The dialect's ops of mlirpass's interfaces (none listed yet)
mlirpass::interfaces!(mlirformat::shape::ShapeDialect {});
