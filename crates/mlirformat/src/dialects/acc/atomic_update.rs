#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.atomic.update`: performs an atomic update
///
/// This operation performs an atomic update.
///
/// The operand `x` is exactly the same as the operand `x` in the OpenACC
/// Standard (OpenACC 3.3, section 2.12). It is the address of the variable
/// that is being updated. `x` is atomically read/written.
///
/// The region describes how to update the value of `x`. It takes the value at
/// `x` as an input and must yield the updated value. Only the update to `x` is
/// atomic. Generally the region must have only one instruction, but can
/// potentially have more than one instructions too. The update is sematically
/// similar to a compare-exchange loop based atomic update.
///
/// The syntax of atomic update operation is different from atomic read and
/// atomic write operations. This is because only the host dialect knows how to
/// appropriately update a value. For example, while generating LLVM IR, if
/// there are no special `atomicrmw` instructions for the operation-type
/// combination in atomic update, a compare-exchange loop is generated, where
/// the core update operation is directly translated like regular operations by
/// the host dialect. The front-end must handle semantic checks for allowed
/// operations.
#[mlir::op(
    "acc.atomic.update",
    format = "oilist(`if` `(` $ifCond `)`) $x `:` type($x) $region attr-dict",
    traits(
        HasRecursiveMemoryEffects,
        SingleBlock,
        SingleBlockImplicitTerminator = YieldOp
    ),
    effects(
        read(operand = 0),
        write(operand = 0)
    ),
    types("ifCond" = Tp::Int(
        Some(1),
        Some(Sign::Signless)
    ))
)]
pub struct AtomicUpdateOp<'a> {
    #[slot(x_ty)]
    pub x: ValueId,
    #[slot(if_cond_ty, name = "ifCond")]
    pub if_cond: Vec<ValueId>,
    pub region: RegionId,
    pub x_ty: Type<'a>,
    #[dtype(is = i1)]
    pub if_cond_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept atomic_update_accept_0 {
            input: r#"func.func @update_no_op(%x : memref<i32>) {
  acc.atomic.update %x : memref<i32> {
  ^bb0(%xval : i32):
    acc.yield %xval : i32
  }
  return
}
"#,
            custom: r#"module {
  func.func @update_no_op(%arg0: memref<i32>) {
    acc.atomic.update %arg0 : memref<i32> {
    ^bb0(%arg1: i32):
      acc.yield %arg1 : i32
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<i32>) -> (), sym_name = "update_no_op"}> ({
  ^bb0(%arg0: memref<i32>):
    "acc.atomic.update"(%arg0) ({
    ^bb0(%arg1: i32):
      "acc.yield"(%arg1) : (i32) -> ()
    }) : (memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept atomic_update_accept_1 {
            input: r#"func.func @update_write_op(%x : memref<i32>, %value: i32) {
  acc.atomic.update %x : memref<i32> {
  ^bb0(%xval : i32):
    acc.yield %value : i32
  }
  return
}
"#,
            custom: r#"module {
  func.func @update_write_op(%arg0: memref<i32>, %arg1: i32) {
    acc.atomic.update %arg0 : memref<i32> {
    ^bb0(%arg2: i32):
      acc.yield %arg1 : i32
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<i32>, i32) -> (), sym_name = "update_write_op"}> ({
  ^bb0(%arg0: memref<i32>, %arg1: i32):
    "acc.atomic.update"(%arg0) ({
    ^bb0(%arg2: i32):
      "acc.yield"(%arg1) : (i32) -> ()
    }) : (memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept atomic_update_accept_2 {
            input: r#"func.func @update_normal(%x : memref<i32>, %value: i32) {
  acc.atomic.update %x : memref<i32> {
  ^bb0(%xval : i32):
    %newval = arith.addi %xval, %value : i32
    acc.yield %newval : i32
  }
  return
}
"#,
            custom: r#"module {
  func.func @update_normal(%arg0: memref<i32>, %arg1: i32) {
    acc.atomic.update %arg0 : memref<i32> {
    ^bb0(%arg2: i32):
      %0 = arith.addi %arg2, %arg1 : i32
      acc.yield %0 : i32
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<i32>, i32) -> (), sym_name = "update_normal"}> ({
  ^bb0(%arg0: memref<i32>, %arg1: i32):
    "acc.atomic.update"(%arg0) ({
    ^bb0(%arg2: i32):
      %0 = "arith.addi"(%arg2, %arg1) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "acc.yield"(%0) : (i32) -> ()
    }) : (memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept atomic_update_cover_0 {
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

  // }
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
