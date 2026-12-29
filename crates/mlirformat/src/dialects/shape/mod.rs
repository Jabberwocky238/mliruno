//! shape 方言（按上游 ShapeOps.td 由 td_dialect.py 生成；上游手写 parse/print 的 op 暂只读写通用形式）。
//! 注册哪些 op 由使用者负责。

#[allow(unused_imports)]
use alloc::string::String;
#[allow(unused_imports)]
use alloc::vec::Vec;

#[allow(unused_imports)]
use mlircontext::{RegionId, Ty, ValueId};

#[allow(unused_imports)]
use crate::mlir;

use crate::traits::{AssumingAllInputs, CstrBroadcastableShapes, IndexElementsAttr, IndexTensor, Shape_AnyShapeOrSizeType, Shape_ExtentTensorType, Shape_ShapeOrExtentTensorType, Shape_ShapeOrSizeType, Shape_ShapeType, Shape_SizeOrIndexType, Shape_SizeType, Shape_ValueShapeType, Shape_WitnessType, ShapedOrValueShape, ValueAsShapeArg};
use crate::verifys::{ShapeOrExtentTensor, SizeOrIndex, YieldMatchesParent};
mod types;
pub use types::{ShapeType, SizeType, ValueShapeType, WitnessType};

#[mlir::dialect(
    "shape",
    types(
        ShapeType,
        SizeType,
        ValueShapeType,
        WitnessType
    )
)]
pub struct ShapeDialect;

impl ShapeDialect {
    /// 注册了本方言全部 op 的方言（`dialect!(Shape)` 转调这里）；`default()` 是空表。
    pub fn all() -> Self {
        use crate::Dialect as _;
        let mut d = Self::default();
        d.register_op::<AddOp>();
        d.register_op::<AnyOp>();
        d.register_op::<AssumingAllOp>();
        d.register_op::<AssumingOp>();
        d.register_op::<AssumingYieldOp>();
        d.register_op::<BroadcastOp>();
        d.register_op::<ConcatOp>();
        d.register_op::<ConstShapeOp>();
        d.register_op::<ConstSizeOp>();
        d.register_op::<ConstWitnessOp>();
        d.register_op::<CstrBroadcastableOp>();
        d.register_op::<CstrEqOp>();
        d.register_op::<CstrRequireOp>();
        d.register_op::<DebugPrintOp>();
        d.register_op::<DimOp>();
        d.register_op::<DivOp>();
        d.register_op::<FromExtentTensorOp>();
        d.register_op::<FromExtentsOp>();
        d.register_op::<FuncOp>();
        d.register_op::<FunctionLibraryOp>();
        d.register_op::<GetExtentOp>();
        d.register_op::<IndexToSizeOp>();
        d.register_op::<IsBroadcastableOp>();
        d.register_op::<MaxOp>();
        d.register_op::<MeetOp>();
        d.register_op::<MinOp>();
        d.register_op::<MulOp>();
        d.register_op::<NumElementsOp>();
        d.register_op::<RankOp>();
        d.register_op::<ReduceOp>();
        d.register_op::<ReturnOp>();
        d.register_op::<ShapeEqOp>();
        d.register_op::<ShapeOfOp>();
        d.register_op::<SizeToIndexOp>();
        d.register_op::<SplitAtOp>();
        d.register_op::<ToExtentTensorOp>();
        d.register_op::<ValueAsShapeOp>();
        d.register_op::<ValueOfOp>();
        d.register_op::<WithOp>();
        d.register_op::<YieldOp>();
        d
    }
}

mod add;
#[cfg(test)]
mod test_verify;
mod any;
mod assuming_all;
mod assuming;
mod assuming_yield;
mod broadcast;
mod concat;
mod const_shape;
mod const_size;
mod const_witness;
mod cstr_broadcastable;
mod cstr_eq;
mod cstr_require;
mod debug_print;
mod dim;
mod div;
mod from_extent_tensor;
mod from_extents;
mod func;
mod function_library;
mod get_extent;
mod index_to_size;
mod is_broadcastable;
mod max;
mod meet;
mod min;
mod mul;
mod num_elements;
mod rank;
mod reduce;
mod return_;
mod shape_eq;
mod shape_of;
mod size_to_index;
mod split_at;
mod to_extent_tensor;
mod value_as_shape;
mod value_of;
mod with_shape;
mod yield_;

pub use add::AddOp;
pub use any::AnyOp;
pub use assuming_all::AssumingAllOp;
pub use assuming::AssumingOp;
pub use assuming_yield::AssumingYieldOp;
pub use broadcast::BroadcastOp;
pub use concat::ConcatOp;
pub use const_shape::ConstShapeOp;
pub use const_size::ConstSizeOp;
pub use const_witness::ConstWitnessOp;
pub use cstr_broadcastable::CstrBroadcastableOp;
pub use cstr_eq::CstrEqOp;
pub use cstr_require::CstrRequireOp;
pub use debug_print::DebugPrintOp;
pub use dim::DimOp;
pub use div::DivOp;
pub use from_extent_tensor::FromExtentTensorOp;
pub use from_extents::FromExtentsOp;
pub use func::FuncOp;
pub use function_library::FunctionLibraryOp;
pub use get_extent::GetExtentOp;
pub use index_to_size::IndexToSizeOp;
pub use is_broadcastable::IsBroadcastableOp;
pub use max::MaxOp;
pub use meet::MeetOp;
pub use min::MinOp;
pub use mul::MulOp;
pub use num_elements::NumElementsOp;
pub use rank::RankOp;
pub use reduce::ReduceOp;
pub use return_::ReturnOp;
pub use shape_eq::ShapeEqOp;
pub use shape_of::ShapeOfOp;
pub use size_to_index::SizeToIndexOp;
pub use split_at::SplitAtOp;
pub use to_extent_tensor::ToExtentTensorOp;
pub use value_as_shape::ValueAsShapeOp;
pub use value_of::ValueOfOp;
pub use with_shape::WithOp;
pub use yield_::YieldOp;
