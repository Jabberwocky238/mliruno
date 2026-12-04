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
#[mlir::op("acc.atomic.update", format = "oilist( `if` `(` $ifCond `)` ) $x `:` type($x) $region attr-dict", traits(HasRecursiveMemoryEffects, SingleBlock, SingleBlockImplicitTerminator = YieldOp), effects(read(operand = 0), write(operand = 0)))]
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
    }
}
