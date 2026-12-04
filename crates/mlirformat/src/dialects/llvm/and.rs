#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.and",
    format = "$lhs `,` $rhs attr-dict `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultType
    ),
    effects(),
    types(
        "lhs" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::Elem(&Tp::Int(
                None,
                Some(Sign::Signless)
            ))
        ]),
        "rhs" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::Elem(&Tp::Int(
                None,
                Some(Sign::Signless)
            ))
        ]),
        "res" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::Elem(&Tp::Int(
                None,
                Some(Sign::Signless)
            ))
        ])
    )
)]
pub struct AndOp<'a> {
    #[slot(res)]
    pub lhs: ValueId,
    #[slot(res)]
    pub rhs: ValueId,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept and_accept_0 {
            input: r#"llvm.func @callFreezeOp(%x : i32) {
  %0 = llvm.freeze %x : i32
  %1 = llvm.mlir.undef : i32
  %2 = llvm.freeze %1 : i32
  %3 = llvm.mlir.poison : i32
  %4 = llvm.freeze %3 : i32
  llvm.return
}

llvm.func @freezeUsed(%x : i32) -> i64 {
  %frozen = llvm.freeze %x : i32
  %ext = llvm.sext %frozen : i32 to i64
  llvm.return %ext : i64
}

llvm.func @boolConstArg() -> i1 {
  %0 = llvm.mlir.constant(true) : i1
  %1 = llvm.mlir.constant(false) : i1
  %2 = llvm.and %0, %1 : i1
  llvm.return %2 : i1
}

llvm.func @callFenceInst() {
  llvm.fence syncscope("agent") release
  llvm.fence release
  llvm.fence syncscope("") release
  llvm.return
}

