#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.declare`: declare implicit region
///
/// The "acc.declare" operation represents an implicit declare region in
/// function (and subroutine in Fortran).
///
/// Example:
///
/// ```mlir
/// %pa = acc.present varPtr(%a : memref<10x10xf32>) -> memref<10x10xf32>
/// acc.declare dataOperands(%pa: memref<10x10xf32>) {
///   // implicit region
/// }
/// ```
#[mlir::op(
    "acc.declare",
    verifier,
    format = "`dataOperands` `(` $dataClauseOperands `:` type($dataClauseOperands) `)` $region attr-dict-with-keyword",
    traits(HasRecursiveMemoryEffects),
    effects(write(
        op,
        resource = "ConstructResource"
    ))
)]
pub struct DeclareOp<'a> {
    #[slot(data_clause_operands_ty, name = "dataClauseOperands")]
    pub data_clause_operands: Vec<ValueId>,
    pub region: RegionId,
    pub data_clause_operands_ty: Vec<Type<'a>>,
}

impl<'a> crate::VerifyOp<'a> for DeclareOp<'a> {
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
        accept declare_accept_0 {
            input: r#"module {
  memref.global @arr : memref<7xf32> = dense<0.0> {acc.declare = #acc.declare<dataClause = acc_create>}
}
"#,
            custom: r#"module {
  memref.global @arr : memref<7xf32> = dense<0.000000e+00> {acc.declare = #acc.declare<dataClause = acc_create>}
}

"#,
            generic: r#""builtin.module"() ({
  "memref.global"() <{initial_value = dense<0.000000e+00> : tensor<7xf32>, sym_name = "arr", type = memref<7xf32>}> {acc.declare = #acc.declare<dataClause = acc_create>} : () -> ()
}) : () -> ()

