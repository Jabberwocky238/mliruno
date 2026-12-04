#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvgpu.mbarrier.arrive.nocomplete`: Performs arrive operation on the `nvgpu.mbarrier.arrive.nocomplete` as non-blocking.
///
/// The Op performs arrive-on operation on the `mbarrier` object and returns a
/// `nvgpu.mbarrier.token`.
///
/// The Op does not cause the `nvgpu.mbarrier` to complete its current phase.
///
/// Example:
/// ```mlir
///   %token = nvgpu.mbarrier.arrive.noComplete %barrier, %count : !nvgpu.mbarrier.barrier<memorySpace = #gpu.address_space<workgroup>> -> !nvgpu.mbarrier.token
/// ```
#[mlir::op("nvgpu.mbarrier.arrive.nocomplete", format = "$barriers `[` $mbarId `]` `,` $count attr-dict `:` type($barriers) `->` type($token)", results(token), kinds(operands = [K::Any, K::Index, K::Index]))]
pub struct MBarrierArriveNoCompleteOp<'a> {
    #[slot(barriers_ty)]
    pub barriers: ValueId,
    #[slot(mbar_id_ty, name = "mbarId")]
    pub mbar_id: ValueId,
    #[slot(count_ty)]
    pub count: ValueId,
    #[dtype(strip = "nvgpu.mbarrier.group")]
    pub barriers_ty: Type<'a>,
    #[dtype(is = index)]
    pub mbar_id_ty: Type<'a>,
    #[dtype(is = index)]
    pub count_ty: Type<'a>,
    #[dtype(is = "!nvgpu.mbarrier.token")]
    pub token: Type<'a>,
}
