#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvgpu.mbarrier.get`: Return a pointer to an `nvgpu.mbarrier`.
///
/// The `nvgpu.mbarrier.get` operation retrieves a pointer to a specific
/// `mbarrier` object from a group of barriers created by the `nvgpu.mbarrier.create` operation.
///
/// Example:
/// ```mlir
///   %mbars = nvgpu.mbarrier.create -> !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>, num_barriers = 10>
///   %mbar_pointer = nvgpu.mbarrier.get %mbars[%c2] : !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>
/// ```
#[mlir::op("nvgpu.mbarrier.get", format = "$barriers `[` $mbarId `]` attr-dict `:` type($barriers) `->` type($mbarrierPointer)", results(mbarrier_pointer), kinds(operands = [K::Any, K::Index]))]
pub struct MBarrierGetOp<'a> {
    #[slot(barriers_ty)]
    pub barriers: ValueId,
    #[slot(mbar_id_ty, name = "mbarId")]
    pub mbar_id: ValueId,
    #[dtype(strip = "nvgpu.mbarrier.group")]
    pub barriers_ty: Type<'a>,
    #[dtype(is = index)]
    pub mbar_id_ty: Type<'a>,
    #[dtype(name = "mbarrierPointer")]
    pub mbarrier_pointer: Type<'a>,
}
