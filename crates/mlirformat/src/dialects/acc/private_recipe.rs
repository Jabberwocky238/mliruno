#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.private.recipe`: privatization recipe
///
/// Declares an OpenACC privatization recipe. The operation requires one
/// mandatory and one optional region.
///
///   1. The initializer region specifies how to allocate and initialize a new
///      private value. For example in Fortran, a derived-type might have a
///      default initialization. The region has an argument that contains the
///      original value that needs to be privatized, followed by bounds arguments
///      (if any) in order from innermost to outermost dimension. The region
///      must yield the privatized copy.
///   2. The destroy region specifies how to destruct the value when it reaches
///      its end of life. It takes the original value, the privatized value, and
///      bounds arguments (if any) in the same order as the init region.
///
/// A single privatization recipe can be used for multiple operand if they have
/// the same type and do not require a specific default initialization.
///
/// Example:
///
/// ```mlir
/// acc.private.recipe @privatization_memref : memref<10x20xf32> init {
/// ^bb0(%original: memref<10x20xf32>):
///   // init region contains a sequence of operations to create and
///   // initialize the copy. It yields the privatized copy.
///   %alloca = memref.alloca() : memref<10x20xf32>
///   acc.yield %alloca : memref<10x20xf32>
/// } destroy {
/// ^bb0(%original: memref<10x20xf32>, %privatized: memref<10x20xf32>):
///   // destroy region is empty since alloca is automatically cleaned up
///   acc.terminator
/// }
///
/// // Example with bounds for array slicing:
/// acc.private.recipe @privatization_slice : memref<10x20xf32> init {
/// ^bb0(%original: memref<10x20xf32>, %bounds_inner: !acc.data_bounds_ty, %bounds_outer: !acc.data_bounds_ty):
///   // Extract bounds and create appropriately sized allocation
///   %extent_inner = acc.get_extent %bounds_inner : (!acc.data_bounds_ty) -> index
///   %extent_outer = acc.get_extent %bounds_outer : (!acc.data_bounds_ty) -> index
///   %slice_alloc = memref.alloca(%extent_outer, %extent_inner) : memref<?x?xf32>
///   // ... base pointer adjustment logic ...
///   acc.yield %result : memref<10x20xf32>
/// } destroy {
/// ^bb0(%original: memref<10x20xf32>, %privatized: memref<10x20xf32>, %bounds_inner: !acc.data_bounds_ty, %bounds_outer: !acc.data_bounds_ty):
///   // Cleanup is automatic for alloca-based allocations
///   acc.terminator
/// }
///
/// // The privatization symbol is then used in the corresponding operation.
/// acc.parallel private(@privatization_memref -> %a : memref<10x20xf32>) {
/// }
/// ```
#[mlir::op(
    "acc.private.recipe",
    format = "$sym_name `:` $type attr-dict-with-keyword `init` $initRegion (`destroy` $destroyRegion^)?",
    traits(
        AutomaticAllocationScope,
        IsIsolatedFromAbove
    ),
    ods(
        "sym_name" = C::Str,
        "type" = C::Type(None)
    )
)]
pub struct PrivateRecipeOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    #[region(name = "initRegion")]
    pub init_region: RegionId,
    #[region(name = "destroyRegion")]
    pub destroy_region: RegionId,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept private_recipe_accept_0 {
            input: r#"acc.private.recipe @privatization_memref_i32 : memref<i32> init {
^bb0(%arg0: memref<i32>):
  %alloca = memref.alloca() : memref<i32>
  acc.yield %alloca : memref<i32>
}
"#,
            custom: r#"module {
  acc.private.recipe @privatization_memref_i32 : memref<i32> init {
  ^bb0(%arg0: memref<i32>):
    %alloca = memref.alloca() : memref<i32>
    acc.yield %alloca : memref<i32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.private.recipe"() <{sym_name = "privatization_memref_i32", type = memref<i32>}> ({
  ^bb0(%arg0: memref<i32>):
    %0 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "acc.yield"(%0) : (memref<i32>) -> ()
  }, {
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept private_recipe_accept_1 {
            input: r#"acc.private.recipe @privatization_i32 : !llvm.ptr init {
^bb0(%arg0: !llvm.ptr):
  %c1 = arith.constant 1 : i32
  %c0 = arith.constant 0 : i32
  %0 = llvm.alloca %c1 x i32 : (i32) -> !llvm.ptr
  llvm.store %c0, %0 : i32, !llvm.ptr
  acc.yield %0 : !llvm.ptr
}
"#,
            custom: r#"module {
  acc.private.recipe @privatization_i32 : !llvm.ptr init {
  ^bb0(%arg0: !llvm.ptr):
    %c1_i32 = arith.constant 1 : i32
    %c0_i32 = arith.constant 0 : i32
    %0 = llvm.alloca %c1_i32 x i32 : (i32) -> !llvm.ptr
    llvm.store %c0_i32, %0 : i32, !llvm.ptr
    acc.yield %0 : !llvm.ptr
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.private.recipe"() <{sym_name = "privatization_i32", type = !llvm.ptr}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %2 = "llvm.alloca"(%0) <{elem_type = i32}> : (i32) -> !llvm.ptr
    "llvm.store"(%1, %2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "acc.yield"(%2) : (!llvm.ptr) -> ()
  }, {
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept private_recipe_accept_2 {
            input: r#"func.func private @destroy_struct(!llvm.struct<(i32, i32)>) -> ()

acc.private.recipe @privatization_struct_i32_i64 : !llvm.struct<(i32, i32)> init {
^bb0(%arg0 : !llvm.struct<(i32, i32)>):
  %c1 = arith.constant 1 : i32
  %0 = llvm.mlir.undef : !llvm.struct<(i32, i32)>
  %1 = llvm.insertvalue %c1, %0[0] : !llvm.struct<(i32, i32)>
  %2 = llvm.insertvalue %c1, %1[1] : !llvm.struct<(i32, i32)>
  acc.yield %2 : !llvm.struct<(i32, i32)>
} destroy {
^bb0(%arg0: !llvm.struct<(i32, i32)>):
  func.call @destroy_struct(%arg0) : (!llvm.struct<(i32, i32)>) -> ()
  acc.terminator
}
"#,
            custom: r#"module {
  func.func private @destroy_struct(!llvm.struct<(i32, i32)>)
  acc.private.recipe @privatization_struct_i32_i64 : !llvm.struct<(i32, i32)> init {
  ^bb0(%arg0: !llvm.struct<(i32, i32)>):
    %c1_i32 = arith.constant 1 : i32
    %0 = llvm.mlir.undef : !llvm.struct<(i32, i32)>
    %1 = llvm.insertvalue %c1_i32, %0[0] : !llvm.struct<(i32, i32)> 
    %2 = llvm.insertvalue %c1_i32, %1[1] : !llvm.struct<(i32, i32)> 
    acc.yield %2 : !llvm.struct<(i32, i32)>
  } destroy {
  ^bb0(%arg0: !llvm.struct<(i32, i32)>):
    func.call @destroy_struct(%arg0) : (!llvm.struct<(i32, i32)>) -> ()
    acc.terminator
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.struct<(i32, i32)>) -> (), sym_name = "destroy_struct", sym_visibility = "private"}> ({
  }) : () -> ()
  "acc.private.recipe"() <{sym_name = "privatization_struct_i32_i64", type = !llvm.struct<(i32, i32)>}> ({
  ^bb0(%arg1: !llvm.struct<(i32, i32)>):
    %0 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "llvm.mlir.undef"() : () -> !llvm.struct<(i32, i32)>
    %2 = "llvm.insertvalue"(%1, %0) <{position = array<i64: 0>}> : (!llvm.struct<(i32, i32)>, i32) -> !llvm.struct<(i32, i32)>
    %3 = "llvm.insertvalue"(%2, %0) <{position = array<i64: 1>}> : (!llvm.struct<(i32, i32)>, i32) -> !llvm.struct<(i32, i32)>
    "acc.yield"(%3) : (!llvm.struct<(i32, i32)>) -> ()
  }, {
  ^bb0(%arg0: !llvm.struct<(i32, i32)>):
    "func.call"(%arg0) <{callee = @destroy_struct}> : (!llvm.struct<(i32, i32)>) -> ()
    "acc.terminator"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::SymbolOpInterface<'a> for PrivateRecipeOp<'a> {}
