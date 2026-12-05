#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.firstprivate.recipe`: privatization recipe
///
/// Declares an OpenACC privatization recipe with copy of the initial value.
/// The operation requires two mandatory regions and one optional.
///
///   1. The initializer region specifies how to allocate and initialize a new
///      private value. For example in Fortran, a derived-type might have a
///      default initialization. The region has an argument that contains the
///      original value that needs to be privatized, followed by bounds arguments
///      (if any) in order from innermost to outermost dimension. The region must
///      yield the privatized copy.
///   2. The copy region specifies how to copy the initial value to the newly
///      created private value. It takes the original value, the privatized
///      value, followed by bounds arguments (if any) in the same order.
///   3. The destroy region specifies how to destruct the value when it reaches
///      its end of life. It takes the original value, the privatized value, and
///      bounds arguments (if any) in the same order. It is optional.
///
/// A single privatization recipe can be used for multiple operand if they have
/// the same type and do not require a specific default initialization.
///
/// Example:
///
/// ```mlir
/// acc.firstprivate.recipe @firstprivate_memref : memref<10x20xf32> init {
/// ^bb0(%original: memref<10x20xf32>):
///   // init region contains a sequence of operations to create and
///   // initialize the copy. It yields the privatized copy.
///   %alloca = memref.alloca() : memref<10x20xf32>
///   acc.yield %alloca : memref<10x20xf32>
/// } copy {
/// ^bb0(%original: memref<10x20xf32>, %privatized: memref<10x20xf32>):
///   // copy region contains a sequence of operations to copy the initial value
///   // of the firstprivate value to the newly created value.
///   memref.copy %original, %privatized : memref<10x20xf32> to memref<10x20xf32>
///   acc.terminator
/// } destroy {
/// ^bb0(%original: memref<10x20xf32>, %privatized: memref<10x20xf32>):
///   // destroy region is empty since alloca is automatically cleaned up
///   acc.terminator
/// }
///
/// // Example with bounds for array slicing:
/// acc.firstprivate.recipe @firstprivate_slice : memref<10x20xf32> init {
/// ^bb0(%original: memref<10x20xf32>, %bounds_inner: !acc.data_bounds_ty, %bounds_outer: !acc.data_bounds_ty):
///   // Extract bounds and create appropriately sized allocation
///   %extent_inner = acc.get_extent %bounds_inner : (!acc.data_bounds_ty) -> index
///   %extent_outer = acc.get_extent %bounds_outer : (!acc.data_bounds_ty) -> index
///   %slice_alloc = memref.alloca(%extent_outer, %extent_inner) : memref<?x?xf32>
///   // ... base pointer adjustment logic ...
///   acc.yield %result : memref<10x20xf32>
/// } copy {
/// ^bb0(%original: memref<10x20xf32>, %privatized: memref<10x20xf32>, %bounds_inner: !acc.data_bounds_ty, %bounds_outer: !acc.data_bounds_ty):
///   // Copy the slice portion from original to privatized
///   %lb_inner = acc.get_lowerbound %bounds_inner : (!acc.data_bounds_ty) -> index
///   %lb_outer = acc.get_lowerbound %bounds_outer : (!acc.data_bounds_ty) -> index
///   %extent_inner = acc.get_extent %bounds_inner : (!acc.data_bounds_ty) -> index
///   %extent_outer = acc.get_extent %bounds_outer : (!acc.data_bounds_ty) -> index
///   %subview = memref.subview %original[%lb_outer, %lb_inner][%extent_outer, %extent_inner][1, 1]
///     : memref<10x20xf32> to memref<?x?xf32, strided<[20, 1], offset: ?>>
///   // Copy subview to privatized...
///   acc.terminator
/// }
///
/// // The privatization symbol is then used in the corresponding operation.
/// acc.parallel firstprivate(@firstprivate_memref -> %a : memref<10x20xf32>) {
/// }
/// ```
#[mlir::op(
    "acc.firstprivate.recipe",
    format = "$sym_name `:` $type attr-dict-with-keyword `init` $initRegion `copy` $copyRegion (`destroy` $destroyRegion^)?",
    traits(
        AutomaticAllocationScope,
        IsIsolatedFromAbove
    ),
    ods(
        "sym_name" = C::Str,
        "type" = C::Type(None)
    )
)]
pub struct FirstprivateRecipeOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    #[region(name = "initRegion")]
    pub init_region: RegionId,
    #[region(name = "copyRegion")]
    pub copy_region: RegionId,
    #[region(name = "destroyRegion")]
    pub destroy_region: RegionId,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept firstprivate_recipe_accept_0 {
            input: r#"acc.firstprivate.recipe @memref_i32 : memref<i32> init {
^bb0(%arg0: memref<i32>):
  %0 = memref.alloca() : memref<i32>
  acc.yield %0 : memref<i32>
} copy {
^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
  %0 = memref.load %arg0[] : memref<i32>
  memref.store %0, %arg1[] : memref<i32>
  acc.terminator
}

