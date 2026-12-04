//! Slices: `OffsetSizeAndStrideOpInterface` on the ops with mixed offsets, sizes and strides.

use alloc::vec::Vec;

use mlirformat::interfaces::types::Ofr;
use mlirformat::interfaces::view_like_interface::{OffsetSizeAndStrideOpInterface, ViewLikeOpInterface};
use mlirformat::{Attribute, Dim};

use crate::patterns::slice::ofr_mixed;
use crate::{Body, BodyCx, OpId};

/// The constants of a `static_*` list attribute
pub fn statics(a: &Attribute<'_>) -> Vec<i64> {
    a.dense_values().unwrap_or_default()
}

/// Implements `OffsetSizeAndStrideOpInterface` for op structs with the fields `offsets`, `sizes`,
/// `strides` (the dynamic operands) and `static_offsets`, `static_sizes`, `static_strides`, the
/// lists coming after `lead` operands, of rank the rank of the type `rank` names
macro_rules! offset_size_stride {
    ($($op:ty => lead $lead:literal, rank $rank:ident;)+) => {$(
        impl<'a> OffsetSizeAndStrideOpInterface<'a, BodyCx> for $op {
            fn get_offset_size_and_stride_start_operand_index(&self, _: &Body<'a>, _: OpId) -> u32 {
                $lead
            }

            fn get_array_attr_max_ranks(&self, _: &Body<'a>, _: OpId) -> [u32; 3] {
                let r = self.$rank.dims().map_or(0, |d| d.len() as u32);
                [r; 3]
            }

            fn get_offsets(&self, _: &Body<'a>, _: OpId) -> Vec<crate::ValueId> {
                self.offsets.clone()
            }

            fn get_sizes(&self, _: &Body<'a>, _: OpId) -> Vec<crate::ValueId> {
                self.sizes.clone()
            }

            fn get_strides(&self, _: &Body<'a>, _: OpId) -> Vec<crate::ValueId> {
                self.strides.clone()
            }

            fn get_static_offsets(&self, _: &Body<'a>, _: OpId) -> Vec<i64> {
                statics(&self.static_offsets)
            }

            fn get_static_sizes(&self, _: &Body<'a>, _: OpId) -> Vec<i64> {
                statics(&self.static_sizes)
            }

            fn get_static_strides(&self, _: &Body<'a>, _: OpId) -> Vec<i64> {
                statics(&self.static_strides)
            }

            fn get_mixed_offsets(&self, _: &Body<'a>, _: OpId) -> Vec<Ofr> {
                ofr_mixed(&statics(&self.static_offsets), &self.offsets)
            }

            fn get_mixed_sizes(&self, _: &Body<'a>, _: OpId) -> Vec<Ofr> {
                ofr_mixed(&statics(&self.static_sizes), &self.sizes)
            }

            fn get_mixed_strides(&self, _: &Body<'a>, _: OpId) -> Vec<Ofr> {
                ofr_mixed(&statics(&self.static_strides), &self.strides)
            }

            fn is_dynamic_offset(&self, _: &Body<'a>, _: OpId, idx: u32) -> bool {
                statics(&self.static_offsets).get(idx as usize) == Some(&Dim::DYNAMIC)
            }

            fn is_dynamic_size(&self, _: &Body<'a>, _: OpId, idx: u32) -> bool {
                statics(&self.static_sizes).get(idx as usize) == Some(&Dim::DYNAMIC)
            }

            fn is_dynamic_stride(&self, _: &Body<'a>, _: OpId, idx: u32) -> bool {
                statics(&self.static_strides).get(idx as usize) == Some(&Dim::DYNAMIC)
            }

            fn get_static_offset(&self, _: &Body<'a>, _: OpId, idx: u32) -> i64 {
                statics(&self.static_offsets)[idx as usize]
            }

            fn get_static_size(&self, _: &Body<'a>, _: OpId, idx: u32) -> i64 {
                statics(&self.static_sizes)[idx as usize]
            }

            fn get_static_stride(&self, _: &Body<'a>, _: OpId, idx: u32) -> i64 {
                statics(&self.static_strides)[idx as usize]
            }

            fn get_index_of_dynamic_offset(&self, _: &Body<'a>, _: OpId, idx: u32) -> u32 {
                $lead + dynamic_before(&statics(&self.static_offsets), idx)
            }

            fn get_index_of_dynamic_size(&self, _: &Body<'a>, _: OpId, idx: u32) -> u32 {
                $lead + self.offsets.len() as u32 + dynamic_before(&statics(&self.static_sizes), idx)
            }

            fn get_index_of_dynamic_stride(&self, _: &Body<'a>, _: OpId, idx: u32) -> u32 {
                $lead + (self.offsets.len() + self.sizes.len()) as u32 + dynamic_before(&statics(&self.static_strides), idx)
            }

            fn get_dynamic_offset(&self, _: &Body<'a>, _: OpId, idx: u32) -> crate::ValueId {
                self.offsets[dynamic_before(&statics(&self.static_offsets), idx) as usize]
            }

            fn get_dynamic_size(&self, _: &Body<'a>, _: OpId, idx: u32) -> crate::ValueId {
                self.sizes[dynamic_before(&statics(&self.static_sizes), idx) as usize]
            }

            fn get_dynamic_stride(&self, _: &Body<'a>, _: OpId, idx: u32) -> crate::ValueId {
                self.strides[dynamic_before(&statics(&self.static_strides), idx) as usize]
            }

            fn is_same_as(&self, b: &Body<'a>, op: OpId, other: OpId, cmp: &dyn Fn(Ofr, Ofr) -> bool) -> bool {
                let Some(o) = b.iface::<dyn OffsetSizeAndStrideOpInterface<'static, BodyCx>>(other) else { return false };
                let same = |l: Vec<Ofr>, r: Vec<Ofr>| l.len() == r.len() && l.into_iter().zip(r).all(|(l, r)| cmp(l, r));
                same(self.get_mixed_offsets(b, op), o.get_mixed_offsets(b, other))
                    && same(self.get_mixed_sizes(b, op), o.get_mixed_sizes(b, other))
                    && same(self.get_mixed_strides(b, op), o.get_mixed_strides(b, other))
            }

            fn has_unit_stride(&self, b: &Body<'a>, op: OpId) -> bool {
                self.get_mixed_strides(b, op).iter().all(|s| *s == Ofr::C(1))
            }

            fn has_zero_offset(&self, b: &Body<'a>, op: OpId) -> bool {
                self.get_mixed_offsets(b, op).iter().all(|s| *s == Ofr::C(0))
            }
        }
    )+};
}

