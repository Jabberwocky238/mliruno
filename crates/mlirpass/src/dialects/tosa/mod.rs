//! mlirpass's side of MLIR 23.1.5's `tosa` dialect: the folds of its ops and its canonicalization
//! patterns (one file per op, sharing `_canonicalize.rs`), its constants

use mlirformat::tosa;

use crate::rewrite::{BothPatterns, Canonicalize, DialectRewrites};

mod _canonicalize;
mod abs;
mod add;
mod add_shape;
mod argmax;
mod avg_pool2d;
mod avg_pool2d_adaptive;
mod cast;
mod cast_to_block_scaled;
mod clamp;
mod concat;
mod concat_shape;
mod r#const;
mod const_shape;
mod conv2d;
mod depthwise_conv2d;
mod dim;
mod div_ceil_shape;
mod div_floor_shape;
mod equal;
mod exp2_shape;
mod greater;
mod greater_equal;
mod intdiv;
mod log2_ceil_shape;
mod log2_floor_shape;
mod max_pool2d;
mod max_pool2d_adaptive;
mod max_shape;
mod min_shape;
mod mod_shape;
mod mul;
mod mul_shape;
mod negate;
mod pad;
mod reciprocal;
mod reduce_all;
mod reduce_any;
mod reduce_max;
mod reduce_min;
mod reduce_product;
mod reduce_sum;
mod reshape;
mod resize;
mod reverse;
mod row_gather;
mod select;
mod slice;
mod slice_shape;
mod sub;
mod sub_shape;
mod tile;
mod transpose;

use _canonicalize::{TosaConstants, TosaRegistry};

impl<'a, O: TosaRegistry<'a>> DialectRewrites<'a, O> for mlirformat::tosa::TosaDialect<'a> {
    type Folds = (tosa::ConstOp<'a>, (tosa::ConstShapeOp<'a>, (tosa::AddOp<'a>, (tosa::SubOp<'a>, (tosa::MulOp<'a>, (tosa::IntDivOp<'a>, (tosa::GreaterOp<'a>, (tosa::GreaterEqualOp<'a>, (tosa::EqualOp<'a>, (tosa::CastOp<'a>, (tosa::ReduceAllOp<'a>, (tosa::ReduceAnyOp<'a>, (tosa::ReduceMaxOp<'a>, (tosa::ReduceMinOp<'a>, (tosa::ReduceProductOp<'a>, (tosa::ReduceSumOp<'a>, (tosa::ReshapeOp<'a>, (tosa::PadOp<'a>, (tosa::ResizeOp<'a>, (tosa::ReverseOp<'a>, (tosa::SliceOp<'a>, (tosa::SelectOp<'a>, (tosa::TileOp<'a>, (tosa::TransposeOp<'a>, (tosa::NegateOp<'a>, (tosa::AbsOp<'a>, (tosa::ReciprocalOp<'a>, (tosa::ArgMaxOp<'a>, (tosa::DimOp<'a>, (tosa::AddShapeOp<'a>, (tosa::SubShapeOp<'a>, (tosa::MulShapeOp<'a>, (tosa::DivCeilShapeOp<'a>, (tosa::DivFloorShapeOp<'a>, (tosa::ModShapeOp<'a>, (tosa::MaxShapeOp<'a>, (tosa::MinShapeOp<'a>, (tosa::Exp2ShapeOp<'a>, (tosa::Log2CeilShapeOp<'a>, (tosa::Log2FloorShapeOp<'a>, (tosa::ConcatShapeOp<'a>, (tosa::SliceShapeOp<'a>, ()))))))))))))))))))))))))))))))))))))))))));
    type Canonicalizations = BothPatterns<<tosa::AvgPool2dOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<tosa::AvgPool2dAdaptiveOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<tosa::CastOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<tosa::CastToBlockScaledOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<tosa::ClampOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<tosa::ConcatOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<tosa::Conv2DOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<tosa::DepthwiseConv2DOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<tosa::MaxPool2dOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<tosa::MaxPool2dAdaptiveOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<tosa::RowGatherOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<tosa::SelectOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<tosa::SliceOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<tosa::TileOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<tosa::TransposeOp<'a> as Canonicalize<'a, O>>::Patterns, ()>>>>>>>>>>>>>>>;
    type Constants = TosaConstants;

    // upstream's inliner interface of the dialect: its ops may be inlined anywhere

    fn is_legal_to_inline_op(_: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, _: mlircontext::RegionId, _: bool) -> bool {
        true
    }

    fn is_legal_to_inline_region(_: &mlircontext::SSA<'a, O>, _: mlircontext::RegionId, _: mlircontext::RegionId, _: bool) -> bool {
        true
    }
}

// The dialect's ops of mlirpass's interfaces (none listed yet)
mlirpass::interfaces!(mlirformat::tosa::TosaDialect {});
