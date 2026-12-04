#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvgpu.mbarrier.test.wait`: Checks if the `nvgpu.mbarrier` has completed its current phase.
///
/// Checks whether the mbarrier object has completed the phase. It is a
/// non-blocking instruction which tests for the completion of the phase.
///
/// Example:
/// ```mlir
///   %isComplete = nvgpu.mbarrier.test.wait %barrier, %token : !nvgpu.mbarrier.barrier<memorySpace = #gpu.address_space<workgroup>>, !nvgpu.mbarrier.token
/// ```
#[mlir::op("nvgpu.mbarrier.test.wait", format = "$barriers `[` $mbarId `]` `,` $token attr-dict `:` type($barriers) `,` type($token)", results(wait_complete), kinds(operands = [K::Any, K::Any, K::Index], results = [K::Integer]))]
pub struct MBarrierTestWaitOp<'a> {
    #[slot(barriers_ty)]
    pub barriers: ValueId,
    #[slot(token_ty)]
    pub token: ValueId,
    #[slot(mbar_id_ty, name = "mbarId")]
    pub mbar_id: ValueId,
    #[dtype(strip = "nvgpu.mbarrier.group")]
    pub barriers_ty: Type<'a>,
    #[dtype(is = "!nvgpu.mbarrier.token")]
    pub token_ty: Type<'a>,
    #[dtype(is = index)]
    pub mbar_id_ty: Type<'a>,
    #[dtype(is = i1)]
    pub wait_complete: Type<'a>,
}
