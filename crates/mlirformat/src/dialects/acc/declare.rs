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
#[mlir::op("acc.declare", format = "`dataOperands` `(` $dataClauseOperands `:` type($dataClauseOperands) `)` $region attr-dict-with-keyword", traits(HasRecursiveMemoryEffects), effects(write(op, resource = "ConstructResource")))]
pub struct DeclareOp<'a> {
    #[slot(data_clause_operands_ty, name = "dataClauseOperands")]
    pub data_clause_operands: Vec<ValueId>,
    pub region: RegionId,
    pub data_clause_operands_ty: Vec<Type<'a>>,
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
    }
}
