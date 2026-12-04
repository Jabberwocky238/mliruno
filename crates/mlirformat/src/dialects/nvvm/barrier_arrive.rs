#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Thread that executes this op announces their arrival at the barrier with
/// given id and continue their execution.
///
/// The default barrier id is 0 that is similar to `nvvm.barrier` Op. When
/// `barrierId` is not present, the default barrier id is used.
///
/// The `aligned` attribute, which defaults to `true`, generates the aligned
/// form of the barrier (all threads in the CTA execute the same barrier
/// instruction). When set to `false`, the unaligned form is generated.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#parallel-synchronization-and-communication-instructions-bar)
#[mlir::op(
    "nvvm.barrier.arrive",
    format = "(`id` `=` $barrierId^)? `number_of_threads` `=` $numberOfThreads attr-dict",
    ods("aligned" = C::Bool),
    types(
        "barrierId" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "numberOfThreads" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    )
)]
pub struct BarrierArriveOp<'a> {
    #[slot(barrier_id_ty, name = "barrierId")]
    pub barrier_id: Vec<ValueId>,
    #[slot(number_of_threads_ty, name = "numberOfThreads")]
    pub number_of_threads: ValueId,
    #[attr(default = "true")]
    pub aligned: Option<Attribute<'a>>,
    #[dtype(is = i32)]
    pub barrier_id_ty: Type<'a>,
    #[dtype(is = i32)]
    pub number_of_threads_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept barrier_arrive_accept_0 {
            input: r#"llvm.func @llvm_nvvm_barrier(%barID : i32, %numberOfThreads : i32, %redOperand : i32) {
  nvvm.barrier
  nvvm.barrier id = %barID
  nvvm.barrier id = %barID number_of_threads = %numberOfThreads
  nvvm.barrier number_of_threads = %numberOfThreads
  %0 = nvvm.barrier.reduction #nvvm.reduction<and> %redOperand -> i32
  %1 = nvvm.barrier.reduction #nvvm.reduction<or> %redOperand -> i32
  %2 = nvvm.barrier.reduction #nvvm.reduction<popc> %redOperand -> i32
  %3 = nvvm.barrier.reduction #nvvm.reduction<and> %redOperand id = %barID -> i32

  nvvm.barrier {aligned = false}
  nvvm.barrier id = %barID number_of_threads = %numberOfThreads {aligned = false}

  %4 = nvvm.barrier.reduction #nvvm.reduction<and> %redOperand -> i32 {aligned = false}
  %5 = nvvm.barrier.reduction #nvvm.reduction<or> %redOperand -> i32 {aligned = false}
  %6 = nvvm.barrier.reduction #nvvm.reduction<popc> %redOperand -> i32 {aligned = false}

  llvm.return
}

llvm.func @llvm_nvvm_barrier_arrive(%barID : i32, %numberOfThreads : i32) {
  nvvm.barrier.arrive number_of_threads = %numberOfThreads
  nvvm.barrier.arrive id = %barID number_of_threads = %numberOfThreads
  nvvm.barrier.arrive number_of_threads = %numberOfThreads {aligned = false}
  nvvm.barrier.arrive id = %barID number_of_threads = %numberOfThreads {aligned = false}
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @llvm_nvvm_barrier(%arg0: i32, %arg1: i32, %arg2: i32) {
    nvvm.barrier
    nvvm.barrier id = %arg0
    nvvm.barrier id = %arg0 number_of_threads = %arg1
    nvvm.barrier number_of_threads = %arg1
    %0 = nvvm.barrier.reduction #nvvm.reduction<and> %arg2 -> i32
    %1 = nvvm.barrier.reduction #nvvm.reduction<or> %arg2 -> i32
    %2 = nvvm.barrier.reduction #nvvm.reduction<popc> %arg2 -> i32
    %3 = nvvm.barrier.reduction #nvvm.reduction<and> %arg2 id = %arg0 -> i32
    nvvm.barrier {aligned = false}
    nvvm.barrier id = %arg0 number_of_threads = %arg1 {aligned = false}
    %4 = nvvm.barrier.reduction #nvvm.reduction<and> %arg2 -> i32 {aligned = false}
    %5 = nvvm.barrier.reduction #nvvm.reduction<or> %arg2 -> i32 {aligned = false}
    %6 = nvvm.barrier.reduction #nvvm.reduction<popc> %arg2 -> i32 {aligned = false}
    llvm.return
  }
  llvm.func @llvm_nvvm_barrier_arrive(%arg0: i32, %arg1: i32) {
    nvvm.barrier.arrive number_of_threads = %arg1
    nvvm.barrier.arrive id = %arg0 number_of_threads = %arg1
    nvvm.barrier.arrive number_of_threads = %arg1 {aligned = false}
    nvvm.barrier.arrive id = %arg0 number_of_threads = %arg1 {aligned = false}
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "llvm_nvvm_barrier", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: i32, %arg3: i32, %arg4: i32):
    "nvvm.barrier"() <{aligned = true, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    "nvvm.barrier"(%arg2) <{aligned = true, operandSegmentSizes = array<i32: 1, 0>}> : (i32) -> ()
    "nvvm.barrier"(%arg2, %arg3) <{aligned = true, operandSegmentSizes = array<i32: 1, 1>}> : (i32, i32) -> ()
    "nvvm.barrier"(%arg3) <{aligned = true, operandSegmentSizes = array<i32: 0, 1>}> : (i32) -> ()
    %0 = "nvvm.barrier.reduction"(%arg4) <{aligned = true, reductionOp = #nvvm.reduction<and>}> : (i32) -> i32
    %1 = "nvvm.barrier.reduction"(%arg4) <{aligned = true, reductionOp = #nvvm.reduction<or>}> : (i32) -> i32
    %2 = "nvvm.barrier.reduction"(%arg4) <{aligned = true, reductionOp = #nvvm.reduction<popc>}> : (i32) -> i32
    %3 = "nvvm.barrier.reduction"(%arg2, %arg4) <{aligned = true, reductionOp = #nvvm.reduction<and>}> : (i32, i32) -> i32
    "nvvm.barrier"() <{aligned = false, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    "nvvm.barrier"(%arg2, %arg3) <{aligned = false, operandSegmentSizes = array<i32: 1, 1>}> : (i32, i32) -> ()
    %4 = "nvvm.barrier.reduction"(%arg4) <{aligned = false, reductionOp = #nvvm.reduction<and>}> : (i32) -> i32
    %5 = "nvvm.barrier.reduction"(%arg4) <{aligned = false, reductionOp = #nvvm.reduction<or>}> : (i32) -> i32
    %6 = "nvvm.barrier.reduction"(%arg4) <{aligned = false, reductionOp = #nvvm.reduction<popc>}> : (i32) -> i32
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "llvm_nvvm_barrier_arrive", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    "nvvm.barrier.arrive"(%arg1) <{aligned = true}> : (i32) -> ()
    "nvvm.barrier.arrive"(%arg0, %arg1) <{aligned = true}> : (i32, i32) -> ()
    "nvvm.barrier.arrive"(%arg1) <{aligned = false}> : (i32) -> ()
    "nvvm.barrier.arrive"(%arg0, %arg1) <{aligned = false}> : (i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
