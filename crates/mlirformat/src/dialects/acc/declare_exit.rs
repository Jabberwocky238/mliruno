#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.declare_exit`: declare directive - exit from implicit data region
///
/// The "acc.declare_exit" operation represents the OpenACC declare directive
/// and captures the exit semantics from the implicit data region.
/// This operation is modeled similarly to "acc.exit_data".
///
/// Example showing `acc declare device_resident(a)`:
///
/// ```mlir
/// %0 = acc.getdeviceptr varPtr(%a : !llvm.ptr) -> !llvm.ptr {dataClause = #acc<data_clause declare_device_resident>}
/// acc.declare_exit dataOperands(%0 : !llvm.ptr)
/// acc.delete accPtr(%0 : !llvm.ptr) {dataClause = #acc<data_clause declare_device_resident>}
/// ```
#[mlir::op(
    "acc.declare_exit",
    verifier,
    format = "oilist(`token` `(` $token `)` | `dataOperands` `(` $dataClauseOperands `:` type($dataClauseOperands) `)`) attr-dict-with-keyword",
    traits(AttrSizedOperandSegments),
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
    types("token" = Tp::Dialect("acc.declare_token"))
)]
pub struct DeclareExitOp<'a> {
    #[slot(token_ty)]
    pub token: Vec<ValueId>,
    #[slot(data_clause_operands_ty, name = "dataClauseOperands")]
    pub data_clause_operands: Vec<ValueId>,
    #[dtype(is = "!acc.declare_token")]
    pub token_ty: Type<'a>,
    pub data_clause_operands_ty: Vec<Type<'a>>,
}