func.func @test_acc_firstprivate(%arg0: memref<10xi32>, %arg1: memref<i32>, %cond: i1) {
  %c0_i32 = arith.constant 0 : i32
  %c1 = arith.constant 1 : index
  %c10 = arith.constant 10 : index

  %copyin = acc.copyin varPtr(%arg0 : memref<10xi32>) -> memref<10xi32>
  %firstprivate = acc.firstprivate varPtr(%arg1 : memref<i32>) recipe(@memref_i32) -> memref<i32>


  acc.parallel dataOperands(%copyin : memref<10xi32>) firstprivate(%firstprivate : memref<i32>) if(%cond) {
    %load = memref.load %firstprivate[] : memref<i32>
    %ub = arith.index_cast %load : i32 to index
    scf.for %i = %c1 to %ub step %c1 {
      memref.store %c0_i32, %copyin[%i] : memref<10xi32>
    }
    acc.yield
  }

  acc.copyout accPtr(%copyin : memref<10xi32>) to varPtr(%arg0 : memref<10xi32>)
  return
}
"#,
            custom: r#"module {
  acc.firstprivate.recipe @memref_i32 : memref<i32> init {
  ^bb0(%arg0: memref<i32>):
    %alloca = memref.alloca() : memref<i32>
    acc.yield %alloca : memref<i32>
  } copy {
  ^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
    %0 = memref.load %arg0[] : memref<i32>
    memref.store %0, %arg1[] : memref<i32>
    acc.terminator
  }
  func.func @test_acc_firstprivate(%arg0: memref<10xi32>, %arg1: memref<i32>, %arg2: i1) {
    %c0_i32 = arith.constant 0 : i32
    %c1 = arith.constant 1 : index
    %c10 = arith.constant 10 : index
    %0 = acc.copyin varPtr(%arg0 : memref<10xi32>) -> memref<10xi32>
    %1 = acc.firstprivate varPtr(%arg1 : memref<i32>) recipe(@memref_i32) -> memref<i32>
    acc.parallel dataOperands(%0 : memref<10xi32>) firstprivate(%1 : memref<i32>) if(%arg2) {
      %2 = memref.load %1[] : memref<i32>
      %3 = arith.index_cast %2 : i32 to index
      scf.for %arg3 = %c1 to %3 step %c1 {
        memref.store %c0_i32, %0[%arg3] : memref<10xi32>
      }
      acc.yield
    }
    acc.copyout accPtr(%0 : memref<10xi32>) to varPtr(%arg0 : memref<10xi32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.firstprivate.recipe"() <{sym_name = "memref_i32", type = memref<i32>}> ({
  ^bb0(%arg6: memref<i32>):
    %8 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "acc.yield"(%8) : (memref<i32>) -> ()
  }, {
  ^bb0(%arg4: memref<i32>, %arg5: memref<i32>):
    %7 = "memref.load"(%arg4) : (memref<i32>) -> i32
    "memref.store"(%7, %arg5) : (i32, memref<i32>) -> ()
    "acc.terminator"() : () -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<10xi32>, memref<i32>, i1) -> (), sym_name = "test_acc_firstprivate"}> ({
  ^bb0(%arg0: memref<10xi32>, %arg1: memref<i32>, %arg2: i1):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 10 : index}> : () -> index
    %3 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<10xi32>) -> memref<10xi32>
    %4 = "acc.firstprivate"(%arg1) <{dataClause = #acc<data_clause acc_firstprivate>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @memref_i32, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
    "acc.parallel"(%arg2, %4, %3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 1>}> ({
      %5 = "memref.load"(%4) : (memref<i32>) -> i32
      %6 = "arith.index_cast"(%5) : (i32) -> index
      "scf.for"(%1, %6, %1) ({
      ^bb0(%arg3: index):
        "memref.store"(%0, %3, %arg3) : (i32, memref<10xi32>, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : (i1, memref<i32>, memref<10xi32>) -> ()
    "acc.copyout"(%3, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<10xi32>, memref<10xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept firstprivate_recipe_accept_1 {
            input: r#"acc.firstprivate.recipe @firstprivatization_memref_i32 : memref<i32> init {
^bb0(%arg0: memref<i32>):
  %0 = memref.alloca() : memref<i32>
  acc.yield %0 : memref<i32>
} copy {
^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
  %0 = memref.load %arg0[] : memref<i32>
  memref.store %0, %arg1[] : memref<i32>
  acc.terminator
} destroy {
^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
  memref.dealloc %arg1 : memref<i32>  
  acc.terminator
}
acc.private.recipe @privatization_memref_i32 : memref<i32> init {
^bb0(%arg0: memref<i32>):
  %0 = memref.alloca() : memref<i32>
  acc.yield %0 : memref<i32>
}


func.func @firstpriv() {
  %c1336 = arith.constant 1336 : i32
  %alloc = memref.alloca() : memref<i32>
  memref.store %c1336, %alloc[] : memref<i32>
  %fp = acc.firstprivate varPtr(%alloc : memref<i32>) recipe(@firstprivatization_memref_i32) -> memref<i32> {implicit = true, name = "t"}
  acc.parallel firstprivate(%fp : memref<i32>) {
    %c1 = arith.constant 1 : i32
    %v = memref.load %fp[] : memref<i32>
    %add = arith.addi %v, %c1 : i32
    memref.store %add, %fp[] : memref<i32>
    acc.yield
  }
  return
}
"#,
            custom: r#"module {
  acc.firstprivate.recipe @firstprivatization_memref_i32 : memref<i32> init {
  ^bb0(%arg0: memref<i32>):
    %alloca = memref.alloca() : memref<i32>
    acc.yield %alloca : memref<i32>
  } copy {
  ^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
    %0 = memref.load %arg0[] : memref<i32>
    memref.store %0, %arg1[] : memref<i32>
    acc.terminator
  } destroy {
  ^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
    memref.dealloc %arg1 : memref<i32>
    acc.terminator
  }
  acc.private.recipe @privatization_memref_i32 : memref<i32> init {
  ^bb0(%arg0: memref<i32>):
    %alloca = memref.alloca() : memref<i32>
    acc.yield %alloca : memref<i32>
  }
  func.func @firstpriv() {
    %c1336_i32 = arith.constant 1336 : i32
    %alloca = memref.alloca() : memref<i32>
    memref.store %c1336_i32, %alloca[] : memref<i32>
    %0 = acc.firstprivate varPtr(%alloca : memref<i32>) recipe(@firstprivatization_memref_i32) -> memref<i32> {implicit = true, name = "t"}
    acc.parallel firstprivate(%0 : memref<i32>) {
      %c1_i32 = arith.constant 1 : i32
      %1 = memref.load %0[] : memref<i32>
      %2 = arith.addi %1, %c1_i32 : i32
      memref.store %2, %0[] : memref<i32>
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.firstprivate.recipe"() <{sym_name = "firstprivatization_memref_i32", type = memref<i32>}> ({
  ^bb0(%arg5: memref<i32>):
    %8 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "acc.yield"(%8) : (memref<i32>) -> ()
  }, {
  ^bb0(%arg3: memref<i32>, %arg4: memref<i32>):
    %7 = "memref.load"(%arg3) : (memref<i32>) -> i32
    "memref.store"(%7, %arg4) : (i32, memref<i32>) -> ()
    "acc.terminator"() : () -> ()
  }, {
  ^bb0(%arg1: memref<i32>, %arg2: memref<i32>):
    "memref.dealloc"(%arg2) : (memref<i32>) -> ()
    "acc.terminator"() : () -> ()
  }) : () -> ()
  "acc.private.recipe"() <{sym_name = "privatization_memref_i32", type = memref<i32>}> ({
  ^bb0(%arg0: memref<i32>):
    %6 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "acc.yield"(%6) : (memref<i32>) -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "firstpriv"}> ({
    %0 = "arith.constant"() <{value = 1336 : i32}> : () -> i32
    %1 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "memref.store"(%0, %1) : (i32, memref<i32>) -> ()
    %2 = "acc.firstprivate"(%1) <{dataClause = #acc<data_clause acc_firstprivate>, implicit = true, modifiers = #acc<data_clause_modifier none>, name = "t", operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @firstprivatization_memref_i32, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
    "acc.parallel"(%2) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0>}> ({
      %3 = "arith.constant"() <{value = 1 : i32}> : () -> i32
      %4 = "memref.load"(%2) : (memref<i32>) -> i32
      %5 = "arith.addi"(%4, %3) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "memref.store"(%5, %2) : (i32, memref<i32>) -> ()
      "acc.yield"() : () -> ()
    }) : (memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept firstprivate_recipe_accept_2 {
            input: r#"acc.firstprivate.recipe @firstprivatization_two_allocs : memref<i32> init {
^bb0(%arg0: memref<i32>):
  %c42 = arith.constant 42 : i32
  %0 = memref.alloca() {acc.var_name = #acc.var_name<"<acc.varname.placeholder>">} : memref<i32>
  memref.store %c42, %0[] : memref<i32>
  %1 = memref.alloca() {acc.var_name = #acc.var_name<"<acc.varname.placeholder>">} : memref<i32>
  %v = memref.load %0[] : memref<i32>
  memref.store %v, %1[] : memref<i32>
  acc.yield %1 : memref<i32>
} copy {
^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
  %0 = memref.load %arg0[] : memref<i32>
  memref.store %0, %arg1[] : memref<i32>
  acc.terminator
}


func.func @firstpriv_two_allocs() {
  %alloc = memref.alloca() : memref<i32>
  %fp = acc.firstprivate varPtr(%alloc : memref<i32>) recipe(@firstprivatization_two_allocs) -> memref<i32> {name = "t"}
  acc.parallel firstprivate(%fp : memref<i32>) {
    acc.yield
  }
  return
}


func.func @firstpriv_two_allocs_no_name() {
  %alloc = memref.alloca() : memref<i32>
  %fp = acc.firstprivate varPtr(%alloc : memref<i32>) recipe(@firstprivatization_two_allocs) -> memref<i32> {name = ""}
  acc.parallel firstprivate(%fp : memref<i32>) {
    acc.yield
  }
  return
}
"#,
            custom: r#"module {
  acc.firstprivate.recipe @firstprivatization_two_allocs : memref<i32> init {
  ^bb0(%arg0: memref<i32>):
    %c42_i32 = arith.constant 42 : i32
    %alloca = memref.alloca() {acc.var_name = #acc.var_name<"<acc.varname.placeholder>">} : memref<i32>
    memref.store %c42_i32, %alloca[] : memref<i32>
    %alloca_0 = memref.alloca() {acc.var_name = #acc.var_name<"<acc.varname.placeholder>">} : memref<i32>
    %0 = memref.load %alloca[] : memref<i32>
    memref.store %0, %alloca_0[] : memref<i32>
    acc.yield %alloca_0 : memref<i32>
  } copy {
  ^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
    %0 = memref.load %arg0[] : memref<i32>
    memref.store %0, %arg1[] : memref<i32>
    acc.terminator
  }
  func.func @firstpriv_two_allocs() {
    %alloca = memref.alloca() : memref<i32>
    %0 = acc.firstprivate varPtr(%alloca : memref<i32>) recipe(@firstprivatization_two_allocs) -> memref<i32> {name = "t"}
    acc.parallel firstprivate(%0 : memref<i32>) {
      acc.yield
    }
    return
  }
  func.func @firstpriv_two_allocs_no_name() {
    %alloca = memref.alloca() : memref<i32>
    %0 = acc.firstprivate varPtr(%alloca : memref<i32>) recipe(@firstprivatization_two_allocs) -> memref<i32> {name = ""}
    acc.parallel firstprivate(%0 : memref<i32>) {
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.firstprivate.recipe"() <{sym_name = "firstprivatization_two_allocs", type = memref<i32>}> ({
  ^bb0(%arg2: memref<i32>):
    %5 = "arith.constant"() <{value = 42 : i32}> : () -> i32
    %6 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> {acc.var_name = #acc.var_name<"<acc.varname.placeholder>">} : () -> memref<i32>
    "memref.store"(%5, %6) : (i32, memref<i32>) -> ()
    %7 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> {acc.var_name = #acc.var_name<"<acc.varname.placeholder>">} : () -> memref<i32>
    %8 = "memref.load"(%6) : (memref<i32>) -> i32
    "memref.store"(%8, %7) : (i32, memref<i32>) -> ()
    "acc.yield"(%7) : (memref<i32>) -> ()
  }, {
  ^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
    %4 = "memref.load"(%arg0) : (memref<i32>) -> i32
    "memref.store"(%4, %arg1) : (i32, memref<i32>) -> ()
    "acc.terminator"() : () -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "firstpriv_two_allocs"}> ({
    %2 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    %3 = "acc.firstprivate"(%2) <{dataClause = #acc<data_clause acc_firstprivate>, implicit = false, modifiers = #acc<data_clause_modifier none>, name = "t", operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @firstprivatization_two_allocs, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
    "acc.parallel"(%3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0>}> ({
      "acc.yield"() : () -> ()
    }) : (memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "firstpriv_two_allocs_no_name"}> ({
    %0 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    %1 = "acc.firstprivate"(%0) <{dataClause = #acc<data_clause acc_firstprivate>, implicit = false, modifiers = #acc<data_clause_modifier none>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @firstprivatization_two_allocs, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
    "acc.parallel"(%1) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0>}> ({
      "acc.yield"() : () -> ()
    }) : (memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::SymbolOpInterface<'a> for FirstprivateRecipeOp<'a> {}
