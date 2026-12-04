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
#[mlir::op(
    "acc.kernel_environment",
    format = "oilist(`dataOperands` `(` $dataClauseOperands `:` type($dataClauseOperands) `)` | `async` `` custom<OperandWithKeywordOnly>($asyncOperand, type($asyncOperand), $asyncOnly) | `wait_devnum` `(` $waitDevnum `:` type($waitDevnum) `)` | `wait` `` custom<OperandsWithKeywordOnly>($waitOperands, type($waitOperands), $waitOnly)) $region attr-dict",
    traits(
        AttrSizedOperandSegments,
        HasRecursiveMemoryEffects,
        NoTerminator,
        SingleBlock
    ),
    effects(
        write(
            op,
            resource = "ConstructResource"
        ),
        read(
            op,
            resource = "CurrentDeviceIdResource"
        )
    ),
    ods(
        "asyncOnly" = C::Unit,
        "waitOnly" = C::Unit
    ),
    types(
        "dataClauseOperands" = Tp::Not(&Tp::Token),
        "asyncOperand" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ]),
        "waitDevnum" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ]),
        "waitOperands" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ])
    )
)]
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
        accept kernel_environment_cover_0 {
            input: r#"func.func @compute_region_unknown_width(%data: memref<100xf32>) {
  %copyin = acc.copyin varPtr(%data : memref<100xf32>) -> memref<100xf32>
  acc.kernel_environment dataOperands(%copyin : memref<100xf32>) {
    %w0 = acc.par_width {par_dim = #acc.par_dim<thread_x>}
    acc.compute_region launch(%arg0 = %w0)
        ins(%arg1 = %copyin) : (memref<100xf32>) {
      %c0 = arith.constant 0 : index
      %c1 = arith.constant 1 : index
      %c100 = arith.constant 100 : index
      scf.parallel (%iv) = (%c0) to (%c100) step (%c1) {
        scf.reduce
      } {acc.par_dims = #acc<par_dims[thread_x]>}
      acc.yield
    } {origin = "acc.kernels"}
  }
  acc.delete accPtr(%copyin : memref<100xf32>)
  return
}
"#,
            custom: r#"module {
  func.func @compute_region_unknown_width(%arg0: memref<100xf32>) {
    %0 = acc.copyin varPtr(%arg0 : memref<100xf32>) -> memref<100xf32>
    acc.kernel_environment dataOperands(%0 : memref<100xf32>) {
      %1 = acc.par_width {par_dim = #acc.par_dim<thread_x>}
      acc.compute_region launch(%arg1 = %1) ins(%arg2 = %0) : (memref<100xf32>) {
        %c0 = arith.constant 0 : index
        %c1 = arith.constant 1 : index
        %c100 = arith.constant 100 : index
        scf.parallel (%arg3) = (%c0) to (%c100) step (%c1) {
          scf.reduce 
        } {acc.par_dims = #acc<par_dims[thread_x]>}
        acc.yield
      } {origin = "acc.kernels"}
    }
    acc.delete accPtr(%0 : memref<100xf32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<100xf32>) -> (), sym_name = "compute_region_unknown_width"}> ({
  ^bb0(%arg0: memref<100xf32>):
    %0 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<100xf32>) -> memref<100xf32>
    "acc.kernel_environment"(%0) <{operandSegmentSizes = array<i32: 1, 0, 0, 0>}> ({
      %1 = "acc.par_width"() <{par_dim = #acc.par_dim<thread_x>}> : () -> index
      "acc.compute_region"(%1, %0) <{operandSegmentSizes = array<i32: 1, 1, 0>, origin = "acc.kernels"}> ({
      ^bb0(%arg1: index, %arg2: memref<100xf32>):
        %2 = "arith.constant"() <{value = 0 : index}> : () -> index
        %3 = "arith.constant"() <{value = 1 : index}> : () -> index
        %4 = "arith.constant"() <{value = 100 : index}> : () -> index
        "scf.parallel"(%2, %4, %3) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>}> ({
        ^bb0(%arg3: index):
          "scf.reduce"() : () -> ()
        }) {acc.par_dims = #acc<par_dims[thread_x]>} : (index, index, index) -> ()
        "acc.yield"() : () -> ()
      }) : (index, memref<100xf32>) -> ()
    }) : (memref<100xf32>) -> ()
    "acc.delete"(%0) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<100xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept kernel_environment_cover_1 {
            input: r#"func.func @test_kernel_environment_with_async(%arg0: memref<1024xf32>) {
  %c1 = arith.constant 1 : index
  %c1024 = arith.constant 1024 : index
  %async_val = arith.constant 1 : i32

  %create = acc.create varPtr(%arg0 : memref<1024xf32>) async(%async_val : i32) -> memref<1024xf32>

  // Kernel environment with async clause
  acc.kernel_environment dataOperands(%create : memref<1024xf32>) async(%async_val : i32) {
    gpu.launch blocks(%bx, %by, %bz) in (%grid_x = %c1, %grid_y = %c1, %grid_z = %c1)
               threads(%tx, %ty, %tz) in (%block_x = %c1024, %block_y = %c1, %block_z = %c1) {
      %f0 = arith.constant 0.0 : f32
      memref.store %f0, %create[%tx] : memref<1024xf32>
      gpu.terminator
    }
  }

  acc.copyout accPtr(%create : memref<1024xf32>) async(%async_val : i32) to varPtr(%arg0 : memref<1024xf32>)

  return
}
"#,
            custom: r#"module {
  func.func @test_kernel_environment_with_async(%arg0: memref<1024xf32>) {
    %c1 = arith.constant 1 : index
    %c1024 = arith.constant 1024 : index
    %c1_i32 = arith.constant 1 : i32
    %0 = acc.create varPtr(%arg0 : memref<1024xf32>) async(%c1_i32 : i32) -> memref<1024xf32>
    acc.kernel_environment dataOperands(%0 : memref<1024xf32>) async(%c1_i32 : i32) {
      gpu.launch blocks(%arg1, %arg2, %arg3) in (%arg7 = %c1, %arg8 = %c1, %arg9 = %c1) threads(%arg4, %arg5, %arg6) in (%arg10 = %c1024, %arg11 = %c1, %arg12 = %c1) {
        %cst = arith.constant 0.000000e+00 : f32
        memref.store %cst, %0[%arg4] : memref<1024xf32>
        gpu.terminator
      }
    }
    acc.copyout accPtr(%0 : memref<1024xf32>) async(%c1_i32 : i32) to varPtr(%arg0 : memref<1024xf32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<1024xf32>) -> (), sym_name = "test_kernel_environment_with_async"}> ({
  ^bb0(%arg0: memref<1024xf32>):
    %0 = "arith.constant"() <{value = 1 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1024 : index}> : () -> index
    %2 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %3 = "acc.create"(%arg0, %2) <{asyncOperandsDeviceType = [#acc.device_type<none>], dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 1>, structured = true, varType = f32}> : (memref<1024xf32>, i32) -> memref<1024xf32>
    "acc.kernel_environment"(%3, %2) <{operandSegmentSizes = array<i32: 1, 1, 0, 0>}> ({
      "gpu.launch"(%0, %0, %0, %1, %0, %0) <{operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0>}> ({
      ^bb0(%arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index, %arg7: index, %arg8: index, %arg9: index, %arg10: index, %arg11: index, %arg12: index):
        %4 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
        "memref.store"(%4, %3, %arg4) : (f32, memref<1024xf32>, index) -> ()
        "gpu.terminator"() : () -> ()
      }) : (index, index, index, index, index, index) -> ()
    }) : (memref<1024xf32>, i32) -> ()
    "acc.copyout"(%3, %arg0, %2) <{asyncOperandsDeviceType = [#acc.device_type<none>], dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 1>, structured = true, varType = f32}> : (memref<1024xf32>, memref<1024xf32>, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept kernel_environment_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<8xi32>) -> (), sym_name = "no_crash_acc_kernel_environment"}> ({
  ^bb0(%arg0: memref<8xi32>):
    "acc.kernel_environment"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>, asyncOnly = unit}> ({
      "acc.compute_region"() <{operandSegmentSizes = array<i32: 0, 0, 0>, origin = "acc.parallel"}> ({
        "acc.yield"() : () -> ()
      }) : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @no_crash_acc_kernel_environment(%arg0: memref<8xi32>) {
    acc.kernel_environment async {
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
    "acc.kernel_environment"() <{asyncOnly, operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
      "acc.compute_region"() <{operandSegmentSizes = array<i32: 0, 0, 0>, origin = "acc.parallel"}> ({
        "acc.yield"() : () -> ()
      }) : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept kernel_environment_cover_3 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32, i32) -> (), sym_name = "kernel_environment_canonicalization"}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32):
    "acc.kernel_environment"(%arg0) <{operandSegmentSizes = array<i32: 0, 0, 1, 0>}> ({
    ^bb0:
    }) : (i32) -> ()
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
            custom: r#"module {
  func.func @kernel_environment_canonicalization(%arg0: i32, %arg1: i32, %arg2: i32) {
    acc.kernel_environment wait_devnum(%arg0 : i32) {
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
    "acc.kernel_environment"(%arg0) <{operandSegmentSizes = array<i32: 0, 0, 1, 0>}> ({
    ^bb0:
    }) : (i32) -> ()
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
    }
}
