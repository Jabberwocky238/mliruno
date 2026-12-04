#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvgpu.tma.async.load`: TMA asynchronous load
///
/// The Op loads a tile memory region from global memory to shared memory by
/// Tensor Memory Access (TMA).
///
/// `$tensorMapDescriptor` is tensor map descriptor which has information about
/// tile shape. The descriptor is created by `nvgpu.tma.create.descriptor`
///
/// The Op uses `$barrier` mbarrier based completion mechanism.
#[mlir::op("nvgpu.tma.async.load", format = "$tensorMapDescriptor `[` $coordinates `]` `,` $barriers `[` $mbarId `]` `to` $dst (`multicast_mask` `=` $multicastMask^)? (`,` `predicate` `=` $predicate^)? attr-dict `:` type($tensorMapDescriptor) `,` type($barriers) `->` type($dst)", traits(AttrSizedOperandSegments), effects(write(operand = 0)))]
pub struct TmaAsyncLoadOp<'a> {
    #[slot(dst_ty)]
    pub dst: ValueId,
    #[slot(barriers_ty)]
    pub barriers: ValueId,
    #[slot(tensor_map_descriptor_ty, name = "tensorMapDescriptor")]
    pub tensor_map_descriptor: ValueId,
    #[slot(coordinates_ty)]
    pub coordinates: Vec<ValueId>,
    #[slot(mbar_id_ty, name = "mbarId")]
    pub mbar_id: ValueId,
    #[slot(multicast_mask_ty, name = "multicastMask")]
    pub multicast_mask: Vec<ValueId>,
    #[slot(predicate_ty)]
    pub predicate: Vec<ValueId>,
    pub dst_ty: Type<'a>,
    #[dtype(strip = "nvgpu.mbarrier.group")]
    pub barriers_ty: Type<'a>,
    #[dtype(strip = "nvgpu.tensormap.descriptor")]
    pub tensor_map_descriptor_ty: Type<'a>,
    #[dtype(is = index)]
    pub coordinates_ty: Type<'a>,
    #[dtype(is = index)]
    pub mbar_id_ty: Type<'a>,
    #[dtype(is = i16)]
    pub multicast_mask_ty: Type<'a>,
    #[dtype(is = i1)]
    pub predicate_ty: Type<'a>,
}
