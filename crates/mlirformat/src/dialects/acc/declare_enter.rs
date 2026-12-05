#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.declare_enter`: declare directive - entry to implicit data region
///
/// The "acc.declare_enter" operation represents the OpenACC declare directive
/// and captures the entry semantics to the implicit data region.
/// This operation is modeled similarly to "acc.enter_data".
///
/// Example showing `acc declare create(a)`:
///
/// ```mlir
/// %0 = acc.create varPtr(%a : !llvm.ptr) -> !llvm.ptr
/// acc.declare_enter dataOperands(%0 : !llvm.ptr)
/// ```
#[mlir::op(
    "acc.declare_enter",
    verifier,
    format = "oilist(`dataOperands` `(` $dataClauseOperands `:` type($dataClauseOperands) `)`) attr-dict-with-keyword",
    results(token),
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
pub struct DeclareEnterOp<'a> {
    #[slot(data_clause_operands_ty, name = "dataClauseOperands")]
    pub data_clause_operands: Vec<ValueId>,
    pub data_clause_operands_ty: Vec<Type<'a>>,
    #[dtype(is = "!acc.declare_token")]
    pub token: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for DeclareEnterOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            if ssa.spec(op).operands.iter().position(|g| g.name == "data_clause_operands").map(|k| ssa.operand_group(op, k).len()) == Some(0) {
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
        accept declare_enter_accept_0 {
            input: r#"func.func @test_getdeviceptr_opaque_ptr(%a: !llvm.ptr) -> () {
  %0 = acc.getdeviceptr varPtr(%a : !llvm.ptr) -> !llvm.ptr
  acc.declare_enter dataOperands(%0 : !llvm.ptr)
  return
}
"#,
            custom: r#"module {
  func.func @test_getdeviceptr_opaque_ptr(%arg0: !llvm.ptr) {
    %0 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) -> !llvm.ptr
    %1 = acc.declare_enter dataOperands(%0 : !llvm.ptr)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "test_getdeviceptr_opaque_ptr"}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = !llvm.ptr}> : (!llvm.ptr) -> !llvm.ptr
    %1 = "acc.declare_enter"(%0) : (!llvm.ptr) -> !acc.declare_token
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept declare_enter_accept_1 {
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
        accept declare_enter_accept_2 {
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
        reject_verify declare_enter_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "test_getdeviceptr_opaque_ptr"}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = !llvm.ptr}> : (!llvm.ptr) -> !llvm.ptr
    %1 = "acc.declare_enter"() : () -> !acc.declare_token
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"at least one operand must appear on the declare operation"#,
        }
    }
}