"#,
        }
        accept declare_accept_1 {
            input: r#"memref.global @memref_global_with_declare : memref<10xf32> = dense<0.0> {acc.declare = #acc.declare<dataClause = acc_copyin>}

func.func private @use_memref(memref<10xf32>) -> ()

func.func @test_memref_get_global_sink() {
  %memref = memref.get_global @memref_global_with_declare : memref<10xf32>
  acc.serial {
    func.call @use_memref(%memref) : (memref<10xf32>) -> ()
    acc.yield
  }
  return
}
"#,
            custom: r#"module {
  memref.global @memref_global_with_declare : memref<10xf32> = dense<0.000000e+00> {acc.declare = #acc.declare<dataClause = acc_copyin>}
  func.func private @use_memref(memref<10xf32>)
  func.func @test_memref_get_global_sink() {
    %0 = memref.get_global @memref_global_with_declare : memref<10xf32>
    acc.serial {
      func.call @use_memref(%0) : (memref<10xf32>) -> ()
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "memref.global"() <{initial_value = dense<0.000000e+00> : tensor<10xf32>, sym_name = "memref_global_with_declare", type = memref<10xf32>}> {acc.declare = #acc.declare<dataClause = acc_copyin>} : () -> ()
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "use_memref", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_memref_get_global_sink"}> ({
    %0 = "memref.get_global"() <{name = @memref_global_with_declare}> : () -> memref<10xf32>
    "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "func.call"(%0) <{callee = @use_memref}> : (memref<10xf32>) -> ()
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept declare_accept_2 {
            input: r#"memref.global @memref_global_reinterpret : memref<2x5xf32> = dense<0.0> {acc.declare = #acc.declare<dataClause = acc_copyin>}

func.func private @use_memref_1d(memref<10xf32>) -> ()

func.func @test_memref_reinterpret_cast_sink() {
  %memref = memref.get_global @memref_global_reinterpret : memref<2x5xf32>
  %reinterpreted = memref.reinterpret_cast %memref to offset: [0], sizes: [10], strides: [1] : memref<2x5xf32> to memref<10xf32>
  acc.serial {
    func.call @use_memref_1d(%reinterpreted) : (memref<10xf32>) -> ()
    acc.yield
  }
  return
}
"#,
            custom: r#"module {
  memref.global @memref_global_reinterpret : memref<2x5xf32> = dense<0.000000e+00> {acc.declare = #acc.declare<dataClause = acc_copyin>}
  func.func private @use_memref_1d(memref<10xf32>)
  func.func @test_memref_reinterpret_cast_sink() {
    %0 = memref.get_global @memref_global_reinterpret : memref<2x5xf32>
    %reinterpret_cast = memref.reinterpret_cast %0 to offset: [0], sizes: [10], strides: [1] : memref<2x5xf32> to memref<10xf32>
    acc.serial {
      func.call @use_memref_1d(%reinterpret_cast) : (memref<10xf32>) -> ()
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "memref.global"() <{initial_value = dense<0.000000e+00> : tensor<2x5xf32>, sym_name = "memref_global_reinterpret", type = memref<2x5xf32>}> {acc.declare = #acc.declare<dataClause = acc_copyin>} : () -> ()
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "use_memref_1d", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_memref_reinterpret_cast_sink"}> ({
    %0 = "memref.get_global"() <{name = @memref_global_reinterpret}> : () -> memref<2x5xf32>
    %1 = "memref.reinterpret_cast"(%0) <{operandSegmentSizes = array<i32: 1, 0, 0, 0>, static_offsets = array<i64: 0>, static_sizes = array<i64: 10>, static_strides = array<i64: 1>}> : (memref<2x5xf32>) -> memref<10xf32>
    "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "func.call"(%1) <{callee = @use_memref_1d}> : (memref<10xf32>) -> ()
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept declare_cover_0 {
            input: r#"func.func @compute3(%a: memref<10x10xf32>, %b: memref<10x10xf32>, %c: memref<10xf32>, %d: memref<10xf32>) {
  %lb = arith.constant 0 : index
  %st = arith.constant 1 : index
  %c10 = arith.constant 10 : index
  %numGangs = arith.constant 10 : i64
  %numWorkers = arith.constant 10 : i64

  %c20 = arith.constant 20 : i32
  %alloc = llvm.alloca %c20 x i32 { acc.declare = #acc.declare<dataClause = acc_create, implicit = true> } : (i32) -> !llvm.ptr
  %createlocal = acc.create varPtr(%alloc : !llvm.ptr) varType(!llvm.array<20 x i32>) -> !llvm.ptr {implicit = true}

  %pa = acc.present varPtr(%a : memref<10x10xf32>) varType(tensor<10x10xf32>) -> memref<10x10xf32>
  %pb = acc.present varPtr(%b : memref<10x10xf32>) varType(tensor<10x10xf32>) -> memref<10x10xf32>
  %pc = acc.present varPtr(%c : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>
  %pd = acc.present varPtr(%d : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>
  acc.declare dataOperands(%pa, %pb, %pc, %pd, %createlocal: memref<10x10xf32>, memref<10x10xf32>, memref<10xf32>, memref<10xf32>, !llvm.ptr) {
  }

  return
}
"#,
            custom: r#"module {
  func.func @compute3(%arg0: memref<10x10xf32>, %arg1: memref<10x10xf32>, %arg2: memref<10xf32>, %arg3: memref<10xf32>) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c10 = arith.constant 10 : index
    %c10_i64 = arith.constant 10 : i64
    %c10_i64_0 = arith.constant 10 : i64
    %c20_i32 = arith.constant 20 : i32
    %0 = llvm.alloca %c20_i32 x i32 {acc.declare = #acc.declare<dataClause = acc_create, implicit = true>} : (i32) -> !llvm.ptr
    %1 = acc.create varPtr(%0 : !llvm.ptr) varType(!llvm.array<20 x i32>) -> !llvm.ptr {implicit = true}
    %2 = acc.present varPtr(%arg0 : memref<10x10xf32>) varType(tensor<10x10xf32>) -> memref<10x10xf32>
    %3 = acc.present varPtr(%arg1 : memref<10x10xf32>) varType(tensor<10x10xf32>) -> memref<10x10xf32>
    %4 = acc.present varPtr(%arg2 : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>
    %5 = acc.present varPtr(%arg3 : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>
    acc.declare dataOperands(%2, %3, %4, %5, %1 : memref<10x10xf32>, memref<10x10xf32>, memref<10xf32>, memref<10xf32>, !llvm.ptr) {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10x10xf32>, memref<10x10xf32>, memref<10xf32>, memref<10xf32>) -> (), sym_name = "compute3"}> ({
  ^bb0(%arg0: memref<10x10xf32>, %arg1: memref<10x10xf32>, %arg2: memref<10xf32>, %arg3: memref<10xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 10 : index}> : () -> index
    %3 = "arith.constant"() <{value = 10 : i64}> : () -> i64
    %4 = "arith.constant"() <{value = 10 : i64}> : () -> i64
    %5 = "arith.constant"() <{value = 20 : i32}> : () -> i32
    %6 = "llvm.alloca"(%5) <{elem_type = i32}> {acc.declare = #acc.declare<dataClause = acc_create, implicit = true>} : (i32) -> !llvm.ptr
    %7 = "acc.create"(%6) <{dataClause = #acc<data_clause acc_create>, implicit = true, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = !llvm.array<20 x i32>}> : (!llvm.ptr) -> !llvm.ptr
    %8 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10x10xf32>}> : (memref<10x10xf32>) -> memref<10x10xf32>
    %9 = "acc.present"(%arg1) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10x10xf32>}> : (memref<10x10xf32>) -> memref<10x10xf32>
    %10 = "acc.present"(%arg2) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    %11 = "acc.present"(%arg3) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.declare"(%8, %9, %10, %11, %7) ({
    }) : (memref<10x10xf32>, memref<10x10xf32>, memref<10xf32>, memref<10xf32>, !llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify declare_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10x10xf32>, memref<10x10xf32>, memref<10xf32>, memref<10xf32>) -> (), sym_name = "compute3"}> ({
  ^bb0(%arg0: memref<10x10xf32>, %arg1: memref<10x10xf32>, %arg2: memref<10xf32>, %arg3: memref<10xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 10 : index}> : () -> index
    %3 = "arith.constant"() <{value = 10 : i64}> : () -> i64
    %4 = "arith.constant"() <{value = 10 : i64}> : () -> i64
    %5 = "arith.constant"() <{value = 20 : i32}> : () -> i32
    %6 = "llvm.alloca"(%5) <{elem_type = i32}> {acc.declare = #acc.declare<dataClause = acc_create, implicit = true>} : (i32) -> !llvm.ptr
    %7 = "acc.create"(%6) <{dataClause = #acc<data_clause acc_create>, implicit = true, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = !llvm.array<20 x i32>}> : (!llvm.ptr) -> !llvm.ptr
    %8 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10x10xf32>}> : (memref<10x10xf32>) -> memref<10x10xf32>
    %9 = "acc.present"(%arg1) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10x10xf32>}> : (memref<10x10xf32>) -> memref<10x10xf32>
    %10 = "acc.present"(%arg2) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    %11 = "acc.present"(%arg3) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.declare"() ({
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"at least one operand must appear on the declare operation"#,
        }
    }
}
