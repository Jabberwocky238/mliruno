#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.barrier.reduction`: CTA Barrier Reduction Op
///
/// The `nvvm.barrier.reduction` operation performs barrier synchronization with a
/// reduction across the per-thread predicates contributed by participating threads
/// in a CTA.
///
/// - `barrierId`: Specifies a logical barrier resource with value 0 through 15.
///   Optional; defaults to barrier id 0 when not specified.
/// - `reductionOp`: The reduction kind (`popc`, `and`, `or`) applied across the
///   per-thread predicates.
/// - `reductionPredicate`: The per-thread i32 predicate. It is compared against
///   zero to form the i1 value fed into the reduction.
/// - `aligned`: Selects between the `.aligned` and non-`.aligned` forms of the
///   underlying `@llvm.nvvm.barrier.cta.red.*` intrinsic family. Defaults to
///   true, which requires every thread in the CTA to reach this same barrier
///   instruction, otherwise the behavior is undefined. Set it to false to emit
///   the non-`.aligned` form.
///
/// The result is the i32 reduction value computed across all threads
/// participating in the barrier.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#parallel-synchronization-and-communication-instructions-bar)
#[mlir::op(
    "nvvm.barrier.reduction",
    format = "qualified($reductionOp) $reductionPredicate (`id` `=` $barrierId^)? `->` type($res) attr-dict",
    results(res),
    ods(
        "reductionOp" = C::DialectCases(
            "nvvm.reduction",
            Pick::OneOf(&[
                "popc",
                "and",
                "or"
            ])
        ),
        "aligned" = C::Bool
    ),
    kinds(results = [K::Integer]),
    types(
        "barrierId" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "reductionPredicate" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "res" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    )
)]
pub struct BarrierReductionOp<'a> {
    #[slot(barrier_id_ty, name = "barrierId")]
    pub barrier_id: Vec<ValueId>,
    #[slot(reduction_predicate_ty, name = "reductionPredicate")]
    pub reduction_predicate: ValueId,
    #[attr(name = "reductionOp", dialect = "nvvm.reduction")]
    pub reduction_op: Attribute<'a>,
    #[attr(default = "true")]
    pub aligned: Option<Attribute<'a>>,
    #[dtype(is = i32)]
    pub barrier_id_ty: Type<'a>,
    #[dtype(is = i32)]
    pub reduction_predicate_ty: Type<'a>,
    #[dtype(is = i32)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept barrier_reduction_accept_0 {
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
