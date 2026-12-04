#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvgpu.mbarrier.init`: Initialize the `nvgpu.mbarrier`.
///
/// The Op initializes the `mbarrier` object with the given number of threads.
///
/// Example:
/// ```mlir
///   %num_threads = gpu.block_dim x
///   %barrier = nvgpu.mbarrier.create -> !nvgpu.mbarrier.barrier<memorySpace = #gpu.address_space<workgroup>>
///   nvgpu.mbarrier.init %barrier, %num_threads : !nvgpu.mbarrier.barrier<memorySpace = #gpu.address_space<workgroup>>
/// ```
#[mlir::op("nvgpu.mbarrier.init", format = "$barriers `[` $mbarId `]` `,` $count (`,` `predicate` `=` $predicate^)? attr-dict `:` type($barriers)")]
pub struct MBarrierInitOp<'a> {
    #[slot(barriers_ty)]
    pub barriers: ValueId,
    #[slot(count_ty)]
    pub count: ValueId,
    #[slot(mbar_id_ty, name = "mbarId")]
    pub mbar_id: ValueId,
    #[slot(predicate_ty)]
    pub predicate: Vec<ValueId>,
    #[dtype(strip = "nvgpu.mbarrier.group")]
    pub barriers_ty: Type<'a>,
    #[dtype(is = index)]
    pub count_ty: Type<'a>,
    #[dtype(is = index)]
    pub mbar_id_ty: Type<'a>,
    #[dtype(is = i1)]
    pub predicate_ty: Type<'a>,
}
