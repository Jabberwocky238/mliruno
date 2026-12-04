#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.atomic.write`: performs an atomic write
///
/// This operation performs an atomic write.
///
/// The operand `x` is the address to where the `expr` is atomically
/// written w.r.t. multiple threads. The evaluation of `expr` need not be
/// atomic w.r.t. the write to address. In general, the type(x) must
/// dereference to type(expr).
#[mlir::op(
    "acc.atomic.write",
    format = "oilist(`if` `(` $ifCond `)`) $x `=` $expr `:` type($x) `,` type($expr) attr-dict",
    types(
        "expr" = Tp::Not(&Tp::Token),
        "ifCond" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        )
    )
)]
pub struct AtomicWriteOp<'a> {
    #[slot(x_ty)]
    pub x: ValueId,
    #[slot(expr_ty)]
    pub expr: ValueId,
    #[slot(if_cond_ty, name = "ifCond")]
    pub if_cond: Vec<ValueId>,
    pub x_ty: Type<'a>,
    pub expr_ty: Type<'a>,
    #[dtype(is = i1)]
    pub if_cond_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept atomic_write_accept_0 {
            input: r#"func.func @acc_atomic_write(%addr : memref<i32>, %val : i32) {
  acc.atomic.write %addr = %val : memref<i32>, i32

  %ifCond = arith.constant true
  acc.atomic.write if(%ifCond) %addr = %val : memref<i32>, i32

  return
}
"#,
            custom: r#"module {
  func.func @acc_atomic_write(%arg0: memref<i32>, %arg1: i32) {
    acc.atomic.write %arg0 = %arg1 : memref<i32>, i32
    %true = arith.constant true
    acc.atomic.write if(%true) %arg0 = %arg1 : memref<i32>, i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<i32>, i32) -> (), sym_name = "acc_atomic_write"}> ({
  ^bb0(%arg0: memref<i32>, %arg1: i32):
    "acc.atomic.write"(%arg0, %arg1) : (memref<i32>, i32) -> ()
    %0 = "arith.constant"() <{value = true}> : () -> i1
    "acc.atomic.write"(%arg0, %arg1, %0) : (memref<i32>, i32, i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept atomic_write_accept_1 {
            input: r#"func.func @acc_atomic_capture(%v: memref<i32>, %x: memref<i32>, %expr: i32) {
  acc.atomic.capture {
    acc.atomic.update %x : memref<i32> {
    ^bb0(%xval: i32):
      %newval = llvm.add %xval, %expr : i32
      acc.yield %newval : i32
    }
    acc.atomic.read %v = %x : memref<i32>, memref<i32>, i32
  }
  acc.atomic.capture {
    acc.atomic.read %v = %x : memref<i32>, memref<i32>, i32
    acc.atomic.update %x : memref<i32> {
    ^bb0(%xval: i32):
      %newval = llvm.add %xval, %expr : i32
      acc.yield %newval : i32
    }
  }
  acc.atomic.capture {
    acc.atomic.read %v = %x : memref<i32>, memref<i32>, i32
    acc.atomic.write %x = %expr : memref<i32>, i32
  }

  %ifCond = arith.constant true
  acc.atomic.capture if (%ifCond) {
    acc.atomic.read %v = %x : memref<i32>, memref<i32>, i32
    acc.atomic.write %x = %expr : memref<i32>, i32
  }

  return
}
"#,
            custom: r#"module {
  func.func @acc_atomic_capture(%arg0: memref<i32>, %arg1: memref<i32>, %arg2: i32) {
    acc.atomic.capture {
      acc.atomic.update %arg1 : memref<i32> {
      ^bb0(%arg3: i32):
        %0 = llvm.add %arg3, %arg2 : i32
        acc.yield %0 : i32
      }
      acc.atomic.read %arg0 = %arg1 : memref<i32>, memref<i32>, i32
    }
    acc.atomic.capture {
      acc.atomic.read %arg0 = %arg1 : memref<i32>, memref<i32>, i32
      acc.atomic.update %arg1 : memref<i32> {
      ^bb0(%arg3: i32):
        %0 = llvm.add %arg3, %arg2 : i32
        acc.yield %0 : i32
      }
    }
    acc.atomic.capture {
      acc.atomic.read %arg0 = %arg1 : memref<i32>, memref<i32>, i32
      acc.atomic.write %arg1 = %arg2 : memref<i32>, i32
    }
    %true = arith.constant true
    acc.atomic.capture if(%true) {
      acc.atomic.read %arg0 = %arg1 : memref<i32>, memref<i32>, i32
      acc.atomic.write %arg1 = %arg2 : memref<i32>, i32
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<i32>, memref<i32>, i32) -> (), sym_name = "acc_atomic_capture"}> ({
  ^bb0(%arg0: memref<i32>, %arg1: memref<i32>, %arg2: i32):
    "acc.atomic.capture"() ({
      "acc.atomic.update"(%arg1) ({
      ^bb0(%arg4: i32):
        %2 = "llvm.add"(%arg4, %arg2) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
        "acc.yield"(%2) : (i32) -> ()
      }) : (memref<i32>) -> ()
      "acc.atomic.read"(%arg1, %arg0) <{element_type = i32}> : (memref<i32>, memref<i32>) -> ()
      "acc.terminator"() : () -> ()
    }) : () -> ()
    "acc.atomic.capture"() ({
      "acc.atomic.read"(%arg1, %arg0) <{element_type = i32}> : (memref<i32>, memref<i32>) -> ()
      "acc.atomic.update"(%arg1) ({
      ^bb0(%arg3: i32):
        %1 = "llvm.add"(%arg3, %arg2) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
        "acc.yield"(%1) : (i32) -> ()
      }) : (memref<i32>) -> ()
      "acc.terminator"() : () -> ()
    }) : () -> ()
    "acc.atomic.capture"() ({
      "acc.atomic.read"(%arg1, %arg0) <{element_type = i32}> : (memref<i32>, memref<i32>) -> ()
      "acc.atomic.write"(%arg1, %arg2) : (memref<i32>, i32) -> ()
      "acc.terminator"() : () -> ()
    }) : () -> ()
    %0 = "arith.constant"() <{value = true}> : () -> i1
    "acc.atomic.capture"(%0) ({
      "acc.atomic.read"(%arg1, %arg0) <{element_type = i32}> : (memref<i32>, memref<i32>) -> ()
      "acc.atomic.write"(%arg1, %arg2) : (memref<i32>, i32) -> ()
      "acc.terminator"() : () -> ()
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
