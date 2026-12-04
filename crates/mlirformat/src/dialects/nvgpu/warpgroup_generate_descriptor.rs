#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvgpu.warpgroup.generate.descriptor`: Generate a warpgroup matrix descriptor
///
/// This Op builds a `nvgpu.warpgroup.descriptor` that is used by
/// `nvgpu.warpgroup.mma` to perform warpgroup-level matrix multiply and
/// accumulate.
///
/// The descriptor specifies the properties of the matrix in shared memory that
/// is a multiplicand in the matrix multiply and accumulate operation.
#[mlir::op("nvgpu.warpgroup.generate.descriptor", format = "$tensor `,` $tensorMap attr-dict `:` type($tensor) `,` type($tensorMap) `->` type($descriptor)", results(descriptor), effects(read(operand = 0)), kinds(operands = [K::MemRef, K::Any]))]
pub struct WarpgroupGenerateDescriptorOp<'a> {
    #[slot(tensor_ty)]
    pub tensor: ValueId,
    #[slot(tensor_map_ty, name = "tensorMap")]
    pub tensor_map: ValueId,
    pub tensor_ty: Type<'a>,
    #[dtype(strip = "nvgpu.tensormap.descriptor")]
    pub tensor_map_ty: Type<'a>,
    #[dtype(strip = "nvgpu.warpgroup.descriptor")]
    pub descriptor: Type<'a>,
}