llvm.func @passthrough() attributes {passthrough = [["alignstack", "4"], "null_pointer_is_valid", ["foo", "bar"]]} {
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @callFreezeOp(%arg0: i32) {
    %0 = llvm.freeze %arg0 : i32
    %1 = llvm.mlir.undef : i32
    %2 = llvm.freeze %1 : i32
    %3 = llvm.mlir.poison : i32
    %4 = llvm.freeze %3 : i32
    llvm.return
  }
  llvm.func @freezeUsed(%arg0: i32) -> i64 {
    %0 = llvm.freeze %arg0 : i32
    %1 = llvm.sext %0 : i32 to i64
    llvm.return %1 : i64
  }
  llvm.func @boolConstArg() -> i1 {
    %0 = llvm.mlir.constant(true) : i1
    %1 = llvm.mlir.constant(false) : i1
    %2 = llvm.and %0, %1 : i1
    llvm.return %2 : i1
  }
  llvm.func @callFenceInst() {
    llvm.fence syncscope("agent") release
    llvm.fence release
    llvm.fence syncscope("") release
    llvm.return
  }
  llvm.func @passthrough() attributes {passthrough = [["alignstack", "4"], "null_pointer_is_valid", ["foo", "bar"]]} {
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32)>, linkage = #llvm.linkage<external>, sym_name = "callFreezeOp", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg1: i32):
    %5 = "llvm.freeze"(%arg1) : (i32) -> i32
    %6 = "llvm.mlir.undef"() : () -> i32
    %7 = "llvm.freeze"(%6) : (i32) -> i32
    %8 = "llvm.mlir.poison"() : () -> i32
    %9 = "llvm.freeze"(%8) : (i32) -> i32
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i64 (i32)>, linkage = #llvm.linkage<external>, sym_name = "freezeUsed", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    %3 = "llvm.freeze"(%arg0) : (i32) -> i32
    %4 = "llvm.sext"(%3) : (i32) -> i64
    "llvm.return"(%4) : (i64) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i1 ()>, linkage = #llvm.linkage<external>, sym_name = "boolConstArg", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = true}> : () -> i1
    %1 = "llvm.mlir.constant"() <{value = false}> : () -> i1
    %2 = "llvm.and"(%0, %1) : (i1, i1) -> i1
    "llvm.return"(%2) : (i1) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "callFenceInst", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "llvm.fence"() <{ordering = 5 : i64, syncscope = "agent"}> : () -> ()
    "llvm.fence"() <{ordering = 5 : i64}> : () -> ()
    "llvm.fence"() <{ordering = 5 : i64, syncscope = ""}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, passthrough = [["alignstack", "4"], "null_pointer_is_valid", ["foo", "bar"]], sym_name = "passthrough", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept and_accept_1 {
            input: r#"func.func @acc_atomic_update(%x : memref<i32>, %expr : i32, %xBool : memref<i1>, %exprBool : i1) {
  acc.atomic.update %x : memref<i32> {
  ^bb0(%xval: i32):
    %newval = llvm.add %xval, %expr : i32
    acc.yield %newval : i32
  }

  %ifCond = arith.constant true
  acc.atomic.update if (%ifCond) %x : memref<i32> {
  ^bb0(%xval: i32):
    %newval = llvm.add %xval, %expr : i32
    acc.yield %newval : i32
  }

  acc.atomic.update %xBool : memref<i1> {
  ^bb0(%xval: i1):
    %newval = llvm.and %xval, %exprBool : i1
    acc.yield %newval : i1
  }
  acc.atomic.update %x : memref<i32> {
  ^bb0(%xval: i32):
    %newval = llvm.shl %xval, %expr : i32
    acc.yield %newval : i32
  }
  acc.atomic.update %x : memref<i32> {
  ^bb0(%xval: i32):
    %newval = llvm.intr.smax(%xval, %expr) : (i32, i32) -> i32
    acc.yield %newval : i32
  }

  acc.atomic.update %xBool : memref<i1> {
  ^bb0(%xval: i1):
    %newval = llvm.icmp "eq" %xval, %exprBool : i1
    acc.yield %newval : i1
  }

  acc.atomic.update %x : memref<i32> {
  ^bb0(%xval:i32):
    acc.yield %xval : i32
  }

  %const = arith.constant 42 : i32
  acc.atomic.update %x : memref<i32> {
  ^bb0(%xval:i32):
    acc.yield %const : i32
  }

  return
}
"#,
            custom: r#"module {
  func.func @acc_atomic_update(%arg0: memref<i32>, %arg1: i32, %arg2: memref<i1>, %arg3: i1) {
    acc.atomic.update %arg0 : memref<i32> {
    ^bb0(%arg4: i32):
      %0 = llvm.add %arg4, %arg1 : i32
      acc.yield %0 : i32
    }
    %true = arith.constant true
    acc.atomic.update if(%true) %arg0 : memref<i32> {
    ^bb0(%arg4: i32):
      %0 = llvm.add %arg4, %arg1 : i32
      acc.yield %0 : i32
    }
    acc.atomic.update %arg2 : memref<i1> {
    ^bb0(%arg4: i1):
      %0 = llvm.and %arg4, %arg3 : i1
      acc.yield %0 : i1
    }
    acc.atomic.update %arg0 : memref<i32> {
    ^bb0(%arg4: i32):
      %0 = llvm.shl %arg4, %arg1 : i32
      acc.yield %0 : i32
    }
    acc.atomic.update %arg0 : memref<i32> {
    ^bb0(%arg4: i32):
      %0 = llvm.intr.smax(%arg4, %arg1) : (i32, i32) -> i32
      acc.yield %0 : i32
    }
    acc.atomic.update %arg2 : memref<i1> {
    ^bb0(%arg4: i1):
      %0 = llvm.icmp "eq" %arg4, %arg3 : i1
      acc.yield %0 : i1
    }
    acc.atomic.update %arg0 : memref<i32> {
    ^bb0(%arg4: i32):
      acc.yield %arg4 : i32
    }
    %c42_i32 = arith.constant 42 : i32
    acc.atomic.update %arg0 : memref<i32> {
    ^bb0(%arg4: i32):
      acc.yield %c42_i32 : i32
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<i32>, i32, memref<i1>, i1) -> (), sym_name = "acc_atomic_update"}> ({
  ^bb0(%arg0: memref<i32>, %arg1: i32, %arg2: memref<i1>, %arg3: i1):
    "acc.atomic.update"(%arg0) ({
    ^bb0(%arg11: i32):
      %7 = "llvm.add"(%arg11, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "acc.yield"(%7) : (i32) -> ()
    }) : (memref<i32>) -> ()
    %0 = "arith.constant"() <{value = true}> : () -> i1
    "acc.atomic.update"(%arg0, %0) ({
    ^bb0(%arg10: i32):
      %6 = "llvm.add"(%arg10, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "acc.yield"(%6) : (i32) -> ()
    }) : (memref<i32>, i1) -> ()
    "acc.atomic.update"(%arg2) ({
    ^bb0(%arg9: i1):
      %5 = "llvm.and"(%arg9, %arg3) : (i1, i1) -> i1
      "acc.yield"(%5) : (i1) -> ()
    }) : (memref<i1>) -> ()
    "acc.atomic.update"(%arg0) ({
    ^bb0(%arg8: i32):
      %4 = "llvm.shl"(%arg8, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "acc.yield"(%4) : (i32) -> ()
    }) : (memref<i32>) -> ()
    "acc.atomic.update"(%arg0) ({
    ^bb0(%arg7: i32):
      %3 = "llvm.intr.smax"(%arg7, %arg1) : (i32, i32) -> i32
      "acc.yield"(%3) : (i32) -> ()
    }) : (memref<i32>) -> ()
    "acc.atomic.update"(%arg2) ({
    ^bb0(%arg6: i1):
      %2 = "llvm.icmp"(%arg6, %arg3) <{predicate = 0 : i64}> : (i1, i1) -> i1
      "acc.yield"(%2) : (i1) -> ()
    }) : (memref<i1>) -> ()
    "acc.atomic.update"(%arg0) ({
    ^bb0(%arg5: i32):
      "acc.yield"(%arg5) : (i32) -> ()
    }) : (memref<i32>) -> ()
    %1 = "arith.constant"() <{value = 42 : i32}> : () -> i32
    "acc.atomic.update"(%arg0) ({
    ^bb0(%arg4: i32):
      "acc.yield"(%1) : (i32) -> ()
    }) : (memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
