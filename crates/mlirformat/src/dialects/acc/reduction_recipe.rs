#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.reduction.recipe`: reduction recipe
///
/// Declares an OpenACC reduction recipe. The operation requires two
/// mandatory regions and one optional region.
///
///   1. The initializer region specifies how to initialize the local reduction
///      value. The region has a first argument that contains the original value
///      that needs to be reduced, followed by bounds arguments (if any) in order
///      from innermost to outermost dimension. It is expected to `acc.yield` the
///      initialized reduction value.
///   2. The combiner region contains a sequence of operations to combine two
///      values of the reduction type into one. It has the first reduction value,
///      the second reduction value, followed by bounds arguments (if any) in the
///      same order. It is expected to `acc.yield` the combined value.
///   3. The optional destroy region specifies how to destruct the value when it
///      reaches its end of life. It takes the original value, the reduction value,
///      and bounds arguments (if any) in the same order.
///
/// Example:
///
/// ```mlir
/// acc.reduction.recipe @reduction_add_memref : memref<10x20xf32> reduction_operator<add> init {
/// ^bb0(%original: memref<10x20xf32>):
///   // init region contains a sequence of operations to initialize the local
///   // reduction value as specified in 2.5.15
///   %alloca = memref.alloca() : memref<10x20xf32>
///   %cst = arith.constant 0.0 : f32
///   linalg.fill ins(%cst : f32) outs(%alloca : memref<10x20xf32>)
///   acc.yield %alloca : memref<10x20xf32>
/// } combiner {
/// ^bb0(%lhs: memref<10x20xf32>, %rhs: memref<10x20xf32>):
///   // combiner region contains a sequence of operations to combine
///   // two values into one.
///   linalg.add ins(%lhs, %rhs : memref<10x20xf32>, memref<10x20xf32>)
///              outs(%lhs : memref<10x20xf32>)
///   acc.yield %lhs : memref<10x20xf32>
/// } destroy {
/// ^bb0(%original: memref<10x20xf32>, %reduction: memref<10x20xf32>):
///   // destroy region is empty since alloca is automatically cleaned up
///   acc.terminator
/// }
///
/// // Example with bounds for array slicing:
/// acc.reduction.recipe @reduction_add_slice : memref<10x20xf32> reduction_operator<add> init {
/// ^bb0(%original: memref<10x20xf32>, %bounds_inner: !acc.data_bounds_ty, %bounds_outer: !acc.data_bounds_ty):
///   // Extract bounds and create appropriately sized allocation
///   %extent_inner = acc.get_extent %bounds_inner : (!acc.data_bounds_ty) -> index
///   %extent_outer = acc.get_extent %bounds_outer : (!acc.data_bounds_ty) -> index
///   %slice_alloc = memref.alloca(%extent_outer, %extent_inner) : memref<?x?xf32>
///   %cst = arith.constant 0.0 : f32
///   linalg.fill ins(%cst : f32) outs(%slice_alloc : memref<?x?xf32>)
///   // ... base pointer adjustment logic ...
///   acc.yield %result : memref<10x20xf32>
/// } combiner {
/// ^bb0(%lhs: memref<10x20xf32>, %rhs: memref<10x20xf32>, %bounds_inner: !acc.data_bounds_ty, %bounds_outer: !acc.data_bounds_ty):
///   // Extract bounds to operate only on the slice portion
///   %lb_inner = acc.get_lowerbound %bounds_inner : (!acc.data_bounds_ty) -> index
///   %lb_outer = acc.get_lowerbound %bounds_outer : (!acc.data_bounds_ty) -> index
///   %extent_inner = acc.get_extent %bounds_inner : (!acc.data_bounds_ty) -> index
///   %extent_outer = acc.get_extent %bounds_outer : (!acc.data_bounds_ty) -> index
///
///   // Create subviews to access only the slice portions
///   %lhs_slice = memref.subview %lhs[%lb_outer, %lb_inner][%extent_outer, %extent_inner][1, 1]
///     : memref<10x20xf32> to memref<?x?xf32, strided<[20, 1], offset: ?>>
///   %rhs_slice = memref.subview %rhs[%lb_outer, %lb_inner][%extent_outer, %extent_inner][1, 1]
///     : memref<10x20xf32> to memref<?x?xf32, strided<[20, 1], offset: ?>>
///
///   // Combine only the slice portions
///   linalg.add ins(%lhs_slice, %rhs_slice : memref<?x?xf32, strided<[20, 1], offset: ?>>, memref<?x?xf32, strided<[20, 1], offset: ?>>)
///              outs(%lhs_slice : memref<?x?xf32, strided<[20, 1], offset: ?>>)
///   acc.yield %lhs : memref<10x20xf32>
/// }
///
/// // The reduction symbol is then used in the corresponding operation.
/// acc.parallel reduction(@reduction_add_memref -> %a : memref<10x20xf32>) {
/// }
/// ```
///
/// The following table lists the valid operators and the initialization values
/// according to OpenACC 3.3:
///
/// |------------------------------------------------|
/// |        C/C++          |        Fortran         |
/// |-----------------------|------------------------|
/// | operator | init value | operator | init value  |
/// |     +    |      0     |     +    |      0      |
/// |     *    |      1     |     *    |      1      |
/// |    max   |    least   |    max   |    least    |
/// |    min   |   largest  |    min   |   largest   |
/// |     &    |     ~0     |   iand   | all bits on |
/// |     |    |      0     |    ior   |      0      |
/// |     ^    |      0     |   ieor   |      0      |
/// |    &&    |      1     |   .and.  |    .true.   |
/// |    ||    |      0     |    .or.  |   .false.   |
/// |          |            |   .eqv.  |    .true.   |
/// |          |            |  .neqv.  |   .false.   |
/// -------------------------------------------------|
#[mlir::op(
    "acc.reduction.recipe",
    format = "$sym_name `:` $type attr-dict-with-keyword `reduction_operator` $reductionOperator `init` $initRegion `combiner` $combinerRegion (`destroy` $destroyRegion^)?",
    traits(
        AutomaticAllocationScope,
        IsIsolatedFromAbove
    ),
    ods(
        "sym_name" = C::Str,
        "type" = C::Type(None),
        "reductionOperator" = C::DialectCases(
            "acc.reduction_operator",
            Pick::OneOf(&[
                "none",
                "add",
                "mul",
                "max",
                "min",
                "iand",
                "ior",
                "xor",
                "eqv",
                "neqv",
                "land",
                "lor",
                "maximumf",
                "minimumf",
                "maxnumf",
                "minnumf"
            ])
        )
    )
)]
pub struct ReductionRecipeOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    #[attr(name = "reductionOperator", dialect = "acc.reduction_operator")]
    pub reduction_operator: Attribute<'a>,
    #[region(name = "initRegion")]
    pub init_region: RegionId,
    #[region(name = "combinerRegion")]
    pub combiner_region: RegionId,
    #[region(name = "destroyRegion")]
    pub destroy_region: RegionId,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept reduction_recipe_accept_0 {
            input: r#"acc.reduction.recipe @reduction_add_memref_i64 : memref<i64> reduction_operator <add> init {
^bb0(%arg0: memref<i64>):
  %c0_i64 = arith.constant 0 : i64
  %alloca = memref.alloca() : memref<i64>
  memref.store %c0_i64, %alloca[] : memref<i64>
  acc.yield %alloca : memref<i64>
} combiner {
^bb0(%arg0: memref<i64>, %arg1: memref<i64>):
  %0 = memref.load %arg0[] : memref<i64>
  %1 = memref.load %arg1[] : memref<i64>
  %2 = arith.addi %0, %1 : i64
  memref.store %2, %arg0[] : memref<i64>
  acc.yield %arg0 : memref<i64>
}

