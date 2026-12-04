#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.elect.sync`: Elect one leader thread
///
/// The `elect.sync` instruction elects one predicated active leader
/// thread from among a set of threads specified in the `membermask`.
/// When the `membermask` is not provided explicitly, a default value
/// of `0xFFFFFFFF` is used. The predicate result is set to `True` for
/// the leader thread, and `False` for all other threads.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#parallel-synchronization-and-communication-instructions-elect-sync)
#[mlir::op(
    "nvvm.elect.sync",
    format = "($membermask^)? attr-dict `->` qualified(type($pred))",
    results(pred),
    kinds(results = [K::Integer]),
    types(
        "membermask" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "pred" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        )
    )
)]
pub struct ElectSyncOp<'a> {
    #[slot(membermask_ty)]
    pub membermask: Vec<ValueId>,
    #[dtype(is = i32)]
    pub membermask_ty: Type<'a>,
    #[dtype(is = i1)]
    pub pred: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept elect_sync_accept_0 {
            input: r#"func.func @elect_one_leader_sync() {  
  %cnd = nvvm.elect.sync -> i1 
  return 
}
"#,
            custom: r#"module {
  func.func @elect_one_leader_sync() {
    %0 = nvvm.elect.sync -> i1
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "elect_one_leader_sync"}> ({
    %0 = "nvvm.elect.sync"() : () -> i1
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept elect_sync_accept_1 {
            input: r#"llvm.func @test_nvvm_elect_sync() -> i1 {
  %0 = nvvm.elect.sync -> i1
  llvm.return %0 : i1
}

llvm.func @test_nvvm_elect_sync_mask(%mask : i32) -> i1 {
  %0 = nvvm.elect.sync %mask -> i1
  llvm.return %0 : i1
}
"#,
            custom: r#"module {
  llvm.func @test_nvvm_elect_sync() -> i1 {
    %0 = nvvm.elect.sync -> i1
    llvm.return %0 : i1
  }
  llvm.func @test_nvvm_elect_sync_mask(%arg0: i32) -> i1 {
    %0 = nvvm.elect.sync %arg0 -> i1
    llvm.return %0 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i1 ()>, linkage = #llvm.linkage<external>, sym_name = "test_nvvm_elect_sync", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %1 = "nvvm.elect.sync"() : () -> i1
    "llvm.return"(%1) : (i1) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i1 (i32)>, linkage = #llvm.linkage<external>, sym_name = "test_nvvm_elect_sync_mask", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    %0 = "nvvm.elect.sync"(%arg0) : (i32) -> i1
    "llvm.return"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
