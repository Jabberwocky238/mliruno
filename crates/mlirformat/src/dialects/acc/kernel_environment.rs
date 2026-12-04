#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.kernel_environment`: Decomposition of compute constructs to capture data mapping and asynchronous behavior information
///
/// The `acc.kernel_environment` operation represents a decomposition of
/// any OpenACC compute construct (acc.kernels, acc.parallel, or
/// acc.serial) that captures data mapping and asynchronous behavior:
/// - data clause operands
/// - async clause operands
/// - wait clause operands
///
/// This allows kernel execution parallelism and privatization to be
/// handled separately, facilitating eventual lowering to GPU dialect where
/// kernel launching and compute offloading are handled separately.
#[mlir::op("acc.kernel_environment", format = "oilist( `dataOperands` `(` $dataClauseOperands `:` type($dataClauseOperands) `)` | `async` `` custom<OperandWithKeywordOnly>($asyncOperand, type($asyncOperand), $asyncOnly) | `wait_devnum` `(` $waitDevnum `:` type($waitDevnum) `)` | `wait` `` custom<OperandsWithKeywordOnly>($waitOperands, type($waitOperands), $waitOnly) ) $region attr-dict", traits(AttrSizedOperandSegments, HasRecursiveMemoryEffects, NoTerminator, SingleBlock), effects(write(op, resource = "ConstructResource"), read(op, resource = "CurrentDeviceIdResource")), ods("asyncOnly" = C::Unit, "waitOnly" = C::Unit))]
pub struct KernelEnvironmentOp<'a> {
    #[slot(data_clause_operands_ty, name = "dataClauseOperands")]
    pub data_clause_operands: Vec<ValueId>,
    #[slot(async_operand_ty, name = "asyncOperand")]
    pub async_operand: Vec<ValueId>,
    #[slot(wait_devnum_ty, name = "waitDevnum")]
    pub wait_devnum: Vec<ValueId>,
    #[slot(wait_operands_ty, name = "waitOperands")]
    pub wait_operands: Vec<ValueId>,
    #[attr(name = "asyncOnly")]
    pub async_only: bool,
    #[attr(name = "waitOnly")]
    pub wait_only: bool,
    pub region: RegionId,
    pub data_clause_operands_ty: Vec<Type<'a>>,
    pub async_operand_ty: Vec<Type<'a>>,
    pub wait_devnum_ty: Vec<Type<'a>>,
    pub wait_operands_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept kernel_environment_accept_0 {
            input: r#"func.func @no_crash_acc_kernel_environment(%data: memref<8xi32>) {
  acc.kernel_environment {
    acc.compute_region {
      acc.yield
    } {origin = "acc.parallel"}
  }
  return
}
"#,
            custom: r#"module {
  func.func @no_crash_acc_kernel_environment(%arg0: memref<8xi32>) {
    acc.kernel_environment {
      acc.compute_region {
        acc.yield
      } {origin = "acc.parallel"}
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<8xi32>) -> (), sym_name = "no_crash_acc_kernel_environment"}> ({
  ^bb0(%arg0: memref<8xi32>):
    "acc.kernel_environment"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
      "acc.compute_region"() <{operandSegmentSizes = array<i32: 0, 0, 0>, origin = "acc.parallel"}> ({
        "acc.yield"() : () -> ()
      }) : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept kernel_environment_accept_1 {
            input: r#"func.func @kernel_environment_canonicalization(%q1: i32, %q2: i32, %q3: i32) {
  acc.kernel_environment {
  }

  acc.kernel_environment wait(%q1, %q2 : i32, i32) {
  }

  acc.kernel_environment wait {
  }

  acc.kernel_environment wait(%q3 : i32) {
  }

  return
}
"#,
            custom: r#"module {
  func.func @kernel_environment_canonicalization(%arg0: i32, %arg1: i32, %arg2: i32) {
    acc.kernel_environment {
    }
    acc.kernel_environment wait(%arg0, %arg1 : i32, i32) {
    }
    acc.kernel_environment wait {
    }
    acc.kernel_environment wait(%arg2 : i32) {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32, i32) -> (), sym_name = "kernel_environment_canonicalization"}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32):
    "acc.kernel_environment"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
    ^bb0:
    }) : () -> ()
    "acc.kernel_environment"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 0, 0, 0, 2>}> ({
    ^bb0:
    }) : (i32, i32) -> ()
    "acc.kernel_environment"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>, waitOnly}> ({
    ^bb0:
    }) : () -> ()
    "acc.kernel_environment"(%arg2) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>}> ({
    ^bb0:
    }) : (i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept kernel_environment_accept_2 {
            input: r#"func.func @scf_for_sequential() {
  acc.kernel_environment {
    acc.compute_region {
      %c0 = arith.constant 0 : index
      %c1 = arith.constant 1 : index
      %c4 = arith.constant 4 : index
      scf.for %iv = %c0 to %c4 step %c1 {
      }
      acc.yield
    } {origin = "acc.parallel"}
  }
  return
}
"#,
            custom: r#"module {
  func.func @scf_for_sequential() {
    acc.kernel_environment {
      acc.compute_region {
        %c0 = arith.constant 0 : index
        %c1 = arith.constant 1 : index
        %c4 = arith.constant 4 : index
        scf.for %arg0 = %c0 to %c4 step %c1 {
        }
        acc.yield
      } {origin = "acc.parallel"}
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "scf_for_sequential"}> ({
    "acc.kernel_environment"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
      "acc.compute_region"() <{operandSegmentSizes = array<i32: 0, 0, 0>, origin = "acc.parallel"}> ({
        %0 = "arith.constant"() <{value = 0 : index}> : () -> index
        %1 = "arith.constant"() <{value = 1 : index}> : () -> index
        %2 = "arith.constant"() <{value = 4 : index}> : () -> index
        "scf.for"(%0, %2, %1) ({
        ^bb0(%arg0: index):
          "scf.yield"() : () -> ()
        }) : (index, index, index) -> ()
        "acc.yield"() : () -> ()
      }) : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
