#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvgpu.mbarrier.arrive`: Performs arrive operation on the `nvgpu.mbarrier.arrive`.
///
/// The Op performs arrive-on operation on the `mbarrier` object and returns a
/// `nvgpu.mbarrier.token`.
///
/// For more information, see
/// https://docs.nvidia.com/cuda/parallel-thread-execution/#arrive-on-operation-on-mbarrier-object
///
/// Example:
/// ```mlir
///   %token = nvgpu.mbarrier.arrive %barrier : !nvgpu.mbarrier.barrier<memorySpace = #gpu.address_space<workgroup>> -> !nvgpu.mbarrier.token
/// ```
#[mlir::op("nvgpu.mbarrier.arrive", format = "$barriers `[` $mbarId `]` attr-dict `:` type($barriers) `->` type($token)", results(token), kinds(operands = [K::Any, K::Index]))]
pub struct MBarrierArriveOp<'a> {
    #[slot(barriers_ty)]
    pub barriers: ValueId,
    #[slot(mbar_id_ty, name = "mbarId")]
    pub mbar_id: ValueId,
    #[dtype(strip = "nvgpu.mbarrier.group")]
    pub barriers_ty: Type<'a>,
    #[dtype(is = index)]
    pub mbar_id_ty: Type<'a>,
    #[dtype(is = "!nvgpu.mbarrier.token")]
    pub token: Type<'a>,
}
