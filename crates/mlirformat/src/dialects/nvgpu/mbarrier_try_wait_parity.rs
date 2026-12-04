#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvgpu.mbarrier.try_wait.parity`: Waits for the `nvgpu.mbarrier` to complete its current phase.
///
/// Checks whether the mbarrier object has completed the phase. It is a
/// potentially blocking instruction which tests for the completion of the
/// phase. Suspended thread resumes execution when the specified phase completes
/// OR before the phase completes following a system-dependent time limit.
///
/// The `$phaseParity` specifies either even phase (0) or odd phase (1) to
/// wait.
///
/// Example:
/// ```mlir
///   nvgpu.mbarrier.try_wait.parity %barrier, %phaseParity, %ticks : !nvgpu.mbarrier.barrier<memorySpace = #gpu.address_space<workgroup>>
/// ```
#[mlir::op(
    "nvgpu.mbarrier.try_wait.parity",
    format = "$barriers `[` $mbarId `]` `,` $phaseParity `,` $ticks attr-dict `:` type($barriers)",
    kinds(operands = [
        K::Any,
        K::Integer,
        K::Index,
        K::Index
    ]),
    types(
        "barriers" = Tp::Dialect("nvgpu.mbarrier.group"),
        "phaseParity" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        ),
        "ticks" = Tp::Index,
        "mbarId" = Tp::Index
    )
)]
pub struct MBarrierTryWaitParityOp<'a> {
    #[slot(barriers_ty)]
    pub barriers: ValueId,
    #[slot(phase_parity_ty, name = "phaseParity")]
    pub phase_parity: ValueId,
    #[slot(ticks_ty)]
    pub ticks: ValueId,
    #[slot(mbar_id_ty, name = "mbarId")]
    pub mbar_id: ValueId,
    #[dtype(strip = "nvgpu.mbarrier.group")]
    pub barriers_ty: Type<'a>,
    #[dtype(is = i1)]
    pub phase_parity_ty: Type<'a>,
    #[dtype(is = index)]
    pub ticks_ty: Type<'a>,
    #[dtype(is = index)]
    pub mbar_id_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mbarrier_try_wait_parity_upstream {
            input: r#"!barrierType = !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>
!tokenType = !nvgpu.mbarrier.token
!tensorMap1d = !nvgpu.tensormap.descriptor<tensor = memref<128xf32,3>,         swizzle=none,        l2promo = none,        oob = nan,  interleave = none>
!tensorMap2d = !nvgpu.tensormap.descriptor<tensor = memref<32x8xf32,3>,       swizzle=swizzle_32b, l2promo = none,        oob = zero, interleave = none>
!tensorMap3d = !nvgpu.tensormap.descriptor<tensor = memref<2x32x16xf32,3>,     swizzle=swizzle_64b, l2promo = l2promo_64b, oob = zero, interleave = none>
!tensorMap4d = !nvgpu.tensormap.descriptor<tensor = memref<2x2x32x32xf32,3>,   swizzle=swizzle_128b,l2promo = l2promo_128b,oob = zero, interleave = none>
!tensorMap5d = !nvgpu.tensormap.descriptor<tensor = memref<2x2x2x32x32xf32,3>, swizzle=none,        l2promo = none,        oob = zero, interleave = none>
!mbarrier = !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>
!tensorMap1dgpuspace = !nvgpu.tensormap.descriptor<tensor = memref<128xf32, #gpu.address_space<workgroup>>,         swizzle=none,        l2promo = none,        oob = nan,  interleave = none>
!lhsTensorMap = !nvgpu.tensormap.descriptor<tensor = memref<128x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>
!rhsTensorMap = !nvgpu.tensormap.descriptor<tensor = memref<64x64xf16, strided<[64, 1], offset: 8192>, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>
!tensorMap = !nvgpu.tensormap.descriptor<tensor = memref<128x64xf16,3>, swizzle = swizzle_128b, l2promo=none, oob=zero, interleave=none>
func.func @mbarrier_txcount_pred() {
    %mine = arith.constant 1 : index
    %c0 = arith.constant 0 : index
    %tidx = gpu.thread_id x
    %pred = arith.cmpi eq, %tidx, %c0 : index

    %barrier = nvgpu.mbarrier.create -> !barrierType

    nvgpu.mbarrier.init %barrier[%c0], %mine, predicate = %pred : !barrierType

    %txcount = arith.constant 256 : index
    nvgpu.mbarrier.arrive.expect_tx %barrier[%c0], %txcount, predicate = %pred : !barrierType

    %phase_c0 = arith.constant 0 : i1
    %ticks = arith.constant 10000000 : index
    nvgpu.mbarrier.try_wait.parity %barrier[%c0], %phase_c0, %ticks : !barrierType

    func.return
}
"#,
            custom: r#"module {
  func.func @mbarrier_txcount_pred() {
    %c1 = arith.constant 1 : index
    %c0 = arith.constant 0 : index
    %thread_id_x = gpu.thread_id x
    %0 = arith.cmpi eq, %thread_id_x, %c0 : index
    %1 = nvgpu.mbarrier.create -> <memorySpace = #gpu.address_space<workgroup>>
    nvgpu.mbarrier.init %1[%c0], %c1, predicate = %0 : <memorySpace = #gpu.address_space<workgroup>>
    %c256 = arith.constant 256 : index
    nvgpu.mbarrier.arrive.expect_tx %1[%c0], %c256, predicate = %0 : <memorySpace = #gpu.address_space<workgroup>>
    %false = arith.constant false
    %c10000000 = arith.constant 10000000 : index
    nvgpu.mbarrier.try_wait.parity %1[%c0], %false, %c10000000 : <memorySpace = #gpu.address_space<workgroup>>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "mbarrier_txcount_pred"}> ({
    %0 = "arith.constant"() <{value = 1 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "gpu.thread_id"() <{dimension = #gpu<dim x>}> : () -> index
    %3 = "arith.cmpi"(%2, %1) <{predicate = 0 : i64}> : (index, index) -> i1
    %4 = "nvgpu.mbarrier.create"() : () -> !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>
    "nvgpu.mbarrier.init"(%4, %0, %1, %3) : (!nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>, index, index, i1) -> ()
    %5 = "arith.constant"() <{value = 256 : index}> : () -> index
    "nvgpu.mbarrier.arrive.expect_tx"(%4, %5, %1, %3) : (!nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>, index, index, i1) -> ()
    %6 = "arith.constant"() <{value = false}> : () -> i1
    %7 = "arith.constant"() <{value = 10000000 : index}> : () -> index
    "nvgpu.mbarrier.try_wait.parity"(%4, %6, %7, %1) : (!nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>, i1, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
