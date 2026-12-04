#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvgpu.tma.async.store`: TMA asynchronous store
///
/// The Op store a tile memory region from global memory to shared memory by
/// Tensor Memory Access (TMA).
///
/// `$tensorMapDescriptor` is tensor map descriptor which has information about
/// tile shape. The descriptor is created by `nvgpu.tma.create.descriptor`
#[mlir::op("nvgpu.tma.async.store", format = "$src `to` $tensorMapDescriptor `[` $coordinates `]` (`,` `predicate` `=` $predicate^)? attr-dict `:` type($src) `->` type($tensorMapDescriptor)", traits(AttrSizedOperandSegments), effects(read(operand = 0), write(operand = 1)))]
pub struct TmaAsyncStoreOp<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(tensor_map_descriptor_ty, name = "tensorMapDescriptor")]
    pub tensor_map_descriptor: ValueId,
    #[slot(coordinates_ty)]
    pub coordinates: Vec<ValueId>,
    #[slot(predicate_ty)]
    pub predicate: Vec<ValueId>,
    pub src_ty: Type<'a>,
    #[dtype(strip = "nvgpu.tensormap.descriptor")]
    pub tensor_map_descriptor_ty: Type<'a>,
    #[dtype(is = index)]
    pub coordinates_ty: Type<'a>,
    #[dtype(is = i1)]
    pub predicate_ty: Type<'a>,
}