/// How many dynamic entries `statics` has before `idx`
fn dynamic_before(statics: &[i64], idx: u32) -> u32 {
    statics[..idx as usize].iter().filter(|s| **s == Dim::DYNAMIC).count() as u32
}

#[cfg(feature = "dialect.tensor")]
mod tensor {
    use mlirformat::tensor::{ExtractSliceOp, InsertSliceOp, ParallelInsertSliceOp};

    use super::*;

    offset_size_stride! {
        ExtractSliceOp<'a> => lead 1, rank source_ty;
        InsertSliceOp<'a> => lead 2, rank result;
        ParallelInsertSliceOp<'a> => lead 2, rank dest_ty;
    }

    /// Registers the tensor slices
    pub fn implement(i: &mut mlirformat::interfaces::Implementations) {
        mlirformat::implement!(i, BodyCx, ExtractSliceOp: OffsetSizeAndStrideOpInterface);
        mlirformat::implement!(i, BodyCx, InsertSliceOp: OffsetSizeAndStrideOpInterface);
        mlirformat::implement!(i, BodyCx, ParallelInsertSliceOp: OffsetSizeAndStrideOpInterface);
    }
}

#[cfg(feature = "dialect.memref")]
mod memref {
    use mlirformat::memref::{AssumeAlignmentOp, CastOp, CollapseShapeOp, ExpandShapeOp, MemorySpaceCastOp, ReinterpretCastOp, ReshapeOp, SubViewOp, ViewOp};

    use super::*;

    offset_size_stride! {
        SubViewOp<'a> => lead 1, rank source_ty;
        ReinterpretCastOp<'a> => lead 1, rank result;
    }

    /// Implements `ViewLikeOpInterface` for op structs viewing their operand `source`, their
    /// first result the view
    macro_rules! view_like {
        ($($op:ident . $source:ident),+ $(,)?) => {
            $(impl<'a> ViewLikeOpInterface<'a, BodyCx> for $op<'a> {
                fn get_view_source(&self, _: &Body<'a>, _: OpId) -> crate::ValueId {
                    self.$source
                }

                fn get_view_dest(&self, cx: &Body<'a>, op: OpId) -> crate::ValueId {
                    cx[op].results[0]
                }
            })+

            /// Registers the memref views
            fn implement_views(i: &mut mlirformat::interfaces::Implementations) {
                $(mlirformat::implement!(i, BodyCx, $op: ViewLikeOpInterface);)+
            }
        };
    }

    view_like! {
        AssumeAlignmentOp.memref,
        CastOp.source,
        CollapseShapeOp.src,
        ExpandShapeOp.src,
        MemorySpaceCastOp.source,
        ReinterpretCastOp.source,
        ReshapeOp.source,
        SubViewOp.source,
        ViewOp.source,
    }

    /// Registers the memref slices and views
    pub fn implement(i: &mut mlirformat::interfaces::Implementations) {
        mlirformat::implement!(i, BodyCx, SubViewOp: OffsetSizeAndStrideOpInterface);
        mlirformat::implement!(i, BodyCx, ReinterpretCastOp: OffsetSizeAndStrideOpInterface);
        implement_views(i);
    }
}

#[cfg(feature = "dialect.tensor")]
pub(crate) use tensor::implement as implement_tensor;

#[cfg(feature = "dialect.memref")]
pub(crate) use memref::implement as implement_memref;

impl Body<'_> {
    /// The mixed offsets, sizes and strides of slice `op`, through
    /// `OffsetSizeAndStrideOpInterface`; empty if `op` is not a slice
    pub fn slice_lists(&self, op: OpId) -> [Vec<Ofr>; 3] {
        match self.iface::<dyn OffsetSizeAndStrideOpInterface<'static, BodyCx>>(op) {
            Some(i) => [i.get_mixed_offsets(self, op), i.get_mixed_sizes(self, op), i.get_mixed_strides(self, op)],
            None => Default::default(),
        }
    }
}