func.func @acc_reduc_test(%a : memref<i64>) -> () {
  %reduction_a = acc.reduction varPtr(%a : memref<i64>) recipe(@reduction_add_memref_i64) -> memref<i64>
  acc.serial reduction(%reduction_a : memref<i64>) {
  }
  return
}
"#,
            custom: r#"module {
  acc.reduction.recipe @reduction_add_memref_i64 : memref<i64> reduction_operator <add> init {
  ^bb0(%arg0: memref<i64>):
    %c0_i64 = arith.constant 0 : i64
    %alloca = memref.alloca() : memref<i64>
    memref.store %c0_i64, %alloca[] : memref<i64>
    acc.yield %alloca : memref<i64>
  } combiner {
  ^bb0(%arg0: memref<i64>, %arg1: memref<i64>):
    %0 = memref.load %arg0[] : memref<i64>
    %1 = memref.load %arg1[] : memref<i64>
    %2 = arith.addi %0, %1 : i64
    memref.store %2, %arg0[] : memref<i64>
    acc.yield %arg0 : memref<i64>
  }
  func.func @acc_reduc_test(%arg0: memref<i64>) {
    %0 = acc.reduction varPtr(%arg0 : memref<i64>) recipe(@reduction_add_memref_i64) -> memref<i64>
    acc.serial reduction(%0 : memref<i64>) {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.reduction.recipe"() <{reductionOperator = #acc.reduction_operator<add>, sym_name = "reduction_add_memref_i64", type = memref<i64>}> ({
  ^bb0(%arg3: memref<i64>):
    %4 = "arith.constant"() <{value = 0 : i64}> : () -> i64
    %5 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i64>
    "memref.store"(%4, %5) : (i64, memref<i64>) -> ()
    "acc.yield"(%5) : (memref<i64>) -> ()
  }, {
  ^bb0(%arg1: memref<i64>, %arg2: memref<i64>):
    %1 = "memref.load"(%arg1) : (memref<i64>) -> i64
    %2 = "memref.load"(%arg2) : (memref<i64>) -> i64
    %3 = "arith.addi"(%1, %2) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
    "memref.store"(%3, %arg1) : (i64, memref<i64>) -> ()
    "acc.yield"(%arg1) : (memref<i64>) -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<i64>) -> (), sym_name = "acc_reduc_test"}> ({
  ^bb0(%arg0: memref<i64>):
    %0 = "acc.reduction"(%arg0) <{dataClause = #acc<data_clause acc_reduction>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @reduction_add_memref_i64, structured = true, varType = i64}> : (memref<i64>) -> memref<i64>
    "acc.serial"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 0, 0, 0>}> ({
    }) : (memref<i64>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept reduction_recipe_accept_1 {
            input: r#"acc.reduction.recipe @reduction_add_memref_i64 : memref<i64> reduction_operator <add> init {
^bb0(%arg0: memref<i64>):
  %c0_i64 = arith.constant 0 : i64
  %alloca = memref.alloca() : memref<i64>
  memref.store %c0_i64, %alloca[] : memref<i64>
  acc.yield %alloca : memref<i64>
} combiner {
^bb0(%arg0: memref<i64>, %arg1: memref<i64>):
  %0 = memref.load %arg0[] : memref<i64>
  %1 = memref.load %arg1[] : memref<i64>
  %2 = arith.addi %0, %1 : i64
  memref.store %2, %arg0[] : memref<i64>
  acc.yield %arg0 : memref<i64>
}

func.func @acc_kernels_reduc_test(%a : memref<i64>) -> () {
  %reduction_a = acc.reduction varPtr(%a : memref<i64>) recipe(@reduction_add_memref_i64) -> memref<i64>
  acc.kernels reduction(%reduction_a : memref<i64>) {
  }
  return
}
"#,
            custom: r#"module {
  acc.reduction.recipe @reduction_add_memref_i64 : memref<i64> reduction_operator <add> init {
  ^bb0(%arg0: memref<i64>):
    %c0_i64 = arith.constant 0 : i64
    %alloca = memref.alloca() : memref<i64>
    memref.store %c0_i64, %alloca[] : memref<i64>
    acc.yield %alloca : memref<i64>
  } combiner {
  ^bb0(%arg0: memref<i64>, %arg1: memref<i64>):
    %0 = memref.load %arg0[] : memref<i64>
    %1 = memref.load %arg1[] : memref<i64>
    %2 = arith.addi %0, %1 : i64
    memref.store %2, %arg0[] : memref<i64>
    acc.yield %arg0 : memref<i64>
  }
  func.func @acc_kernels_reduc_test(%arg0: memref<i64>) {
    %0 = acc.reduction varPtr(%arg0 : memref<i64>) recipe(@reduction_add_memref_i64) -> memref<i64>
    acc.kernels reduction(%0 : memref<i64>) {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.reduction.recipe"() <{reductionOperator = #acc.reduction_operator<add>, sym_name = "reduction_add_memref_i64", type = memref<i64>}> ({
  ^bb0(%arg3: memref<i64>):
    %4 = "arith.constant"() <{value = 0 : i64}> : () -> i64
    %5 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i64>
    "memref.store"(%4, %5) : (i64, memref<i64>) -> ()
    "acc.yield"(%5) : (memref<i64>) -> ()
  }, {
  ^bb0(%arg1: memref<i64>, %arg2: memref<i64>):
    %1 = "memref.load"(%arg1) : (memref<i64>) -> i64
    %2 = "memref.load"(%arg2) : (memref<i64>) -> i64
    %3 = "arith.addi"(%1, %2) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
    "memref.store"(%3, %arg1) : (i64, memref<i64>) -> ()
    "acc.yield"(%arg1) : (memref<i64>) -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<i64>) -> (), sym_name = "acc_kernels_reduc_test"}> ({
  ^bb0(%arg0: memref<i64>):
    %0 = "acc.reduction"(%arg0) <{dataClause = #acc<data_clause acc_reduction>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @reduction_add_memref_i64, structured = true, varType = i64}> : (memref<i64>) -> memref<i64>
    "acc.kernels"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0>}> ({
    }) : (memref<i64>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept reduction_recipe_accept_2 {
            input: r#"acc.reduction.recipe @reduction_add_memref_f64 : memref<f64> reduction_operator <add> init {
^bb0(%arg0: memref<f64>):
  %cst = arith.constant 0.000000e+00 : f64
  %0 = memref.alloca() : memref<f64>
  memref.store %cst, %0[] : memref<f64>
  acc.yield %0 : memref<f64>
} combiner {
^bb0(%arg0: memref<f64>, %arg1: memref<f64>):
  %0 = memref.load %arg0[] : memref<f64>
  %1 = memref.load %arg1[] : memref<f64>
  %2 = arith.addf %0, %1 fastmath<contract> : f64
  memref.store %2, %arg0[] : memref<f64>
  acc.yield %arg0 : memref<f64>
}
func.func @par_reduction_clause_(%arg0: memref<f64>) {
  %cst = arith.constant 1.000000e+00 : f64
  %0 = acc.reduction varPtr(%arg0 : memref<f64>) recipe(@reduction_add_memref_f64) -> memref<f64> {name = "tmp"}
  acc.parallel reduction(%0 : memref<f64>) {
    %1 = memref.load %0[] : memref<f64>
    %2 = arith.addf %1, %cst fastmath<contract> : f64
    memref.store %2, %0[] : memref<f64>
    acc.yield
  }
  return
}
"#,
            custom: r#"module {
  acc.reduction.recipe @reduction_add_memref_f64 : memref<f64> reduction_operator <add> init {
  ^bb0(%arg0: memref<f64>):
    %cst = arith.constant 0.000000e+00 : f64
    %alloca = memref.alloca() : memref<f64>
    memref.store %cst, %alloca[] : memref<f64>
    acc.yield %alloca : memref<f64>
  } combiner {
  ^bb0(%arg0: memref<f64>, %arg1: memref<f64>):
    %0 = memref.load %arg0[] : memref<f64>
    %1 = memref.load %arg1[] : memref<f64>
    %2 = arith.addf %0, %1 fastmath<contract> : f64
    memref.store %2, %arg0[] : memref<f64>
    acc.yield %arg0 : memref<f64>
  }
  func.func @par_reduction_clause_(%arg0: memref<f64>) {
    %cst = arith.constant 1.000000e+00 : f64
    %0 = acc.reduction varPtr(%arg0 : memref<f64>) recipe(@reduction_add_memref_f64) -> memref<f64> {name = "tmp"}
    acc.parallel reduction(%0 : memref<f64>) {
      %1 = memref.load %0[] : memref<f64>
      %2 = arith.addf %1, %cst fastmath<contract> : f64
      memref.store %2, %0[] : memref<f64>
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.reduction.recipe"() <{reductionOperator = #acc.reduction_operator<add>, sym_name = "reduction_add_memref_f64", type = memref<f64>}> ({
  ^bb0(%arg3: memref<f64>):
    %7 = "arith.constant"() <{value = 0.000000e+00 : f64}> : () -> f64
    %8 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<f64>
    "memref.store"(%7, %8) : (f64, memref<f64>) -> ()
    "acc.yield"(%8) : (memref<f64>) -> ()
  }, {
  ^bb0(%arg1: memref<f64>, %arg2: memref<f64>):
    %4 = "memref.load"(%arg1) : (memref<f64>) -> f64
    %5 = "memref.load"(%arg2) : (memref<f64>) -> f64
    %6 = "arith.addf"(%4, %5) <{fastmath = #arith.fastmath<contract>}> : (f64, f64) -> f64
    "memref.store"(%6, %arg1) : (f64, memref<f64>) -> ()
    "acc.yield"(%arg1) : (memref<f64>) -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<f64>) -> (), sym_name = "par_reduction_clause_"}> ({
  ^bb0(%arg0: memref<f64>):
    %0 = "arith.constant"() <{value = 1.000000e+00 : f64}> : () -> f64
    %1 = "acc.reduction"(%arg0) <{dataClause = #acc<data_clause acc_reduction>, implicit = false, modifiers = #acc<data_clause_modifier none>, name = "tmp", operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @reduction_add_memref_f64, structured = true, varType = f64}> : (memref<f64>) -> memref<f64>
    "acc.parallel"(%1) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0>}> ({
      %2 = "memref.load"(%1) : (memref<f64>) -> f64
      %3 = "arith.addf"(%2, %0) <{fastmath = #arith.fastmath<contract>}> : (f64, f64) -> f64
      "memref.store"(%3, %1) : (f64, memref<f64>) -> ()
      "acc.yield"() : () -> ()
    }) : (memref<f64>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::SymbolOpInterface<'a> for ReductionRecipeOp<'a> {}
