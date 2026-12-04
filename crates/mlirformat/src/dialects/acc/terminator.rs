#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.terminator`: Generic terminator for OpenACC regions
///
/// A terminator operation for regions that appear in the body of OpenACC
/// operation. Generic OpenACC construct regions are not expected to return any
/// value so the terminator takes no operands. The terminator op returns control
/// to the enclosing op.
#[mlir::op(
    "acc.terminator",
    format = "attr-dict",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsTerminator
    ),
    effects()
)]
pub struct TerminatorOp<'a> {
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept terminator_accept_0 {
            input: r#"func.func @test_scalar_in_kernels() {
  %alloc = memref.alloca() : memref<f64>
  acc.kernels {
    %load = memref.load %alloc[] : memref<f64>
    acc.terminator
  }
  return
}
"#,
            custom: r#"module {
  func.func @test_scalar_in_kernels() {
    %alloca = memref.alloca() : memref<f64>
    acc.kernels {
      %0 = memref.load %alloca[] : memref<f64>
      acc.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_scalar_in_kernels"}> ({
    %0 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<f64>
    "acc.kernels"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %1 = "memref.load"(%0) : (memref<f64>) -> f64
      "acc.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept terminator_accept_1 {
            input: r#"module {
  func.func @kernels_callee() {
    return
  }
  func.func @test_kernels_call() {
    acc.kernels {
      func.call @kernels_callee() : () -> ()
      acc.terminator
    }
    return
  }
}
"#,
            custom: r#"module {
  func.func @kernels_callee() {
    return
  }
  func.func @test_kernels_call() {
    acc.kernels {
      func.call @kernels_callee() : () -> ()
      acc.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "kernels_callee"}> ({
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_kernels_call"}> ({
    "acc.kernels"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "func.call"() <{callee = @kernels_callee}> : () -> ()
      "acc.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept terminator_accept_2 {
            input: r#"func.func private @use_f32(f32) -> ()

func.func @test_kernels_region() {
  %cst = arith.constant 3.14 : f32
  acc.kernels {
    func.call @use_f32(%cst) : (f32) -> ()
    acc.terminator
  }
  return
}
"#,
            custom: r#"module {
  func.func private @use_f32(f32)
  func.func @test_kernels_region() {
    %cst = arith.constant 3.140000e+00 : f32
    acc.kernels {
      func.call @use_f32(%cst) : (f32) -> ()
      acc.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "use_f32", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_kernels_region"}> ({
    %0 = "arith.constant"() <{value = 3.140000e+00 : f32}> : () -> f32
    "acc.kernels"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "func.call"(%0) <{callee = @use_f32}> : (f32) -> ()
      "acc.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