impl<'a> crate::VerifyOp<'a> for DeclareExitOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            if ssa.spec(op).operands.iter().position(|g| g.name == "token").map(|k| ssa.operand_group(op, k).len()) == Some(0) && ssa.spec(op).operands.iter().position(|g| g.name == "data_clause_operands").map(|k| ssa.operand_group(op, k).len()) == Some(0) {
                return Err("at least one operand must appear on the declare operation".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept declare_exit_accept_0 {
            input: r#"func.func @test(%a: memref<10xf32>) {
  %declare = acc.create varPtr(%a : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32> {name = "arr"}
  %token = acc.declare_enter dataOperands(%declare : memref<10xf32>)
  acc.kernels dataOperands(%declare : memref<10xf32>) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1.000000e+00 : f32
    memref.store %c1, %a[%c0] : memref<10xf32>
    acc.terminator
  }
  acc.declare_exit token(%token) dataOperands(%declare : memref<10xf32>)
  return
}
"#,
            custom: r#"module {
  func.func @test(%arg0: memref<10xf32>) {
    %0 = acc.create varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32> {name = "arr"}
    %1 = acc.declare_enter dataOperands(%0 : memref<10xf32>)
    acc.kernels dataOperands(%0 : memref<10xf32>) {
      %c0 = arith.constant 0 : index
      %cst = arith.constant 1.000000e+00 : f32
      memref.store %cst, %arg0[%c0] : memref<10xf32>
      acc.terminator
    }
    acc.declare_exit token(%1) dataOperands(%0 : memref<10xf32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, name = "arr", operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    %1 = "acc.declare_enter"(%0) : (memref<10xf32>) -> !acc.declare_token
    "acc.kernels"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1>}> ({
      %2 = "arith.constant"() <{value = 0 : index}> : () -> index
      %3 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
      "memref.store"(%3, %arg0, %2) : (f32, memref<10xf32>, index) -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<10xf32>) -> ()
    "acc.declare_exit"(%1, %0) <{operandSegmentSizes = array<i32: 1, 1>}> : (!acc.declare_token, memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept declare_exit_accept_1 {
            input: r#"func.func @test_declare_deviceptr_arg_in_parallel(%arg0: memref<?xi8>) {
  %c0 = arith.constant 0 : index
  %view = memref.view %arg0[%c0][] {acc.declare = #acc.declare<dataClause = acc_deviceptr>} : memref<?xi8> to memref<10xf32>
  %devptr = acc.deviceptr varPtr(%view : memref<10xf32>) -> memref<10xf32> {name = "arg0"}
  %token = acc.declare_enter dataOperands(%devptr : memref<10xf32>)
  acc.parallel {
    %c0_1 = arith.constant 0 : index
    %load = memref.load %arg0[%c0_1] : memref<?xi8>
    acc.yield
  }
  acc.declare_exit token(%token) dataOperands(%devptr : memref<10xf32>)
  return
}
"#,
            custom: r#"module {
  func.func @test_declare_deviceptr_arg_in_parallel(%arg0: memref<?xi8>) {
    %c0 = arith.constant 0 : index
    %view = memref.view %arg0[%c0][] {acc.declare = #acc.declare<dataClause = acc_deviceptr>} : memref<?xi8> to memref<10xf32>
    %0 = acc.deviceptr varPtr(%view : memref<10xf32>) -> memref<10xf32> {name = "arg0"}
    %1 = acc.declare_enter dataOperands(%0 : memref<10xf32>)
    acc.parallel {
      %c0_0 = arith.constant 0 : index
      %2 = memref.load %arg0[%c0_0] : memref<?xi8>
      acc.yield
    }
    acc.declare_exit token(%1) dataOperands(%0 : memref<10xf32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xi8>) -> (), sym_name = "test_declare_deviceptr_arg_in_parallel"}> ({
  ^bb0(%arg0: memref<?xi8>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "memref.view"(%arg0, %0) {acc.declare = #acc.declare<dataClause = acc_deviceptr>} : (memref<?xi8>, index) -> memref<10xf32>
    %2 = "acc.deviceptr"(%1) <{dataClause = #acc<data_clause acc_deviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, name = "arg0", operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<10xf32>) -> memref<10xf32>
    %3 = "acc.declare_enter"(%2) : (memref<10xf32>) -> !acc.declare_token
    "acc.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %4 = "arith.constant"() <{value = 0 : index}> : () -> index
      %5 = "memref.load"(%arg0, %4) : (memref<?xi8>, index) -> i8
      "acc.yield"() : () -> ()
    }) : () -> ()
    "acc.declare_exit"(%3, %2) <{operandSegmentSizes = array<i32: 1, 1>}> : (!acc.declare_token, memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept declare_exit_accept_2 {
            input: r#"llvm.mlir.global external @globalvar() { acc.declare = #acc.declare<dataClause = acc_create> } : i32 {
  %0 = llvm.mlir.constant(0 : i32) : i32
  llvm.return %0 : i32
}

acc.global_ctor @acc_constructor {
  %0 = llvm.mlir.addressof @globalvar { acc.declare = #acc.declare<dataClause = acc_create> } : !llvm.ptr
  %1 = acc.create varPtr(%0 : !llvm.ptr) varType(i32) -> !llvm.ptr
  acc.declare_enter dataOperands(%1 : !llvm.ptr)
  acc.terminator
}

acc.global_dtor @acc_destructor {
  %0 = llvm.mlir.addressof @globalvar { acc.declare = #acc.declare<dataClause = acc_create> } : !llvm.ptr
  %1 = acc.getdeviceptr varPtr(%0 : !llvm.ptr) varType(i32) -> !llvm.ptr {dataClause = #acc<data_clause acc_create>}
  acc.declare_exit dataOperands(%1 : !llvm.ptr)
  acc.delete accPtr(%1 : !llvm.ptr)
  acc.terminator
}
"#,
            custom: r#"module {
  llvm.mlir.global external @globalvar() {acc.declare = #acc.declare<dataClause = acc_create>, addr_space = 0 : i32} : i32 {
    %0 = llvm.mlir.constant(0 : i32) : i32
    llvm.return %0 : i32
  }
  acc.global_ctor @acc_constructor {
    %0 = llvm.mlir.addressof @globalvar {acc.declare = #acc.declare<dataClause = acc_create>} : !llvm.ptr
    %1 = acc.create varPtr(%0 : !llvm.ptr) varType(i32) -> !llvm.ptr
    %2 = acc.declare_enter dataOperands(%1 : !llvm.ptr)
    acc.terminator
  }
  acc.global_dtor @acc_destructor {
    %0 = llvm.mlir.addressof @globalvar {acc.declare = #acc.declare<dataClause = acc_create>} : !llvm.ptr
    %1 = acc.getdeviceptr varPtr(%0 : !llvm.ptr) varType(i32) -> !llvm.ptr {dataClause = #acc<data_clause acc_create>}
    acc.declare_exit dataOperands(%1 : !llvm.ptr)
    acc.delete accPtr(%1 : !llvm.ptr)
    acc.terminator
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<external>, sym_name = "globalvar", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %5 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    "llvm.return"(%5) : (i32) -> ()
  }) {acc.declare = #acc.declare<dataClause = acc_create>} : () -> ()
  "acc.global_ctor"() <{sym_name = "acc_constructor"}> ({
    %2 = "llvm.mlir.addressof"() <{global_name = @globalvar}> {acc.declare = #acc.declare<dataClause = acc_create>} : () -> !llvm.ptr
    %3 = "acc.create"(%2) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (!llvm.ptr) -> !llvm.ptr
    %4 = "acc.declare_enter"(%3) : (!llvm.ptr) -> !acc.declare_token
    "acc.terminator"() : () -> ()
  }) : () -> ()
  "acc.global_dtor"() <{sym_name = "acc_destructor"}> ({
    %0 = "llvm.mlir.addressof"() <{global_name = @globalvar}> {acc.declare = #acc.declare<dataClause = acc_create>} : () -> !llvm.ptr
    %1 = "acc.getdeviceptr"(%0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (!llvm.ptr) -> !llvm.ptr
    "acc.declare_exit"(%1) <{operandSegmentSizes = array<i32: 0, 1>}> : (!llvm.ptr) -> ()
    "acc.delete"(%1) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    "acc.terminator"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept declare_exit_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, name = "arr", operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    %1 = "acc.declare_enter"(%0) : (memref<10xf32>) -> !acc.declare_token
    "acc.kernels"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1>}> ({
      %2 = "arith.constant"() <{value = 0 : index}> : () -> index
      %3 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
      "memref.store"(%3, %arg0, %2) : (f32, memref<10xf32>, index) -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<10xf32>) -> ()
    "acc.declare_exit"(%1) <{operandSegmentSizes = array<i32: 1, 0>}> : (!acc.declare_token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test(%arg0: memref<10xf32>) {
    %0 = acc.create varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32> {name = "arr"}
    %1 = acc.declare_enter dataOperands(%0 : memref<10xf32>)
    acc.kernels dataOperands(%0 : memref<10xf32>) {
      %c0 = arith.constant 0 : index
      %cst = arith.constant 1.000000e+00 : f32
      memref.store %cst, %arg0[%c0] : memref<10xf32>
      acc.terminator
    }
    acc.declare_exit token(%1)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, name = "arr", operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    %1 = "acc.declare_enter"(%0) : (memref<10xf32>) -> !acc.declare_token
    "acc.kernels"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1>}> ({
      %2 = "arith.constant"() <{value = 0 : index}> : () -> index
      %3 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
      "memref.store"(%3, %arg0, %2) : (f32, memref<10xf32>, index) -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<10xf32>) -> ()
    "acc.declare_exit"(%1) <{operandSegmentSizes = array<i32: 1, 0>}> : (!acc.declare_token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
