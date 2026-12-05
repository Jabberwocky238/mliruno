//! The `memref` dialect, as upstream's `MemRefOps.td` define it.

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use crate::Attribute;
use crate::op::Op;
use crate::op::Parse;
use crate::op::Print;
use crate::Type;
use crate::mlir;
use crate::parse::Parser;
use crate::parse::R;
use crate::print::Printer;
use crate::Sep;
use crate::RegionId;
use crate::ValueId;
use alloc::vec::Vec;
use core::fmt;
use core::fmt::Write;
use mlirformat::BlockId;
use mlirformat::Str;

mod _syntax;
mod _verify;
pub use _syntax::*;
mod _types;
pub use _types::*;
mod alloca;
pub use alloca::*;
mod alloca_scope;
pub use alloca_scope::*;
mod alloca_scope_return;
pub use alloca_scope_return::*;
mod assume_alignment;
pub use assume_alignment::*;
mod atomic_rmw;
pub use atomic_rmw::*;
mod atomic_yield;
pub use atomic_yield::*;
mod cast;
pub use cast::*;
mod collapse_shape;
pub use collapse_shape::*;
mod copy;
pub use copy::*;
mod dealloc;
pub use dealloc::*;
mod dim;
pub use dim::*;
mod distinct_objects;
pub use distinct_objects::*;
mod dma_start;
pub use dma_start::*;
mod dma_wait;
pub use dma_wait::*;
mod expand_shape;
pub use expand_shape::*;
mod extract_aligned_pointer_as_index;
pub use extract_aligned_pointer_as_index::*;
mod extract_strided_metadata;
pub use extract_strided_metadata::*;
mod generic_atomic_rmw;
pub use generic_atomic_rmw::*;
mod get_global;
pub use get_global::*;
mod global;
pub use global::*;
mod load;
pub use load::*;
mod memory_space_cast;
pub use memory_space_cast::*;
mod op_alloc;
pub use op_alloc::*;
mod op_rank;
pub use op_rank::*;
mod prefetch;
pub use prefetch::*;
mod realloc;
pub use realloc::*;
mod reinterpret_cast;
pub use reinterpret_cast::*;
mod reshape;
pub use reshape::*;
mod store;
pub use store::*;
mod subview;
pub use subview::*;
mod transpose;
pub use transpose::*;
mod view;
pub use view::*;

/// The `memref` dialect.
#[mlir::dialect(
    "memref",
    ops = [
        AssumeAlignmentOp<'a>,
        AtomicRMWOp<'a>,
        AtomicYieldOp<'a>,
        CopyOp<'a>,
        DistinctObjectsOp<'a>,
        crate::dialects::memref::GenericAtomicRMWOp<'a>,
        LoadOp<'a>,
        AllocOp<'a>,
        AllocaOp<'a>,
        crate::dialects::memref::AllocaScopeOp<'a>,
        AllocaScopeReturnOp<'a>,
        CastOp<'a>,
        CollapseShapeOp<'a>,
        DeallocOp<'a>,
        DimOp<'a>,
        crate::dialects::memref::DmaStartOp<'a>,
        DmaWaitOp<'a>,
        ExpandShapeOp<'a>,
        ExtractAlignedPointerAsIndexOp<'a>,
        ExtractStridedMetadataOp<'a>,
        GetGlobalOp<'a>,
        GlobalOp<'a>,
        MemorySpaceCastOp<'a>,
        crate::dialects::memref::PrefetchOp<'a>,
        RankOp<'a>,
        ReallocOp<'a>,
        ReinterpretCastOp<'a>,
        ReshapeOp<'a>,
        StoreOp<'a>,
        crate::dialects::memref::TransposeOp<'a>,
        ViewOp<'a>,
        SubViewOp<'a>
    ],
    interfaces = [
        ConditionallySpeculatable(
            DimOp
        ),
        CastOpInterface(
            CastOp,
            MemorySpaceCastOp
        ),
        ViewLikeOpInterface(
            AssumeAlignmentOp,
            CastOp,
            CollapseShapeOp,
            ExpandShapeOp,
            MemorySpaceCastOp,
            ReinterpretCastOp,
            ReshapeOp,
            SubViewOp,
            ViewOp
        ),
        OffsetSizeAndStrideOpInterface(
            ReinterpretCastOp,
            SubViewOp
        ),
        RegionBranchOpInterface(
            AllocaScopeOp
        ),
        RegionBranchTerminatorOpInterface(
            AllocaScopeReturnOp
        ),
        SymbolOpInterface(
            GlobalOp
        )
    ]
)]
pub enum MemrefDialect<'a> {}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept memref_combined_0 {
            input: r#"memref.global @global_for_private_unused : memref<f32> = dense<0.0>

acc.private.recipe @private_recipe_unused : memref<f32> init {
^bb0(%arg0: memref<f32>):
  %0 = memref.alloc() : memref<f32>
  %global_addr = memref.get_global @global_for_private_unused : memref<f32>
  %global_val = memref.load %global_addr[] : memref<f32>
  memref.store %global_val, %0[] : memref<f32>
  acc.yield %0 : memref<f32>
} destroy {
^bb0(%arg0: memref<f32>):
  memref.dealloc %arg0 : memref<f32>
  acc.terminator
}

func.func @test_private_recipe_not_referenced() {
  %var = memref.alloc() : memref<f32>
  acc.parallel {
    %load = memref.load %var[] : memref<f32>
    acc.yield
  }
  memref.dealloc %var : memref<f32>
  return
}
"#,
            custom: r#"module {
  memref.global @global_for_private_unused : memref<f32> = dense<0.000000e+00>
  acc.private.recipe @private_recipe_unused : memref<f32> init {
  ^bb0(%arg0: memref<f32>):
    %alloc = memref.alloc() : memref<f32>
    %0 = memref.get_global @global_for_private_unused : memref<f32>
    %1 = memref.load %0[] : memref<f32>
    memref.store %1, %alloc[] : memref<f32>
    acc.yield %alloc : memref<f32>
  } destroy {
  ^bb0(%arg0: memref<f32>):
    memref.dealloc %arg0 : memref<f32>
    acc.terminator
  }
  func.func @test_private_recipe_not_referenced() {
    %alloc = memref.alloc() : memref<f32>
    acc.parallel {
      %0 = memref.load %alloc[] : memref<f32>
      acc.yield
    }
    memref.dealloc %alloc : memref<f32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "memref.global"() <{initial_value = dense<0.000000e+00> : tensor<f32>, sym_name = "global_for_private_unused", type = memref<f32>}> : () -> ()
  "acc.private.recipe"() <{sym_name = "private_recipe_unused", type = memref<f32>}> ({
  ^bb0(%arg1: memref<f32>):
    %2 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<f32>
    %3 = "memref.get_global"() <{name = @global_for_private_unused}> : () -> memref<f32>
    %4 = "memref.load"(%3) : (memref<f32>) -> f32
    "memref.store"(%4, %2) : (f32, memref<f32>) -> ()
    "acc.yield"(%2) : (memref<f32>) -> ()
  }, {
  ^bb0(%arg0: memref<f32>):
    "memref.dealloc"(%arg0) : (memref<f32>) -> ()
    "acc.terminator"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_private_recipe_not_referenced"}> ({
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<f32>
    "acc.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %1 = "memref.load"(%0) : (memref<f32>) -> f32
      "acc.yield"() : () -> ()
    }) : () -> ()
    "memref.dealloc"(%0) : (memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept memref_combined_1 {
            input: r#"memref.global @global_for_private : memref<f32> = dense<0.0>

acc.private.recipe @private_recipe_with_global : memref<f32> init {
^bb0(%arg0: memref<f32>):
  %0 = memref.alloc() : memref<f32>
  %global_addr = memref.get_global @global_for_private : memref<f32>
  %global_val = memref.load %global_addr[] : memref<f32>
  memref.store %global_val, %0[] : memref<f32>
  acc.yield %0 : memref<f32>
} destroy {
^bb0(%arg0: memref<f32>):
  memref.dealloc %arg0 : memref<f32>
  acc.terminator
}

func.func @test_private_recipe_referenced() {
  %var = memref.alloc() : memref<f32>
  %priv = acc.private varPtr(%var : memref<f32>) recipe(@private_recipe_with_global) -> memref<f32>
  acc.parallel private(%priv : memref<f32>) {
    %load = memref.load %var[] : memref<f32>
    acc.yield
  }
  memref.dealloc %var : memref<f32>
  return
}
"#,
            custom: r#"module {
  memref.global @global_for_private : memref<f32> = dense<0.000000e+00>
  acc.private.recipe @private_recipe_with_global : memref<f32> init {
  ^bb0(%arg0: memref<f32>):
    %alloc = memref.alloc() : memref<f32>
    %0 = memref.get_global @global_for_private : memref<f32>
    %1 = memref.load %0[] : memref<f32>
    memref.store %1, %alloc[] : memref<f32>
    acc.yield %alloc : memref<f32>
  } destroy {
  ^bb0(%arg0: memref<f32>):
    memref.dealloc %arg0 : memref<f32>
    acc.terminator
  }
  func.func @test_private_recipe_referenced() {
    %alloc = memref.alloc() : memref<f32>
    %0 = acc.private varPtr(%alloc : memref<f32>) recipe(@private_recipe_with_global) -> memref<f32>
    acc.parallel private(%0 : memref<f32>) {
      %1 = memref.load %alloc[] : memref<f32>
      acc.yield
    }
    memref.dealloc %alloc : memref<f32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "memref.global"() <{initial_value = dense<0.000000e+00> : tensor<f32>, sym_name = "global_for_private", type = memref<f32>}> : () -> ()
  "acc.private.recipe"() <{sym_name = "private_recipe_with_global", type = memref<f32>}> ({
  ^bb0(%arg1: memref<f32>):
    %3 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<f32>
    %4 = "memref.get_global"() <{name = @global_for_private}> : () -> memref<f32>
    %5 = "memref.load"(%4) : (memref<f32>) -> f32
    "memref.store"(%5, %3) : (f32, memref<f32>) -> ()
    "acc.yield"(%3) : (memref<f32>) -> ()
  }, {
  ^bb0(%arg0: memref<f32>):
    "memref.dealloc"(%arg0) : (memref<f32>) -> ()
    "acc.terminator"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_private_recipe_referenced"}> ({
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<f32>
    %1 = "acc.private"(%0) <{dataClause = #acc<data_clause acc_private>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @private_recipe_with_global, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.parallel"(%1) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0>}> ({
      %2 = "memref.load"(%0) : (memref<f32>) -> f32
      "acc.yield"() : () -> ()
    }) : (memref<f32>) -> ()
    "memref.dealloc"(%0) : (memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept memref_combined_2 {
            input: r#"func.func private @test_users_in_different_blocks_linalig_generic(%arg0: memref<1x20x20xf32, 1>) -> (memref<1x32x32xf32, 1>) {
  %cst = arith.constant 0.000000e+00 : f32
  %c0 = arith.constant 0 : index
  %alloc = memref.alloc() {alignment = 64 : i64} : memref<1x32x32xf32, 1>
  %subview = memref.subview %alloc[0, 0, 0] [1, 20, 20] [1, 1, 1] : memref<1x32x32xf32, 1> to memref<1x20x20xf32, strided<[1024, 32, 1]>, 1>
  memref.copy %arg0, %subview : memref<1x20x20xf32, 1> to memref<1x20x20xf32, strided<[1024, 32, 1]>, 1>
  %alloc_0 = memref.alloc() {alignment = 64 : i64} : memref<1x32x32x1xf32, 1>
  %alloc_1 = memref.alloc() {alignment = 64 : i64} : memref<1x8x32x1x4xf32, 1>
  linalg.generic {indexing_maps = [affine_map<(d0, d1, d2, d3, d4) -> (d0, d1, d2, d3, d4)>], iterator_types = ["parallel", "parallel", "parallel", "parallel", "parallel"]} outs(%alloc_1 : memref<1x8x32x1x4xf32, 1>) {
  ^bb0(%out: f32):
    %0 = linalg.index 0 : index
    %8 = memref.load %alloc_0[%0, %0, %0, %c0] : memref<1x32x32x1xf32, 1>
    linalg.yield %8 : f32
  }
  %collapse_shape = memref.collapse_shape %alloc_1 [[0, 1], [2], [3], [4]] : memref<1x8x32x1x4xf32, 1> into memref<8x32x1x4xf32, 1>
  memref.dealloc %alloc_0 : memref<1x32x32x1xf32, 1>
  memref.dealloc %alloc_1 : memref<1x8x32x1x4xf32, 1>
  return %alloc : memref<1x32x32xf32, 1>
}
"#,
            custom: r#"#map = affine_map<(d0, d1, d2, d3, d4) -> (d0, d1, d2, d3, d4)>
module {
  func.func private @test_users_in_different_blocks_linalig_generic(%arg0: memref<1x20x20xf32, 1>) -> memref<1x32x32xf32, 1> {
    %cst = arith.constant 0.000000e+00 : f32
    %c0 = arith.constant 0 : index
    %alloc = memref.alloc() {alignment = 64 : i64} : memref<1x32x32xf32, 1>
    %subview = memref.subview %alloc[0, 0, 0] [1, 20, 20] [1, 1, 1] : memref<1x32x32xf32, 1> to memref<1x20x20xf32, strided<[1024, 32, 1]>, 1>
    memref.copy %arg0, %subview : memref<1x20x20xf32, 1> to memref<1x20x20xf32, strided<[1024, 32, 1]>, 1>
    %alloc_0 = memref.alloc() {alignment = 64 : i64} : memref<1x32x32x1xf32, 1>
    %alloc_1 = memref.alloc() {alignment = 64 : i64} : memref<1x8x32x1x4xf32, 1>
    linalg.generic {indexing_maps = [#map], iterator_types = ["parallel", "parallel", "parallel", "parallel", "parallel"]} outs(%alloc_1 : memref<1x8x32x1x4xf32, 1>) {
    ^bb0(%out: f32):
      %0 = linalg.index 0 : index
      %1 = memref.load %alloc_0[%0, %0, %0, %c0] : memref<1x32x32x1xf32, 1>
      linalg.yield %1 : f32
    }
    %collapse_shape = memref.collapse_shape %alloc_1 [[0, 1], [2], [3], [4]] : memref<1x8x32x1x4xf32, 1> into memref<8x32x1x4xf32, 1>
    memref.dealloc %alloc_0 : memref<1x32x32x1xf32, 1>
    memref.dealloc %alloc_1 : memref<1x8x32x1x4xf32, 1>
    return %alloc : memref<1x32x32xf32, 1>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4) -> (d0, d1, d2, d3, d4)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<1x20x20xf32, 1>) -> memref<1x32x32xf32, 1>, sym_name = "test_users_in_different_blocks_linalig_generic", sym_visibility = "private"}> ({
  ^bb0(%arg0: memref<1x20x20xf32, 1>):
    %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "memref.alloc"() <{alignment = 64 : i64, operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1x32x32xf32, 1>
    %3 = "memref.subview"(%2) <{operandSegmentSizes = array<i32: 1, 0, 0, 0>, static_offsets = array<i64: 0, 0, 0>, static_sizes = array<i64: 1, 20, 20>, static_strides = array<i64: 1, 1, 1>}> : (memref<1x32x32xf32, 1>) -> memref<1x20x20xf32, strided<[1024, 32, 1]>, 1>
    "memref.copy"(%arg0, %3) : (memref<1x20x20xf32, 1>, memref<1x20x20xf32, strided<[1024, 32, 1]>, 1>) -> ()
    %4 = "memref.alloc"() <{alignment = 64 : i64, operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1x32x32x1xf32, 1>
    %5 = "memref.alloc"() <{alignment = 64 : i64, operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1x8x32x1x4xf32, 1>
    "linalg.generic"(%5) <{indexing_maps = [#map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 0, 1>}> ({
    ^bb0(%arg1: f32):
      %7 = "linalg.index"() <{dim = 0 : i64}> : () -> index
      %8 = "memref.load"(%4, %7, %7, %7, %1) : (memref<1x32x32x1xf32, 1>, index, index, index, index) -> f32
      "linalg.yield"(%8) : (f32) -> ()
    }) : (memref<1x8x32x1x4xf32, 1>) -> ()
    %6 = "memref.collapse_shape"(%5) <{reassociation = [[0, 1], [2], [3], [4]]}> : (memref<1x8x32x1x4xf32, 1>) -> memref<8x32x1x4xf32, 1>
    "memref.dealloc"(%4) : (memref<1x32x32x1xf32, 1>) -> ()
    "memref.dealloc"(%5) : (memref<1x8x32x1x4xf32, 1>) -> ()
    "func.return"(%2) : (memref<1x32x32xf32, 1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept memref_dialect_cover_0 {
            input: r#"func.func @alloc() {
^bb0:
  // Test simple alloc.
  %0 = memref.alloc() : memref<1024x64xf32, affine_map<(d0, d1) -> (d0, d1)>, 1>

  %c0 = "arith.constant"() {value = 0: index} : () -> index
  %c1 = "arith.constant"() {value = 1: index} : () -> index

  // Test alloc with dynamic dimensions.
  %1 = memref.alloc(%c0, %c1) : memref<?x?xf32, affine_map<(d0, d1) -> (d0, d1)>, 1>

  // Test alloc with no dynamic dimensions and one symbol.
  %2 = memref.alloc()[%c0] : memref<2x4xf32, affine_map<(d0, d1)[s0] -> ((d0 + s0), d1)>, 1>

  // Test alloc with dynamic dimensions and one symbol.
  %3 = memref.alloc(%c1)[%c0] : memref<2x?xf32, affine_map<(d0, d1)[s0] -> (d0 + s0, d1)>, 1>

  // Alloc with no mappings.
  // b/116054838 Parser crash while parsing ill-formed AllocOp
  %4 = memref.alloc() : memref<2 x i32>

  return
}

func.func @alloca() {
^bb0:
  // Test simple alloc.
  %0 = memref.alloca() : memref<1024x64xf32, affine_map<(d0, d1) -> (d0, d1)>, 1>

  %c0 = "arith.constant"() {value = 0: index} : () -> index
  %c1 = "arith.constant"() {value = 1: index} : () -> index

  // Test alloca with dynamic dimensions.
  %1 = memref.alloca(%c0, %c1) : memref<?x?xf32, affine_map<(d0, d1) -> (d0, d1)>, 1>

  // Test alloca with no dynamic dimensions and one symbol.
  %2 = memref.alloca()[%c0] : memref<2x4xf32, affine_map<(d0, d1)[s0] -> ((d0 + s0), d1)>, 1>

  // Test alloca with dynamic dimensions and one symbol.
  %3 = memref.alloca(%c1)[%c0] : memref<2x?xf32, affine_map<(d0, d1)[s0] -> (d0 + s0, d1)>, 1>

  // Alloca with no mappings, but with alignment.
  %4 = memref.alloca() {alignment = 64} : memref<2 x i32>

  return
}

func.func @dealloc() {
^bb0:
  %0 = memref.alloc() : memref<1024x64xf32, affine_map<(d0, d1) -> (d0, d1)>, 0>

  memref.dealloc %0 : memref<1024x64xf32, affine_map<(d0, d1) -> (d0, d1)>, 0>
  return
}

func.func @load_store() {
^bb0:
  %0 = memref.alloc() : memref<1024x64xf32, affine_map<(d0, d1) -> (d0, d1)>, 1>

  %1 = arith.constant 0 : index
  %2 = arith.constant 1 : index

  %3 = memref.load %0[%1, %2] : memref<1024x64xf32, affine_map<(d0, d1) -> (d0, d1)>, 1>

  memref.store %3, %0[%1, %2] : memref<1024x64xf32, affine_map<(d0, d1) -> (d0, d1)>, 1>

  return
}

func.func @dma_ops() {
  %c0 = arith.constant 0 : index
  %stride = arith.constant 32 : index
  %elt_per_stride = arith.constant 16 : index

  %A = memref.alloc() : memref<256 x f32, affine_map<(d0) -> (d0)>, 0>
  %Ah = memref.alloc() : memref<256 x f32, affine_map<(d0) -> (d0)>, 1>
  %tag = memref.alloc() : memref<1 x f32>

  %num_elements = arith.constant 256 : index

  memref.dma_start %A[%c0], %Ah[%c0], %num_elements, %tag[%c0] : memref<256 x f32>, memref<256 x f32, 1>, memref<1 x f32>
  memref.dma_wait %tag[%c0], %num_elements : memref<1 x f32>

  // DMA with strides
  memref.dma_start %A[%c0], %Ah[%c0], %num_elements, %tag[%c0], %stride, %elt_per_stride : memref<256 x f32>, memref<256 x f32, 1>, memref<1 x f32>
  memref.dma_wait %tag[%c0], %num_elements : memref<1 x f32>

  return
}

func.func @memref_reinterpret_cast(%in: memref<?xf32>)
    -> memref<10x?xf32, strided<[?, 1], offset: ?>> {
  %c0 = arith.constant 0 : index
  %c10 = arith.constant 10 : index
  %out = memref.reinterpret_cast %in to
           offset: [%c0], sizes: [10, %c10], strides: [%c10, 1]
           : memref<?xf32> to memref<10x?xf32, strided<[?, 1], offset: ?>>
  return %out : memref<10x?xf32, strided<[?, 1], offset: ?>>
}

func.func @memref_reinterpret_cast_static_to_dynamic_sizes(%in: memref<?xf32>)
    -> memref<10x?xf32, strided<[?, 1], offset: ?>> {
  %out = memref.reinterpret_cast %in to
           offset: [1], sizes: [10, 10], strides: [1, 1]
           : memref<?xf32> to memref<10x?xf32, strided<[?, 1], offset: ?>>
  return %out : memref<10x?xf32, strided<[?, 1], offset: ?>>
}

func.func @memref_reinterpret_cast_dynamic_offset(%in: memref<?xf32>, %offset: index)
    -> memref<10x?xf32, strided<[?, 1], offset: ?>> {
  %out = memref.reinterpret_cast %in to
           offset: [%offset], sizes: [10, 10], strides: [1, 1]
           : memref<?xf32> to memref<10x?xf32, strided<[?, 1], offset: ?>>
  return %out : memref<10x?xf32, strided<[?, 1], offset: ?>>
}

func.func @memref_reshape(%unranked: memref<*xf32>, %shape1: memref<1xi32>,
         %shape2: memref<2xi32>, %shape3: memref<?xi32>) -> memref<*xf32> {
  %dyn_vec = memref.reshape %unranked(%shape1)
               : (memref<*xf32>, memref<1xi32>) -> memref<?xf32>
  %dyn_mat = memref.reshape %dyn_vec(%shape2)
               : (memref<?xf32>, memref<2xi32>) -> memref<?x?xf32>
  %new_unranked = memref.reshape %dyn_mat(%shape3)
               : (memref<?x?xf32>, memref<?xi32>) -> memref<*xf32>
  return %new_unranked : memref<*xf32>
}

memref.global @memref0 : memref<2xf32>

memref.global constant @memref1 : memref<2xf32> = dense<[0.0, 1.0]>

memref.global @memref2 : memref<2xf32>  = uninitialized

memref.global "private" @memref3 : memref<2xf32>  = uninitialized

memref.global "private" constant @memref4 : memref<2xf32>  = uninitialized

"memref.global"() <{constant, initial_value = dense<1.000000e+00> : tensor<1xf16>, sym_name = "memref5", sym_visibility = "private", type = memref<1xf16, 42 : i32>}> : () -> ()

func.func @read_global_memref() {
  %0 = memref.get_global @memref0 : memref<2xf32>
  return
}

func.func @memref_copy() {
  %0 = memref.alloc() : memref<2xf32>
  %1 = memref.cast %0 : memref<2xf32> to memref<*xf32>
  %2 = memref.alloc() : memref<2xf32>
  %3 = memref.cast %0 : memref<2xf32> to memref<*xf32>
  memref.copy %1, %3 : memref<*xf32> to memref<*xf32>
  return
}

func.func @memref_dealloc() {
  %0 = memref.alloc() : memref<2xf32>
  %1 = memref.cast %0 : memref<2xf32> to memref<*xf32>
  memref.dealloc %1 : memref<*xf32>
  return
}


func.func @memref_alloca_scope() {
  memref.alloca_scope {
    memref.alloca_scope.return
  }
  return
}

func.func @memref_cast(%arg0: memref<4xf32>, %arg1 : memref<?xf32>, %arg2 : memref<64x16x4xf32, strided<[64, 4, 1], offset: 0>>, %arg3 : memref<4x1x8xf32, strided<[32, 16, 1]>>, %arg4 : memref<4x?x8xf32, strided<[32, 8, 1]>>) {
  %0 = memref.cast %arg0 : memref<4xf32> to memref<?xf32>

  %1 = memref.cast %arg1 : memref<?xf32> to memref<4xf32>

  %2 = memref.cast %arg2 : memref<64x16x4xf32, strided<[64, 4, 1], offset: 0>> to memref<64x16x4xf32, strided<[?, ?, ?], offset: ?>>

  %3 = memref.cast %2 : memref<64x16x4xf32, strided<[?, ?, ?], offset: ?>> to memref<64x16x4xf32, strided<[64, 4, 1], offset: 0>>

  %4 = memref.cast %1 : memref<4xf32> to memref<*xf32>

  %5 = memref.cast %4 : memref<*xf32> to memref<4xf32>

  %6 = memref.cast %arg3 : memref<4x1x8xf32, strided<[32, 16, 1]>> to memref<4x?x8xf32, strided<[32, 8, 1]>>

  %7 = memref.cast %arg4 : memref<4x?x8xf32, strided<[32, 8, 1]>> to memref<4x1x8xf32, strided<[32, 16, 1]>>

  %8 = memref.cast %4 : memref<*xf32> to memref<*xf32>
  return
}

// Check that unranked memrefs with non-default memory space roundtrip
// properly.
func.func private @unranked_memref_roundtrip(memref<*xf32, 4>)

func.func @load_store_prefetch(memref<4x4xi32>, index) {
^bb0(%0: memref<4x4xi32>, %1: index):
  %2 = "memref.load"(%0, %1, %1) : (memref<4x4xi32>, index, index)->i32

  %3 = memref.load %0[%1, %1] : memref<4x4xi32>

  memref.prefetch %0[%1, %1], write, locality<1>, data : memref<4x4xi32>

  memref.prefetch %0[%1, %1], read, locality<3>, instr : memref<4x4xi32>

  return
}

// Test with zero-dimensional operands using no index in load/store.
func.func @zero_dim_no_idx(%arg0 : memref<i32>, %arg1 : memref<i32>, %arg2 : memref<i32>) {
  %0 = memref.load %arg0[] : memref<i32>
  memref.store %0, %arg1[] : memref<i32>
  return
}


func.func @load_store_alignment(%memref: memref<4xi32>) {
  %c0 = arith.constant 0 : index
  %val = memref.load %memref[%c0] { alignment = 16 } : memref<4xi32>
  memref.store %val, %memref[%c0] { alignment = 16 } : memref<4xi32>
  return
}

func.func @load_invariant(%memref: memref<4xi32>) {
  %c0 = arith.constant 0 : index
  %val = memref.load %memref[%c0] { invariant = true } : memref<4xi32>
  return
}

func.func @memref_view(%arg0 : index, %arg1 : index, %arg2 : index) {
  %0 = memref.alloc() : memref<2048xi8>
  // Test two dynamic sizes and dynamic offset.
  %1 = memref.view %0[%arg2][%arg0, %arg1] : memref<2048xi8> to memref<?x?xf32>

  // Test one dynamic size and dynamic offset.
  %3 = memref.view %0[%arg2][%arg1] : memref<2048xi8> to memref<4x?xf32>

  // Test static sizes and static offset.
  %c0 = arith.constant 0: index
  %5 = memref.view %0[%c0][] : memref<2048xi8> to memref<64x4xf32>
  return
}

func.func @assume_alignment(%0: memref<4x4xf16>) {
  %1 = memref.assume_alignment %0, 16 : memref<4x4xf16>
  return
}

func.func @distinct_objects(%arg0: memref<?xf16>, %arg1: memref<?xf32>, %arg2: memref<?xf64>) -> (memref<?xf16>, memref<?xf32>, memref<?xf64>) {
  %1, %2, %3 = memref.distinct_objects %arg0, %arg1, %arg2 : memref<?xf16>, memref<?xf32>, memref<?xf64>
  return %1, %2, %3 : memref<?xf16>, memref<?xf32>, memref<?xf64>
}

func.func @expand_collapse_shape_static(
    %arg0: memref<3x4x5xf32>,
    %arg1: tensor<3x4x5xf32>,
    %arg2: tensor<3x?x5xf32>,
    %arg3: memref<30x20xf32, strided<[4000, 2], offset: 100>>,
    %arg4: memref<1x5xf32, strided<[5, 1], offset: ?>>,
    %arg5: memref<f32>,
    %arg6: memref<3x4x5xf32, strided<[240, 60, 10], offset: 0>>,
    %arg7: memref<1x2049xi64, strided<[?, ?], offset: ?>>,
    %arg8: memref<1x1x1024xi8, strided<[40960, 4096, 1], offset: 0>>,
    %arg9: memref<24x1x1x1024xi8, strided<[40960, 40960, 4096, 1], offset: 0>>) {
  // Reshapes that collapse and expand back a contiguous buffer.
  %0 = memref.collapse_shape %arg0 [[0, 1], [2]] :
    memref<3x4x5xf32> into memref<12x5xf32>

  %r0 = memref.expand_shape %0 [[0, 1], [2]] output_shape [3, 4, 5] :
    memref<12x5xf32> into memref<3x4x5xf32>

  %1 = memref.collapse_shape %arg0 [[0], [1, 2]] :
    memref<3x4x5xf32> into memref<3x20xf32>

  %r1 = memref.expand_shape %1 [[0], [1, 2]] output_shape [3, 4, 5] :
    memref<3x20xf32> into memref<3x4x5xf32>

  %2 = memref.collapse_shape %arg0 [[0, 1, 2]] :
    memref<3x4x5xf32> into memref<60xf32>

  %r2 = memref.expand_shape %2 [[0, 1, 2]] output_shape [3, 4, 5] :
      memref<60xf32> into memref<3x4x5xf32>

  %r5 = memref.expand_shape %arg5 [] output_shape [1, 1] :
      memref<f32> into memref<1x1xf32>

// Reshapes with a custom layout map.
  %l0 = memref.expand_shape %arg3 [[0], [1, 2]] output_shape [30, 4, 5] :
      memref<30x20xf32, strided<[4000, 2], offset: 100>>
      into memref<30x4x5xf32, strided<[4000, 10, 2], offset: 100>>

  %l1 = memref.expand_shape %arg3 [[0, 1], [2]] output_shape [2, 15, 20] :
      memref<30x20xf32, strided<[4000, 2], offset: 100>>
      into memref<2x15x20xf32, strided<[60000, 4000, 2], offset: 100>>

  %r4 = memref.expand_shape %arg4 [[0], [1, 2]] output_shape [1, 1, 5] :
      memref<1x5xf32, strided<[5, 1], offset: ?>> into
      memref<1x1x5xf32, strided<[5, 5, 1], offset: ?>>

  // Note: Only the collapsed two shapes are contiguous in the follow test case.
  %r6 = memref.collapse_shape %arg6 [[0, 1], [2]] :
      memref<3x4x5xf32, strided<[240, 60, 10], offset: 0>> into
      memref<12x5xf32, strided<[60, 10], offset: 0>>

  %r7 = memref.collapse_shape %arg7 [[0, 1]] :
      memref<1x2049xi64, strided<[?, ?], offset: ?>> into
      memref<2049xi64, strided<[?], offset: ?>>

    // %arg8: memref<1x1x1024xi8, strided<[40960, 4096, 1], offset: 0>>,
    // %arg9: memref<24x1x1x1024xi8, strided<[40960, 40960, 4096, 1], offset: 0>>) {

  %r8 = memref.collapse_shape %arg8 [[0, 1, 2]] :
      memref<1x1x1024xi8, strided<[40960, 4096, 1], offset: 0>> into
      memref<1024xi8, strided<[1], offset: 0>>

  %r9 = memref.collapse_shape %arg9 [[0], [1, 2, 3]] :
      memref<24x1x1x1024xi8, strided<[40960, 40960, 4096, 1], offset: 0>> into
      memref<24x1024xi8, strided<[40960, 1], offset: 0>>

  // Reshapes that expand and collapse back a contiguous buffer with some 1's.
  %3 = memref.expand_shape %arg0 [[0, 1], [2], [3, 4]] output_shape [1, 3, 4, 1, 5]:
    memref<3x4x5xf32> into memref<1x3x4x1x5xf32>

  %r3 = memref.collapse_shape %3 [[0, 1], [2], [3, 4]] :
    memref<1x3x4x1x5xf32> into memref<3x4x5xf32>

  // Reshapes on tensors.
  %t0 = tensor.expand_shape %arg1 [[0, 1], [2], [3, 4]] output_shape [1, 3, 4, 1, 5] :
    tensor<3x4x5xf32> into tensor<1x3x4x1x5xf32>

  %rt0 = tensor.collapse_shape %t0 [[0, 1], [2], [3, 4]] :
    tensor<1x3x4x1x5xf32> into tensor<3x4x5xf32>

  %c1 = arith.constant 1 : index
  %sz1 = tensor.dim %arg2, %c1 : tensor<3x?x5xf32>
  %t1 = tensor.expand_shape %arg2 [[0, 1], [2], [3, 4]] output_shape [1, 3, %sz1, 1, 5] :
    tensor<3x?x5xf32> into tensor<1x3x?x1x5xf32>

  %rt1 = tensor.collapse_shape %t1 [[0], [1, 2], [3, 4]] :
    tensor<1x3x?x1x5xf32> into tensor<1x?x5xf32>
  return
}

func.func @expand_collapse_shape_dynamic(%arg0: memref<?x?x?xf32>,
         %arg1: memref<?x?x?xf32, strided<[?, ?, 1], offset: 0>>,
         %arg2: memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>,
         %arg3: memref<?x42xf32, strided<[42, 1], offset: 0>>,
         %arg4: index,
         %arg5: index,
         %arg6: index,
         %arg7: memref<4x?x4xf32>,
         %arg8: memref<1x1x18x?xf32, strided<[?, ?, ?, 1], offset: ?>>,
         %arg9: memref<3x3x1x96xf32, strided<[288, 96, 96, 1], offset: 864>>) {

  %0 = memref.collapse_shape %arg0 [[0, 1], [2]] :
    memref<?x?x?xf32> into memref<?x?xf32>

  %r0 = memref.expand_shape %0 [[0, 1], [2]] output_shape [%arg4, 4, %arg5] :
    memref<?x?xf32> into memref<?x4x?xf32>

  %1 = memref.collapse_shape %arg1 [[0, 1], [2]] :
    memref<?x?x?xf32, strided<[?, ?, 1], offset: 0>> into
    memref<?x?xf32, strided<[?, 1], offset: 0>>

  %r1 = memref.expand_shape %1 [[0, 1], [2]] output_shape [%arg4, 4, %arg5] :
    memref<?x?xf32, strided<[?, 1], offset: 0>> into
    memref<?x4x?xf32, strided<[?, ?, 1], offset: 0>>

  %2 = memref.collapse_shape %arg2 [[0, 1], [2]] :
    memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>> into
    memref<?x?xf32, strided<[?, 1], offset: ?>>

  %r2 = memref.expand_shape %2 [[0, 1], [2]] output_shape [%arg4, 4, %arg5] :
    memref<?x?xf32, strided<[?, 1], offset: ?>> into
    memref<?x4x?xf32, strided<[?, ?, 1], offset: ?>>

  %3 = memref.collapse_shape %arg3 [[0, 1]] :
    memref<?x42xf32, strided<[42, 1], offset: 0>> into
    memref<?xf32, strided<[1]>>

  %r3 = memref.expand_shape %3 [[0, 1]] output_shape [%arg6, 42] :
    memref<?xf32, strided<[1]>> into memref<?x42xf32>

  %4 = memref.expand_shape %arg7 [[0, 1], [2], [3, 4]] output_shape [2, 2, %arg4, 2, 2]
        : memref<4x?x4xf32> into memref<2x2x?x2x2xf32>

  %5 = memref.collapse_shape %arg8 [[0, 1], [2], [3]] : memref<1x1x18x?xf32, strided<[?, ?, ?, 1], offset: ?>> into memref<1x18x?xf32, strided<[?, ?, 1], offset: ?>>

  %6 = memref.collapse_shape %arg9 [[0], [1, 2, 3]] :
    memref<3x3x1x96xf32, strided<[288, 96, 96, 1], offset: 864>> into
    memref<3x288xf32, strided<[288, 1], offset: 864>>
  return
}

func.func @expand_collapse_shape_zero_dim(%arg0 : memref<1x1xf32>, %arg1 : memref<f32>)
    -> (memref<f32>, memref<1x1xf32>) {
  %0 = memref.collapse_shape %arg0 [] : memref<1x1xf32> into memref<f32>
  %1 = memref.expand_shape %0 [] output_shape [1, 1] : memref<f32> into memref<1x1xf32>
  return %0, %1 : memref<f32>, memref<1x1xf32>
}

func.func @collapse_shape_to_dynamic
  (%arg0: memref<?x?x?x4x?xf32>) -> memref<?x?x?xf32> {
  %0 = memref.collapse_shape %arg0 [[0], [1], [2, 3, 4]] :
    memref<?x?x?x4x?xf32> into memref<?x?x?xf32>
  return %0 : memref<?x?x?xf32>
}
"#,
            custom: r#"#map = affine_map<(d0, d1)[s0] -> (d0 + s0, d1)>
module {
  func.func @alloc() {
    %alloc = memref.alloc() : memref<1024x64xf32, 1>
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %alloc_0 = memref.alloc(%c0, %c1) : memref<?x?xf32, 1>
    %alloc_1 = memref.alloc()[%c0] : memref<2x4xf32, #map, 1>
    %alloc_2 = memref.alloc(%c1)[%c0] : memref<2x?xf32, #map, 1>
    %alloc_3 = memref.alloc() : memref<2xi32>
    return
  }
  func.func @alloca() {
    %alloca = memref.alloca() : memref<1024x64xf32, 1>
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %alloca_0 = memref.alloca(%c0, %c1) : memref<?x?xf32, 1>
    %alloca_1 = memref.alloca()[%c0] : memref<2x4xf32, #map, 1>
    %alloca_2 = memref.alloca(%c1)[%c0] : memref<2x?xf32, #map, 1>
    %alloca_3 = memref.alloca() {alignment = 64 : i64} : memref<2xi32>
    return
  }
  func.func @dealloc() {
    %alloc = memref.alloc() : memref<1024x64xf32>
    memref.dealloc %alloc : memref<1024x64xf32>
    return
  }
  func.func @load_store() {
    %alloc = memref.alloc() : memref<1024x64xf32, 1>
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %0 = memref.load %alloc[%c0, %c1] : memref<1024x64xf32, 1>
    memref.store %0, %alloc[%c0, %c1] : memref<1024x64xf32, 1>
    return
  }
  func.func @dma_ops() {
    %c0 = arith.constant 0 : index
    %c32 = arith.constant 32 : index
    %c16 = arith.constant 16 : index
    %alloc = memref.alloc() : memref<256xf32>
    %alloc_0 = memref.alloc() : memref<256xf32, 1>
    %alloc_1 = memref.alloc() : memref<1xf32>
    %c256 = arith.constant 256 : index
    memref.dma_start %alloc[%c0], %alloc_0[%c0], %c256, %alloc_1[%c0] : memref<256xf32>, memref<256xf32, 1>, memref<1xf32>
    memref.dma_wait %alloc_1[%c0], %c256 : memref<1xf32>
    memref.dma_start %alloc[%c0], %alloc_0[%c0], %c256, %alloc_1[%c0], %c32, %c16 : memref<256xf32>, memref<256xf32, 1>, memref<1xf32>
    memref.dma_wait %alloc_1[%c0], %c256 : memref<1xf32>
    return
  }
  func.func @memref_reinterpret_cast(%arg0: memref<?xf32>) -> memref<10x?xf32, strided<[?, 1], offset: ?>> {
    %c0 = arith.constant 0 : index
    %c10 = arith.constant 10 : index
    %reinterpret_cast = memref.reinterpret_cast %arg0 to offset: [%c0], sizes: [10, %c10], strides: [%c10, 1] : memref<?xf32> to memref<10x?xf32, strided<[?, 1], offset: ?>>
    return %reinterpret_cast : memref<10x?xf32, strided<[?, 1], offset: ?>>
  }
  func.func @memref_reinterpret_cast_static_to_dynamic_sizes(%arg0: memref<?xf32>) -> memref<10x?xf32, strided<[?, 1], offset: ?>> {
    %reinterpret_cast = memref.reinterpret_cast %arg0 to offset: [1], sizes: [10, 10], strides: [1, 1] : memref<?xf32> to memref<10x?xf32, strided<[?, 1], offset: ?>>
    return %reinterpret_cast : memref<10x?xf32, strided<[?, 1], offset: ?>>
  }
  func.func @memref_reinterpret_cast_dynamic_offset(%arg0: memref<?xf32>, %arg1: index) -> memref<10x?xf32, strided<[?, 1], offset: ?>> {
    %reinterpret_cast = memref.reinterpret_cast %arg0 to offset: [%arg1], sizes: [10, 10], strides: [1, 1] : memref<?xf32> to memref<10x?xf32, strided<[?, 1], offset: ?>>
    return %reinterpret_cast : memref<10x?xf32, strided<[?, 1], offset: ?>>
  }
  func.func @memref_reshape(%arg0: memref<*xf32>, %arg1: memref<1xi32>, %arg2: memref<2xi32>, %arg3: memref<?xi32>) -> memref<*xf32> {
    %reshape = memref.reshape %arg0(%arg1) : (memref<*xf32>, memref<1xi32>) -> memref<?xf32>
    %reshape_0 = memref.reshape %reshape(%arg2) : (memref<?xf32>, memref<2xi32>) -> memref<?x?xf32>
    %reshape_1 = memref.reshape %reshape_0(%arg3) : (memref<?x?xf32>, memref<?xi32>) -> memref<*xf32>
    return %reshape_1 : memref<*xf32>
  }
  memref.global @memref0 : memref<2xf32>
  memref.global constant @memref1 : memref<2xf32> = dense<[0.000000e+00, 1.000000e+00]>
  memref.global @memref2 : memref<2xf32> = uninitialized
  memref.global "private" @memref3 : memref<2xf32> = uninitialized
  memref.global "private" constant @memref4 : memref<2xf32> = uninitialized
  memref.global "private" constant @memref5 : memref<1xf16, 42 : i32> = dense<1.000000e+00>
  func.func @read_global_memref() {
    %0 = memref.get_global @memref0 : memref<2xf32>
    return
  }
  func.func @memref_copy() {
    %alloc = memref.alloc() : memref<2xf32>
    %cast = memref.cast %alloc : memref<2xf32> to memref<*xf32>
    %alloc_0 = memref.alloc() : memref<2xf32>
    %cast_1 = memref.cast %alloc : memref<2xf32> to memref<*xf32>
    memref.copy %cast, %cast_1 : memref<*xf32> to memref<*xf32>
    return
  }
  func.func @memref_dealloc() {
    %alloc = memref.alloc() : memref<2xf32>
    %cast = memref.cast %alloc : memref<2xf32> to memref<*xf32>
    memref.dealloc %cast : memref<*xf32>
    return
  }
  func.func @memref_alloca_scope() {
    memref.alloca_scope  {
    }
    return
  }
  func.func @memref_cast(%arg0: memref<4xf32>, %arg1: memref<?xf32>, %arg2: memref<64x16x4xf32, strided<[64, 4, 1]>>, %arg3: memref<4x1x8xf32, strided<[32, 16, 1]>>, %arg4: memref<4x?x8xf32, strided<[32, 8, 1]>>) {
    %cast = memref.cast %arg0 : memref<4xf32> to memref<?xf32>
    %cast_0 = memref.cast %arg1 : memref<?xf32> to memref<4xf32>
    %cast_1 = memref.cast %arg2 : memref<64x16x4xf32, strided<[64, 4, 1]>> to memref<64x16x4xf32, strided<[?, ?, ?], offset: ?>>
    %cast_2 = memref.cast %cast_1 : memref<64x16x4xf32, strided<[?, ?, ?], offset: ?>> to memref<64x16x4xf32, strided<[64, 4, 1]>>
    %cast_3 = memref.cast %cast_0 : memref<4xf32> to memref<*xf32>
    %cast_4 = memref.cast %cast_3 : memref<*xf32> to memref<4xf32>
    %cast_5 = memref.cast %arg3 : memref<4x1x8xf32, strided<[32, 16, 1]>> to memref<4x?x8xf32, strided<[32, 8, 1]>>
    %cast_6 = memref.cast %arg4 : memref<4x?x8xf32, strided<[32, 8, 1]>> to memref<4x1x8xf32, strided<[32, 16, 1]>>
    %cast_7 = memref.cast %cast_3 : memref<*xf32> to memref<*xf32>
    return
  }
  func.func private @unranked_memref_roundtrip(memref<*xf32, 4>)
  func.func @load_store_prefetch(%arg0: memref<4x4xi32>, %arg1: index) {
    %0 = memref.load %arg0[%arg1, %arg1] : memref<4x4xi32>
    %1 = memref.load %arg0[%arg1, %arg1] : memref<4x4xi32>
    memref.prefetch %arg0[%arg1, %arg1], write, locality<1>, data : memref<4x4xi32>
    memref.prefetch %arg0[%arg1, %arg1], read, locality<3>, instr : memref<4x4xi32>
    return
  }
  func.func @zero_dim_no_idx(%arg0: memref<i32>, %arg1: memref<i32>, %arg2: memref<i32>) {
    %0 = memref.load %arg0[] : memref<i32>
    memref.store %0, %arg1[] : memref<i32>
    return
  }
  func.func @load_store_alignment(%arg0: memref<4xi32>) {
    %c0 = arith.constant 0 : index
    %0 = memref.load %arg0[%c0] {alignment = 16 : i64} : memref<4xi32>
    memref.store %0, %arg0[%c0] {alignment = 16 : i64} : memref<4xi32>
    return
  }
  func.func @load_invariant(%arg0: memref<4xi32>) {
    %c0 = arith.constant 0 : index
    %0 = memref.load %arg0[%c0] {invariant = true} : memref<4xi32>
    return
  }
  func.func @memref_view(%arg0: index, %arg1: index, %arg2: index) {
    %alloc = memref.alloc() : memref<2048xi8>
    %view = memref.view %alloc[%arg2][%arg0, %arg1] : memref<2048xi8> to memref<?x?xf32>
    %view_0 = memref.view %alloc[%arg2][%arg1] : memref<2048xi8> to memref<4x?xf32>
    %c0 = arith.constant 0 : index
    %view_1 = memref.view %alloc[%c0][] : memref<2048xi8> to memref<64x4xf32>
    return
  }
  func.func @assume_alignment(%arg0: memref<4x4xf16>) {
    %assume_align = memref.assume_alignment %arg0, 16 : memref<4x4xf16>
    return
  }
  func.func @distinct_objects(%arg0: memref<?xf16>, %arg1: memref<?xf32>, %arg2: memref<?xf64>) -> (memref<?xf16>, memref<?xf32>, memref<?xf64>) {
    %0:3 = memref.distinct_objects %arg0, %arg1, %arg2 : memref<?xf16>, memref<?xf32>, memref<?xf64>
    return %0#0, %0#1, %0#2 : memref<?xf16>, memref<?xf32>, memref<?xf64>
  }
  func.func @expand_collapse_shape_static(%arg0: memref<3x4x5xf32>, %arg1: tensor<3x4x5xf32>, %arg2: tensor<3x?x5xf32>, %arg3: memref<30x20xf32, strided<[4000, 2], offset: 100>>, %arg4: memref<1x5xf32, strided<[5, 1], offset: ?>>, %arg5: memref<f32>, %arg6: memref<3x4x5xf32, strided<[240, 60, 10]>>, %arg7: memref<1x2049xi64, strided<[?, ?], offset: ?>>, %arg8: memref<1x1x1024xi8, strided<[40960, 4096, 1]>>, %arg9: memref<24x1x1x1024xi8, strided<[40960, 40960, 4096, 1]>>) {
    %collapse_shape = memref.collapse_shape %arg0 [[0, 1], [2]] : memref<3x4x5xf32> into memref<12x5xf32>
    %expand_shape = memref.expand_shape %collapse_shape [[0, 1], [2]] output_shape [3, 4, 5] : memref<12x5xf32> into memref<3x4x5xf32>
    %collapse_shape_0 = memref.collapse_shape %arg0 [[0], [1, 2]] : memref<3x4x5xf32> into memref<3x20xf32>
    %expand_shape_1 = memref.expand_shape %collapse_shape_0 [[0], [1, 2]] output_shape [3, 4, 5] : memref<3x20xf32> into memref<3x4x5xf32>
    %collapse_shape_2 = memref.collapse_shape %arg0 [[0, 1, 2]] : memref<3x4x5xf32> into memref<60xf32>
    %expand_shape_3 = memref.expand_shape %collapse_shape_2 [[0, 1, 2]] output_shape [3, 4, 5] : memref<60xf32> into memref<3x4x5xf32>
    %expand_shape_4 = memref.expand_shape %arg5 [] output_shape [1, 1] : memref<f32> into memref<1x1xf32>
    %expand_shape_5 = memref.expand_shape %arg3 [[0], [1, 2]] output_shape [30, 4, 5] : memref<30x20xf32, strided<[4000, 2], offset: 100>> into memref<30x4x5xf32, strided<[4000, 10, 2], offset: 100>>
    %expand_shape_6 = memref.expand_shape %arg3 [[0, 1], [2]] output_shape [2, 15, 20] : memref<30x20xf32, strided<[4000, 2], offset: 100>> into memref<2x15x20xf32, strided<[60000, 4000, 2], offset: 100>>
    %expand_shape_7 = memref.expand_shape %arg4 [[0], [1, 2]] output_shape [1, 1, 5] : memref<1x5xf32, strided<[5, 1], offset: ?>> into memref<1x1x5xf32, strided<[5, 5, 1], offset: ?>>
    %collapse_shape_8 = memref.collapse_shape %arg6 [[0, 1], [2]] : memref<3x4x5xf32, strided<[240, 60, 10]>> into memref<12x5xf32, strided<[60, 10]>>
    %collapse_shape_9 = memref.collapse_shape %arg7 [[0, 1]] : memref<1x2049xi64, strided<[?, ?], offset: ?>> into memref<2049xi64, strided<[?], offset: ?>>
    %collapse_shape_10 = memref.collapse_shape %arg8 [[0, 1, 2]] : memref<1x1x1024xi8, strided<[40960, 4096, 1]>> into memref<1024xi8, strided<[1]>>
    %collapse_shape_11 = memref.collapse_shape %arg9 [[0], [1, 2, 3]] : memref<24x1x1x1024xi8, strided<[40960, 40960, 4096, 1]>> into memref<24x1024xi8, strided<[40960, 1]>>
    %expand_shape_12 = memref.expand_shape %arg0 [[0, 1], [2], [3, 4]] output_shape [1, 3, 4, 1, 5] : memref<3x4x5xf32> into memref<1x3x4x1x5xf32>
    %collapse_shape_13 = memref.collapse_shape %expand_shape_12 [[0, 1], [2], [3, 4]] : memref<1x3x4x1x5xf32> into memref<3x4x5xf32>
    %expanded = tensor.expand_shape %arg1 [[0, 1], [2], [3, 4]] output_shape [1, 3, 4, 1, 5] : tensor<3x4x5xf32> into tensor<1x3x4x1x5xf32>
    %collapsed = tensor.collapse_shape %expanded [[0, 1], [2], [3, 4]] : tensor<1x3x4x1x5xf32> into tensor<3x4x5xf32>
    %c1 = arith.constant 1 : index
    %dim = tensor.dim %arg2, %c1 : tensor<3x?x5xf32>
    %expanded_14 = tensor.expand_shape %arg2 [[0, 1], [2], [3, 4]] output_shape [1, 3, %dim, 1, 5] : tensor<3x?x5xf32> into tensor<1x3x?x1x5xf32>
    %collapsed_15 = tensor.collapse_shape %expanded_14 [[0], [1, 2], [3, 4]] : tensor<1x3x?x1x5xf32> into tensor<1x?x5xf32>
    return
  }
  func.func @expand_collapse_shape_dynamic(%arg0: memref<?x?x?xf32>, %arg1: memref<?x?x?xf32, strided<[?, ?, 1]>>, %arg2: memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>, %arg3: memref<?x42xf32, strided<[42, 1]>>, %arg4: index, %arg5: index, %arg6: index, %arg7: memref<4x?x4xf32>, %arg8: memref<1x1x18x?xf32, strided<[?, ?, ?, 1], offset: ?>>, %arg9: memref<3x3x1x96xf32, strided<[288, 96, 96, 1], offset: 864>>) {
    %collapse_shape = memref.collapse_shape %arg0 [[0, 1], [2]] : memref<?x?x?xf32> into memref<?x?xf32>
    %expand_shape = memref.expand_shape %collapse_shape [[0, 1], [2]] output_shape [%arg4, 4, %arg5] : memref<?x?xf32> into memref<?x4x?xf32>
    %collapse_shape_0 = memref.collapse_shape %arg1 [[0, 1], [2]] : memref<?x?x?xf32, strided<[?, ?, 1]>> into memref<?x?xf32, strided<[?, 1]>>
    %expand_shape_1 = memref.expand_shape %collapse_shape_0 [[0, 1], [2]] output_shape [%arg4, 4, %arg5] : memref<?x?xf32, strided<[?, 1]>> into memref<?x4x?xf32, strided<[?, ?, 1]>>
    %collapse_shape_2 = memref.collapse_shape %arg2 [[0, 1], [2]] : memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>> into memref<?x?xf32, strided<[?, 1], offset: ?>>
    %expand_shape_3 = memref.expand_shape %collapse_shape_2 [[0, 1], [2]] output_shape [%arg4, 4, %arg5] : memref<?x?xf32, strided<[?, 1], offset: ?>> into memref<?x4x?xf32, strided<[?, ?, 1], offset: ?>>
    %collapse_shape_4 = memref.collapse_shape %arg3 [[0, 1]] : memref<?x42xf32, strided<[42, 1]>> into memref<?xf32, strided<[1]>>
    %expand_shape_5 = memref.expand_shape %collapse_shape_4 [[0, 1]] output_shape [%arg6, 42] : memref<?xf32, strided<[1]>> into memref<?x42xf32>
    %expand_shape_6 = memref.expand_shape %arg7 [[0, 1], [2], [3, 4]] output_shape [2, 2, %arg4, 2, 2] : memref<4x?x4xf32> into memref<2x2x?x2x2xf32>
    %collapse_shape_7 = memref.collapse_shape %arg8 [[0, 1], [2], [3]] : memref<1x1x18x?xf32, strided<[?, ?, ?, 1], offset: ?>> into memref<1x18x?xf32, strided<[?, ?, 1], offset: ?>>
    %collapse_shape_8 = memref.collapse_shape %arg9 [[0], [1, 2, 3]] : memref<3x3x1x96xf32, strided<[288, 96, 96, 1], offset: 864>> into memref<3x288xf32, strided<[288, 1], offset: 864>>
    return
  }
  func.func @expand_collapse_shape_zero_dim(%arg0: memref<1x1xf32>, %arg1: memref<f32>) -> (memref<f32>, memref<1x1xf32>) {
    %collapse_shape = memref.collapse_shape %arg0 [] : memref<1x1xf32> into memref<f32>
    %expand_shape = memref.expand_shape %collapse_shape [] output_shape [1, 1] : memref<f32> into memref<1x1xf32>
    return %collapse_shape, %expand_shape : memref<f32>, memref<1x1xf32>
  }
  func.func @collapse_shape_to_dynamic(%arg0: memref<?x?x?x4x?xf32>) -> memref<?x?x?xf32> {
    %collapse_shape = memref.collapse_shape %arg0 [[0], [1], [2, 3, 4]] : memref<?x?x?x4x?xf32> into memref<?x?x?xf32>
    return %collapse_shape : memref<?x?x?xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1)[s0] -> (d0 + s0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "alloc"}> ({
    %93 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1024x64xf32, 1>
    %94 = "arith.constant"() <{value = 0 : index}> : () -> index
    %95 = "arith.constant"() <{value = 1 : index}> : () -> index
    %96 = "memref.alloc"(%94, %95) <{operandSegmentSizes = array<i32: 2, 0>}> : (index, index) -> memref<?x?xf32, 1>
    %97 = "memref.alloc"(%94) <{operandSegmentSizes = array<i32: 0, 1>}> : (index) -> memref<2x4xf32, #map, 1>
    %98 = "memref.alloc"(%95, %94) <{operandSegmentSizes = array<i32: 1, 1>}> : (index, index) -> memref<2x?xf32, #map, 1>
    %99 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xi32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "alloca"}> ({
    %86 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1024x64xf32, 1>
    %87 = "arith.constant"() <{value = 0 : index}> : () -> index
    %88 = "arith.constant"() <{value = 1 : index}> : () -> index
    %89 = "memref.alloca"(%87, %88) <{operandSegmentSizes = array<i32: 2, 0>}> : (index, index) -> memref<?x?xf32, 1>
    %90 = "memref.alloca"(%87) <{operandSegmentSizes = array<i32: 0, 1>}> : (index) -> memref<2x4xf32, #map, 1>
    %91 = "memref.alloca"(%88, %87) <{operandSegmentSizes = array<i32: 1, 1>}> : (index, index) -> memref<2x?xf32, #map, 1>
    %92 = "memref.alloca"() <{alignment = 64 : i64, operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xi32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "dealloc"}> ({
    %85 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1024x64xf32>
    "memref.dealloc"(%85) : (memref<1024x64xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "load_store"}> ({
    %81 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1024x64xf32, 1>
    %82 = "arith.constant"() <{value = 0 : index}> : () -> index
    %83 = "arith.constant"() <{value = 1 : index}> : () -> index
    %84 = "memref.load"(%81, %82, %83) : (memref<1024x64xf32, 1>, index, index) -> f32
    "memref.store"(%84, %81, %82, %83) : (f32, memref<1024x64xf32, 1>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "dma_ops"}> ({
    %74 = "arith.constant"() <{value = 0 : index}> : () -> index
    %75 = "arith.constant"() <{value = 32 : index}> : () -> index
    %76 = "arith.constant"() <{value = 16 : index}> : () -> index
    %77 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<256xf32>
    %78 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<256xf32, 1>
    %79 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1xf32>
    %80 = "arith.constant"() <{value = 256 : index}> : () -> index
    "memref.dma_start"(%77, %74, %78, %74, %80, %79, %74) : (memref<256xf32>, index, memref<256xf32, 1>, index, index, memref<1xf32>, index) -> ()
    "memref.dma_wait"(%79, %74, %80) : (memref<1xf32>, index, index) -> ()
    "memref.dma_start"(%77, %74, %78, %74, %80, %79, %74, %75, %76) : (memref<256xf32>, index, memref<256xf32, 1>, index, index, memref<1xf32>, index, index, index) -> ()
    "memref.dma_wait"(%79, %74, %80) : (memref<1xf32>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32>) -> memref<10x?xf32, strided<[?, 1], offset: ?>>, sym_name = "memref_reinterpret_cast"}> ({
  ^bb0(%arg49: memref<?xf32>):
    %71 = "arith.constant"() <{value = 0 : index}> : () -> index
    %72 = "arith.constant"() <{value = 10 : index}> : () -> index
    %73 = "memref.reinterpret_cast"(%arg49, %71, %72, %72) <{operandSegmentSizes = array<i32: 1, 1, 1, 1>, static_offsets = array<i64: -9223372036854775808>, static_sizes = array<i64: 10, -9223372036854775808>, static_strides = array<i64: -9223372036854775808, 1>}> : (memref<?xf32>, index, index, index) -> memref<10x?xf32, strided<[?, 1], offset: ?>>
    "func.return"(%73) : (memref<10x?xf32, strided<[?, 1], offset: ?>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32>) -> memref<10x?xf32, strided<[?, 1], offset: ?>>, sym_name = "memref_reinterpret_cast_static_to_dynamic_sizes"}> ({
  ^bb0(%arg48: memref<?xf32>):
    %70 = "memref.reinterpret_cast"(%arg48) <{operandSegmentSizes = array<i32: 1, 0, 0, 0>, static_offsets = array<i64: 1>, static_sizes = array<i64: 10, 10>, static_strides = array<i64: 1, 1>}> : (memref<?xf32>) -> memref<10x?xf32, strided<[?, 1], offset: ?>>
    "func.return"(%70) : (memref<10x?xf32, strided<[?, 1], offset: ?>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32>, index) -> memref<10x?xf32, strided<[?, 1], offset: ?>>, sym_name = "memref_reinterpret_cast_dynamic_offset"}> ({
  ^bb0(%arg46: memref<?xf32>, %arg47: index):
    %69 = "memref.reinterpret_cast"(%arg46, %arg47) <{operandSegmentSizes = array<i32: 1, 1, 0, 0>, static_offsets = array<i64: -9223372036854775808>, static_sizes = array<i64: 10, 10>, static_strides = array<i64: 1, 1>}> : (memref<?xf32>, index) -> memref<10x?xf32, strided<[?, 1], offset: ?>>
    "func.return"(%69) : (memref<10x?xf32, strided<[?, 1], offset: ?>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<*xf32>, memref<1xi32>, memref<2xi32>, memref<?xi32>) -> memref<*xf32>, sym_name = "memref_reshape"}> ({
  ^bb0(%arg42: memref<*xf32>, %arg43: memref<1xi32>, %arg44: memref<2xi32>, %arg45: memref<?xi32>):
    %66 = "memref.reshape"(%arg42, %arg43) : (memref<*xf32>, memref<1xi32>) -> memref<?xf32>
    %67 = "memref.reshape"(%66, %arg44) : (memref<?xf32>, memref<2xi32>) -> memref<?x?xf32>
    %68 = "memref.reshape"(%67, %arg45) : (memref<?x?xf32>, memref<?xi32>) -> memref<*xf32>
    "func.return"(%68) : (memref<*xf32>) -> ()
  }) : () -> ()
  "memref.global"() <{sym_name = "memref0", type = memref<2xf32>}> : () -> ()
  "memref.global"() <{constant, initial_value = dense<[0.000000e+00, 1.000000e+00]> : tensor<2xf32>, sym_name = "memref1", type = memref<2xf32>}> : () -> ()
  "memref.global"() <{initial_value, sym_name = "memref2", type = memref<2xf32>}> : () -> ()
  "memref.global"() <{initial_value, sym_name = "memref3", sym_visibility = "private", type = memref<2xf32>}> : () -> ()
  "memref.global"() <{constant, initial_value, sym_name = "memref4", sym_visibility = "private", type = memref<2xf32>}> : () -> ()
  "memref.global"() <{constant, initial_value = dense<1.000000e+00> : tensor<1xf16>, sym_name = "memref5", sym_visibility = "private", type = memref<1xf16, 42 : i32>}> : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "read_global_memref"}> ({
    %65 = "memref.get_global"() <{name = @memref0}> : () -> memref<2xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "memref_copy"}> ({
    %61 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xf32>
    %62 = "memref.cast"(%61) : (memref<2xf32>) -> memref<*xf32>
    %63 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xf32>
    %64 = "memref.cast"(%61) : (memref<2xf32>) -> memref<*xf32>
    "memref.copy"(%62, %64) : (memref<*xf32>, memref<*xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "memref_dealloc"}> ({
    %59 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xf32>
    %60 = "memref.cast"(%59) : (memref<2xf32>) -> memref<*xf32>
    "memref.dealloc"(%60) : (memref<*xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "memref_alloca_scope"}> ({
    "memref.alloca_scope"() ({
      "memref.alloca_scope.return"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<4xf32>, memref<?xf32>, memref<64x16x4xf32, strided<[64, 4, 1]>>, memref<4x1x8xf32, strided<[32, 16, 1]>>, memref<4x?x8xf32, strided<[32, 8, 1]>>) -> (), sym_name = "memref_cast"}> ({
  ^bb0(%arg37: memref<4xf32>, %arg38: memref<?xf32>, %arg39: memref<64x16x4xf32, strided<[64, 4, 1]>>, %arg40: memref<4x1x8xf32, strided<[32, 16, 1]>>, %arg41: memref<4x?x8xf32, strided<[32, 8, 1]>>):
    %50 = "memref.cast"(%arg37) : (memref<4xf32>) -> memref<?xf32>
    %51 = "memref.cast"(%arg38) : (memref<?xf32>) -> memref<4xf32>
    %52 = "memref.cast"(%arg39) : (memref<64x16x4xf32, strided<[64, 4, 1]>>) -> memref<64x16x4xf32, strided<[?, ?, ?], offset: ?>>
    %53 = "memref.cast"(%52) : (memref<64x16x4xf32, strided<[?, ?, ?], offset: ?>>) -> memref<64x16x4xf32, strided<[64, 4, 1]>>
    %54 = "memref.cast"(%51) : (memref<4xf32>) -> memref<*xf32>
    %55 = "memref.cast"(%54) : (memref<*xf32>) -> memref<4xf32>
    %56 = "memref.cast"(%arg40) : (memref<4x1x8xf32, strided<[32, 16, 1]>>) -> memref<4x?x8xf32, strided<[32, 8, 1]>>
    %57 = "memref.cast"(%arg41) : (memref<4x?x8xf32, strided<[32, 8, 1]>>) -> memref<4x1x8xf32, strided<[32, 16, 1]>>
    %58 = "memref.cast"(%54) : (memref<*xf32>) -> memref<*xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<*xf32, 4>) -> (), sym_name = "unranked_memref_roundtrip", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = (memref<4x4xi32>, index) -> (), sym_name = "load_store_prefetch"}> ({
  ^bb0(%arg35: memref<4x4xi32>, %arg36: index):
    %48 = "memref.load"(%arg35, %arg36, %arg36) : (memref<4x4xi32>, index, index) -> i32
    %49 = "memref.load"(%arg35, %arg36, %arg36) : (memref<4x4xi32>, index, index) -> i32
    "memref.prefetch"(%arg35, %arg36, %arg36) <{isDataCache = true, isWrite = true, localityHint = 1 : i32}> : (memref<4x4xi32>, index, index) -> ()
    "memref.prefetch"(%arg35, %arg36, %arg36) <{isDataCache = false, isWrite = false, localityHint = 3 : i32}> : (memref<4x4xi32>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<i32>, memref<i32>, memref<i32>) -> (), sym_name = "zero_dim_no_idx"}> ({
  ^bb0(%arg32: memref<i32>, %arg33: memref<i32>, %arg34: memref<i32>):
    %47 = "memref.load"(%arg32) : (memref<i32>) -> i32
    "memref.store"(%47, %arg33) : (i32, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<4xi32>) -> (), sym_name = "load_store_alignment"}> ({
  ^bb0(%arg31: memref<4xi32>):
    %45 = "arith.constant"() <{value = 0 : index}> : () -> index
    %46 = "memref.load"(%arg31, %45) <{alignment = 16 : i64}> : (memref<4xi32>, index) -> i32
    "memref.store"(%46, %arg31, %45) <{alignment = 16 : i64}> : (i32, memref<4xi32>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<4xi32>) -> (), sym_name = "load_invariant"}> ({
  ^bb0(%arg30: memref<4xi32>):
    %43 = "arith.constant"() <{value = 0 : index}> : () -> index
    %44 = "memref.load"(%arg30, %43) <{invariant = true}> : (memref<4xi32>, index) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "memref_view"}> ({
  ^bb0(%arg27: index, %arg28: index, %arg29: index):
    %38 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2048xi8>
    %39 = "memref.view"(%38, %arg29, %arg27, %arg28) : (memref<2048xi8>, index, index, index) -> memref<?x?xf32>
    %40 = "memref.view"(%38, %arg29, %arg28) : (memref<2048xi8>, index, index) -> memref<4x?xf32>
    %41 = "arith.constant"() <{value = 0 : index}> : () -> index
    %42 = "memref.view"(%38, %41) : (memref<2048xi8>, index) -> memref<64x4xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<4x4xf16>) -> (), sym_name = "assume_alignment"}> ({
  ^bb0(%arg26: memref<4x4xf16>):
    %37 = "memref.assume_alignment"(%arg26) <{alignment = 16 : i32}> : (memref<4x4xf16>) -> memref<4x4xf16>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf16>, memref<?xf32>, memref<?xf64>) -> (memref<?xf16>, memref<?xf32>, memref<?xf64>), sym_name = "distinct_objects"}> ({
  ^bb0(%arg23: memref<?xf16>, %arg24: memref<?xf32>, %arg25: memref<?xf64>):
    %36:3 = "memref.distinct_objects"(%arg23, %arg24, %arg25) : (memref<?xf16>, memref<?xf32>, memref<?xf64>) -> (memref<?xf16>, memref<?xf32>, memref<?xf64>)
    "func.return"(%36#0, %36#1, %36#2) : (memref<?xf16>, memref<?xf32>, memref<?xf64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<3x4x5xf32>, tensor<3x4x5xf32>, tensor<3x?x5xf32>, memref<30x20xf32, strided<[4000, 2], offset: 100>>, memref<1x5xf32, strided<[5, 1], offset: ?>>, memref<f32>, memref<3x4x5xf32, strided<[240, 60, 10]>>, memref<1x2049xi64, strided<[?, ?], offset: ?>>, memref<1x1x1024xi8, strided<[40960, 4096, 1]>>, memref<24x1x1x1024xi8, strided<[40960, 40960, 4096, 1]>>) -> (), sym_name = "expand_collapse_shape_static"}> ({
  ^bb0(%arg13: memref<3x4x5xf32>, %arg14: tensor<3x4x5xf32>, %arg15: tensor<3x?x5xf32>, %arg16: memref<30x20xf32, strided<[4000, 2], offset: 100>>, %arg17: memref<1x5xf32, strided<[5, 1], offset: ?>>, %arg18: memref<f32>, %arg19: memref<3x4x5xf32, strided<[240, 60, 10]>>, %arg20: memref<1x2049xi64, strided<[?, ?], offset: ?>>, %arg21: memref<1x1x1024xi8, strided<[40960, 4096, 1]>>, %arg22: memref<24x1x1x1024xi8, strided<[40960, 40960, 4096, 1]>>):
    %14 = "memref.collapse_shape"(%arg13) <{reassociation = [[0, 1], [2]]}> : (memref<3x4x5xf32>) -> memref<12x5xf32>
    %15 = "memref.expand_shape"(%14) <{reassociation = [[0, 1], [2]], static_output_shape = array<i64: 3, 4, 5>}> : (memref<12x5xf32>) -> memref<3x4x5xf32>
    %16 = "memref.collapse_shape"(%arg13) <{reassociation = [[0], [1, 2]]}> : (memref<3x4x5xf32>) -> memref<3x20xf32>
    %17 = "memref.expand_shape"(%16) <{reassociation = [[0], [1, 2]], static_output_shape = array<i64: 3, 4, 5>}> : (memref<3x20xf32>) -> memref<3x4x5xf32>
    %18 = "memref.collapse_shape"(%arg13) <{reassociation = [[0, 1, 2]]}> : (memref<3x4x5xf32>) -> memref<60xf32>
    %19 = "memref.expand_shape"(%18) <{reassociation = [[0, 1, 2]], static_output_shape = array<i64: 3, 4, 5>}> : (memref<60xf32>) -> memref<3x4x5xf32>
    %20 = "memref.expand_shape"(%arg18) <{reassociation = [], static_output_shape = array<i64: 1, 1>}> : (memref<f32>) -> memref<1x1xf32>
    %21 = "memref.expand_shape"(%arg16) <{reassociation = [[0], [1, 2]], static_output_shape = array<i64: 30, 4, 5>}> : (memref<30x20xf32, strided<[4000, 2], offset: 100>>) -> memref<30x4x5xf32, strided<[4000, 10, 2], offset: 100>>
    %22 = "memref.expand_shape"(%arg16) <{reassociation = [[0, 1], [2]], static_output_shape = array<i64: 2, 15, 20>}> : (memref<30x20xf32, strided<[4000, 2], offset: 100>>) -> memref<2x15x20xf32, strided<[60000, 4000, 2], offset: 100>>
    %23 = "memref.expand_shape"(%arg17) <{reassociation = [[0], [1, 2]], static_output_shape = array<i64: 1, 1, 5>}> : (memref<1x5xf32, strided<[5, 1], offset: ?>>) -> memref<1x1x5xf32, strided<[5, 5, 1], offset: ?>>
    %24 = "memref.collapse_shape"(%arg19) <{reassociation = [[0, 1], [2]]}> : (memref<3x4x5xf32, strided<[240, 60, 10]>>) -> memref<12x5xf32, strided<[60, 10]>>
    %25 = "memref.collapse_shape"(%arg20) <{reassociation = [[0, 1]]}> : (memref<1x2049xi64, strided<[?, ?], offset: ?>>) -> memref<2049xi64, strided<[?], offset: ?>>
    %26 = "memref.collapse_shape"(%arg21) <{reassociation = [[0, 1, 2]]}> : (memref<1x1x1024xi8, strided<[40960, 4096, 1]>>) -> memref<1024xi8, strided<[1]>>
    %27 = "memref.collapse_shape"(%arg22) <{reassociation = [[0], [1, 2, 3]]}> : (memref<24x1x1x1024xi8, strided<[40960, 40960, 4096, 1]>>) -> memref<24x1024xi8, strided<[40960, 1]>>
    %28 = "memref.expand_shape"(%arg13) <{reassociation = [[0, 1], [2], [3, 4]], static_output_shape = array<i64: 1, 3, 4, 1, 5>}> : (memref<3x4x5xf32>) -> memref<1x3x4x1x5xf32>
    %29 = "memref.collapse_shape"(%28) <{reassociation = [[0, 1], [2], [3, 4]]}> : (memref<1x3x4x1x5xf32>) -> memref<3x4x5xf32>
    %30 = "tensor.expand_shape"(%arg14) <{reassociation = [[0, 1], [2], [3, 4]], static_output_shape = array<i64: 1, 3, 4, 1, 5>}> : (tensor<3x4x5xf32>) -> tensor<1x3x4x1x5xf32>
    %31 = "tensor.collapse_shape"(%30) <{reassociation = [[0, 1], [2], [3, 4]]}> : (tensor<1x3x4x1x5xf32>) -> tensor<3x4x5xf32>
    %32 = "arith.constant"() <{value = 1 : index}> : () -> index
    %33 = "tensor.dim"(%arg15, %32) : (tensor<3x?x5xf32>, index) -> index
    %34 = "tensor.expand_shape"(%arg15, %33) <{reassociation = [[0, 1], [2], [3, 4]], static_output_shape = array<i64: 1, 3, -9223372036854775808, 1, 5>}> : (tensor<3x?x5xf32>, index) -> tensor<1x3x?x1x5xf32>
    %35 = "tensor.collapse_shape"(%34) <{reassociation = [[0], [1, 2], [3, 4]]}> : (tensor<1x3x?x1x5xf32>) -> tensor<1x?x5xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?x?xf32>, memref<?x?x?xf32, strided<[?, ?, 1]>>, memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>, memref<?x42xf32, strided<[42, 1]>>, index, index, index, memref<4x?x4xf32>, memref<1x1x18x?xf32, strided<[?, ?, ?, 1], offset: ?>>, memref<3x3x1x96xf32, strided<[288, 96, 96, 1], offset: 864>>) -> (), sym_name = "expand_collapse_shape_dynamic"}> ({
  ^bb0(%arg3: memref<?x?x?xf32>, %arg4: memref<?x?x?xf32, strided<[?, ?, 1]>>, %arg5: memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>, %arg6: memref<?x42xf32, strided<[42, 1]>>, %arg7: index, %arg8: index, %arg9: index, %arg10: memref<4x?x4xf32>, %arg11: memref<1x1x18x?xf32, strided<[?, ?, ?, 1], offset: ?>>, %arg12: memref<3x3x1x96xf32, strided<[288, 96, 96, 1], offset: 864>>):
    %3 = "memref.collapse_shape"(%arg3) <{reassociation = [[0, 1], [2]]}> : (memref<?x?x?xf32>) -> memref<?x?xf32>
    %4 = "memref.expand_shape"(%3, %arg7, %arg8) <{reassociation = [[0, 1], [2]], static_output_shape = array<i64: -9223372036854775808, 4, -9223372036854775808>}> : (memref<?x?xf32>, index, index) -> memref<?x4x?xf32>
    %5 = "memref.collapse_shape"(%arg4) <{reassociation = [[0, 1], [2]]}> : (memref<?x?x?xf32, strided<[?, ?, 1]>>) -> memref<?x?xf32, strided<[?, 1]>>
    %6 = "memref.expand_shape"(%5, %arg7, %arg8) <{reassociation = [[0, 1], [2]], static_output_shape = array<i64: -9223372036854775808, 4, -9223372036854775808>}> : (memref<?x?xf32, strided<[?, 1]>>, index, index) -> memref<?x4x?xf32, strided<[?, ?, 1]>>
    %7 = "memref.collapse_shape"(%arg5) <{reassociation = [[0, 1], [2]]}> : (memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>) -> memref<?x?xf32, strided<[?, 1], offset: ?>>
    %8 = "memref.expand_shape"(%7, %arg7, %arg8) <{reassociation = [[0, 1], [2]], static_output_shape = array<i64: -9223372036854775808, 4, -9223372036854775808>}> : (memref<?x?xf32, strided<[?, 1], offset: ?>>, index, index) -> memref<?x4x?xf32, strided<[?, ?, 1], offset: ?>>
    %9 = "memref.collapse_shape"(%arg6) <{reassociation = [[0, 1]]}> : (memref<?x42xf32, strided<[42, 1]>>) -> memref<?xf32, strided<[1]>>
    %10 = "memref.expand_shape"(%9, %arg9) <{reassociation = [[0, 1]], static_output_shape = array<i64: -9223372036854775808, 42>}> : (memref<?xf32, strided<[1]>>, index) -> memref<?x42xf32>
    %11 = "memref.expand_shape"(%arg10, %arg7) <{reassociation = [[0, 1], [2], [3, 4]], static_output_shape = array<i64: 2, 2, -9223372036854775808, 2, 2>}> : (memref<4x?x4xf32>, index) -> memref<2x2x?x2x2xf32>
    %12 = "memref.collapse_shape"(%arg11) <{reassociation = [[0, 1], [2], [3]]}> : (memref<1x1x18x?xf32, strided<[?, ?, ?, 1], offset: ?>>) -> memref<1x18x?xf32, strided<[?, ?, 1], offset: ?>>
    %13 = "memref.collapse_shape"(%arg12) <{reassociation = [[0], [1, 2, 3]]}> : (memref<3x3x1x96xf32, strided<[288, 96, 96, 1], offset: 864>>) -> memref<3x288xf32, strided<[288, 1], offset: 864>>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<1x1xf32>, memref<f32>) -> (memref<f32>, memref<1x1xf32>), sym_name = "expand_collapse_shape_zero_dim"}> ({
  ^bb0(%arg1: memref<1x1xf32>, %arg2: memref<f32>):
    %1 = "memref.collapse_shape"(%arg1) <{reassociation = []}> : (memref<1x1xf32>) -> memref<f32>
    %2 = "memref.expand_shape"(%1) <{reassociation = [], static_output_shape = array<i64: 1, 1>}> : (memref<f32>) -> memref<1x1xf32>
    "func.return"(%1, %2) : (memref<f32>, memref<1x1xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?x?x4x?xf32>) -> memref<?x?x?xf32>, sym_name = "collapse_shape_to_dynamic"}> ({
  ^bb0(%arg0: memref<?x?x?x4x?xf32>):
    %0 = "memref.collapse_shape"(%arg0) <{reassociation = [[0], [1], [2, 3, 4]]}> : (memref<?x?x?x4x?xf32>) -> memref<?x?x?xf32>
    "func.return"(%0) : (memref<?x?x?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept memref_dialect_cover_1 {
            input: r#"#map = affine_map<(d0, d1)[s0] -> (d1 * s0 + d0)>

func.func @load_store(%arg0: memref<?xf32, 1>, %arg1: index) {
  %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
  %0 = memref.load %memspacecast[%arg1] : memref<?xf32>
  memref.store %0, %memspacecast[%arg1] : memref<?xf32>
  return
}

func.func @load_store_unfoldable(%arg0: memref<?xf32, 1>, %arg1: index) {
  %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32, 2>
  %0 = memref.load %memspacecast[%arg1] : memref<?xf32, 2>
  memref.store %0, %memspacecast[%arg1] : memref<?xf32, 2>
  return
}

func.func @cast(%arg0: memref<2xf32, 1>, %arg1: memref<*xf32, 1>) -> (memref<*xf32>, memref<3x2xf32>) {
  %memspacecast = memref.memory_space_cast %arg0 : memref<2xf32, 1> to memref<2xf32>
  %1 = memref.cast %memspacecast : memref<2xf32> to memref<*xf32>
  %memspacecast_1 = memref.memory_space_cast %arg1 : memref<*xf32, 1> to memref<*xf32>
  %2 = memref.cast %memspacecast_1 : memref<*xf32> to memref<3x2xf32>
  return %1, %2 : memref<*xf32>, memref<3x2xf32>
}

func.func @view(%arg0: memref<?xi8, 1>, %arg1: index, %arg2: index) -> memref<?x?xi8> {
  %memspacecast = memref.memory_space_cast %arg0 : memref<?xi8, 1> to memref<?xi8>
  %c100 = arith.constant 100 : index
  %view = memref.view %memspacecast[%arg1][%arg2, %c100] : memref<?xi8> to memref<?x?xi8>
  return %view : memref<?x?xi8>
}

func.func @subview(%arg0: memref<?x?xf32, 1>, %arg1: index) -> memref<8x2xf32, strided<[?, 2], offset: ?>> {
  %memspacecast = memref.memory_space_cast %arg0 : memref<?x?xf32, 1> to memref<?x?xf32>
  %subview = memref.subview %memspacecast[4, 2] [8, 2] [3, 2] : memref<?x?xf32> to memref<8x2xf32, strided<[?, 2], offset: ?>>
  return %subview : memref<8x2xf32, strided<[?, 2], offset: ?>>
}

func.func @reinterpret_cast(%arg0: memref<?xf32, 1>, %arg1: index) -> memref<10x?xf32, strided<[?, 1], offset: ?>> {
  %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
  %c0 = arith.constant 0 : index
  %c10 = arith.constant 10 : index
  %reinterpret_cast = memref.reinterpret_cast %memspacecast to offset: [%c0], sizes: [10, %c10], strides: [%c10, 1] : memref<?xf32> to memref<10x?xf32, strided<[?, 1], offset: ?>>
  return %reinterpret_cast : memref<10x?xf32, strided<[?, 1], offset: ?>>
}

func.func @reshape(%arg0: memref<?x?xf32, 1>, %arg1: memref<1xindex>) -> memref<?xf32> {
  %memspacecast = memref.memory_space_cast %arg0 : memref<?x?xf32, 1> to memref<?x?xf32>
  %reshape = memref.reshape %memspacecast(%arg1) : (memref<?x?xf32>, memref<1xindex>) -> memref<?xf32>
  return %reshape : memref<?xf32>
}

func.func @reshape_unranked(%arg0: memref<?x?xf32, 1>, %arg1: memref<?xindex>) -> memref<*xf32> {
  %memspacecast = memref.memory_space_cast %arg0 : memref<?x?xf32, 1> to memref<?x?xf32>
  %reshape = memref.reshape %memspacecast(%arg1) : (memref<?x?xf32>, memref<?xindex>) -> memref<*xf32>
  return %reshape : memref<*xf32>
}

func.func @expand_shape(%arg0: memref<12xf32, 1>) -> memref<3x4xf32> {
  %memspacecast = memref.memory_space_cast %arg0 : memref<12xf32, 1> to memref<12xf32>
  %expand_shape = memref.expand_shape %memspacecast [[0, 1]] output_shape [3, 4] : memref<12xf32> into memref<3x4xf32>
  return %expand_shape : memref<3x4xf32>
}

func.func @collapse_shape(%arg0: memref<3x4xf32, 1>) -> memref<12xf32> {
  %memspacecast = memref.memory_space_cast %arg0 : memref<3x4xf32, 1> to memref<3x4xf32>
  %collapse_shape = memref.collapse_shape %memspacecast [[0, 1]] : memref<3x4xf32> into memref<12xf32>
  return %collapse_shape : memref<12xf32>
}

func.func @transpose(%arg0: memref<?x?xf32, 1>) -> memref<?x?xf32, #map> {
  %memspacecast = memref.memory_space_cast %arg0 : memref<?x?xf32, 1> to memref<?x?xf32>
  %transpose = memref.transpose %memspacecast (d0, d1) -> (d1, d0) : memref<?x?xf32> to memref<?x?xf32, #map>
  return %transpose : memref<?x?xf32, #map>
}

func.func @atomic_rmw(%arg0: memref<?xf32, 1>, %arg1: index, %arg2: f32) -> f32 {
  %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
  %0 = memref.atomic_rmw addf %arg2, %memspacecast[%arg1] : (f32, memref<?xf32>) -> f32
  return %0 : f32
}

func.func @assume_alignment(%arg0: memref<?xf32, 1>) -> memref<?xf32> {
  %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
  %1 = memref.assume_alignment %memspacecast, 16 : memref<?xf32>
  return %1 : memref<?xf32>
}

func.func @op_with_cast_sequence(%arg0: memref<4x4xf32, 1>, %arg1: index, %arg2: f32) -> memref<16xf32> {
  %memspacecast = memref.memory_space_cast %arg0 : memref<4x4xf32, 1> to memref<4x4xf32>
  %c0 = arith.constant 0 : index
  %c4 = arith.constant 4 : index
  %expanded = memref.expand_shape %memspacecast [[0], [1, 2]] output_shape [4, 2, 2] : memref<4x4xf32> into memref<4x2x2xf32>
  %collapsed = memref.collapse_shape %expanded [[0, 1, 2]] : memref<4x2x2xf32> into memref<16xf32>
  %loaded = memref.load %collapsed[%c0] : memref<16xf32>
  %added = arith.addf %loaded, %arg2 : f32
  memref.store %added, %collapsed[%c0] : memref<16xf32>
  %atomic_result = memref.atomic_rmw addf %arg2, %collapsed[%c4] : (f32, memref<16xf32>) -> f32
  return %collapsed : memref<16xf32>
}

func.func @transfer_read_write(%arg0: memref<?xf32, 1>, %arg1: index) {
  %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
  %c0 = arith.constant 0.0 : f32
  %0 = vector.transfer_read %memspacecast[%arg1], %c0 : memref<?xf32>, vector<4xf32>
  vector.transfer_write %0, %memspacecast[%arg1] : vector<4xf32>, memref<?xf32>
  return
}

// NOTE: The operations disappear because they can get folded.
func.func @transfer_read_write_tensor(%arg0: tensor<?xf32>, %arg1: index) -> tensor<?xf32> {
  %c0 = arith.constant 0.0 : f32
  %0 = vector.transfer_read %arg0[%arg1], %c0 : tensor<?xf32>, vector<4xf32>
  %1 = vector.transfer_write %0, %arg0[%arg1] : vector<4xf32>, tensor<?xf32>
  return %1 : tensor<?xf32>
}

func.func @vector_load_store(%arg0: memref<?xf32, 1>, %arg1: index) {
  %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
  %0 = vector.load %memspacecast[%arg1] : memref<?xf32>, vector<4xf32>
  vector.store %0, %memspacecast[%arg1] : memref<?xf32>, vector<4xf32>
  return
}

func.func @masked_load_store(%arg0: memref<?xf32, 1>, %arg1: index) {
  %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
  %mask = arith.constant dense<[true, true, false, false]> : vector<4xi1>
  %passthrough = arith.constant dense<0.0> : vector<4xf32>
  %0 = vector.maskedload %memspacecast[%arg1], %mask, %passthrough : memref<?xf32>, vector<4xi1>, vector<4xf32> into vector<4xf32>
  vector.maskedstore %memspacecast[%arg1], %mask, %0 : memref<?xf32>, vector<4xi1>, vector<4xf32>
  return
}

func.func @gather_scatter(%arg0: memref<?xf32, 1>, %arg1: index) {
  %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
  %c0 = arith.constant 0 : index
  %indices = arith.constant dense<[0, 1, 2, 3]> : vector<4xindex>
  %mask = arith.constant dense<true> : vector<4xi1>
  %passthrough = arith.constant dense<0.0> : vector<4xf32>
  %0 = vector.gather %memspacecast[%c0] [%indices], %mask, %passthrough : memref<?xf32>, vector<4xindex>, vector<4xi1>, vector<4xf32> into vector<4xf32>
  vector.scatter %memspacecast[%c0] [%indices], %mask, %0 : memref<?xf32>, vector<4xindex>, vector<4xi1>, vector<4xf32>
  return
}

func.func @expandload_compressstore(%arg0: memref<?xf32, 1>, %arg1: index) {
  %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
  %mask = arith.constant dense<[true, true, false, false]> : vector<4xi1>
  %passthrough = arith.constant dense<0.0> : vector<4xf32>
  %0 = vector.expandload %memspacecast[%arg1], %mask, %passthrough : memref<?xf32>, vector<4xi1>, vector<4xf32> into vector<4xf32>
  vector.compressstore %memspacecast[%arg1], %mask, %0 : memref<?xf32>, vector<4xi1>, vector<4xf32>
  return
}
"#,
            custom: r#"#map = affine_map<(d0, d1)[s0] -> (d1 * s0 + d0)>
module {
  func.func @load_store(%arg0: memref<?xf32, 1>, %arg1: index) {
    %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
    %0 = memref.load %memspacecast[%arg1] : memref<?xf32>
    memref.store %0, %memspacecast[%arg1] : memref<?xf32>
    return
  }
  func.func @load_store_unfoldable(%arg0: memref<?xf32, 1>, %arg1: index) {
    %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32, 2>
    %0 = memref.load %memspacecast[%arg1] : memref<?xf32, 2>
    memref.store %0, %memspacecast[%arg1] : memref<?xf32, 2>
    return
  }
  func.func @cast(%arg0: memref<2xf32, 1>, %arg1: memref<*xf32, 1>) -> (memref<*xf32>, memref<3x2xf32>) {
    %memspacecast = memref.memory_space_cast %arg0 : memref<2xf32, 1> to memref<2xf32>
    %cast = memref.cast %memspacecast : memref<2xf32> to memref<*xf32>
    %memspacecast_0 = memref.memory_space_cast %arg1 : memref<*xf32, 1> to memref<*xf32>
    %cast_1 = memref.cast %memspacecast_0 : memref<*xf32> to memref<3x2xf32>
    return %cast, %cast_1 : memref<*xf32>, memref<3x2xf32>
  }
  func.func @view(%arg0: memref<?xi8, 1>, %arg1: index, %arg2: index) -> memref<?x?xi8> {
    %memspacecast = memref.memory_space_cast %arg0 : memref<?xi8, 1> to memref<?xi8>
    %c100 = arith.constant 100 : index
    %view = memref.view %memspacecast[%arg1][%arg2, %c100] : memref<?xi8> to memref<?x?xi8>
    return %view : memref<?x?xi8>
  }
  func.func @subview(%arg0: memref<?x?xf32, 1>, %arg1: index) -> memref<8x2xf32, strided<[?, 2], offset: ?>> {
    %memspacecast = memref.memory_space_cast %arg0 : memref<?x?xf32, 1> to memref<?x?xf32>
    %subview = memref.subview %memspacecast[4, 2] [8, 2] [3, 2] : memref<?x?xf32> to memref<8x2xf32, strided<[?, 2], offset: ?>>
    return %subview : memref<8x2xf32, strided<[?, 2], offset: ?>>
  }
  func.func @reinterpret_cast(%arg0: memref<?xf32, 1>, %arg1: index) -> memref<10x?xf32, strided<[?, 1], offset: ?>> {
    %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
    %c0 = arith.constant 0 : index
    %c10 = arith.constant 10 : index
    %reinterpret_cast = memref.reinterpret_cast %memspacecast to offset: [%c0], sizes: [10, %c10], strides: [%c10, 1] : memref<?xf32> to memref<10x?xf32, strided<[?, 1], offset: ?>>
    return %reinterpret_cast : memref<10x?xf32, strided<[?, 1], offset: ?>>
  }
  func.func @reshape(%arg0: memref<?x?xf32, 1>, %arg1: memref<1xindex>) -> memref<?xf32> {
    %memspacecast = memref.memory_space_cast %arg0 : memref<?x?xf32, 1> to memref<?x?xf32>
    %reshape = memref.reshape %memspacecast(%arg1) : (memref<?x?xf32>, memref<1xindex>) -> memref<?xf32>
    return %reshape : memref<?xf32>
  }
  func.func @reshape_unranked(%arg0: memref<?x?xf32, 1>, %arg1: memref<?xindex>) -> memref<*xf32> {
    %memspacecast = memref.memory_space_cast %arg0 : memref<?x?xf32, 1> to memref<?x?xf32>
    %reshape = memref.reshape %memspacecast(%arg1) : (memref<?x?xf32>, memref<?xindex>) -> memref<*xf32>
    return %reshape : memref<*xf32>
  }
  func.func @expand_shape(%arg0: memref<12xf32, 1>) -> memref<3x4xf32> {
    %memspacecast = memref.memory_space_cast %arg0 : memref<12xf32, 1> to memref<12xf32>
    %expand_shape = memref.expand_shape %memspacecast [[0, 1]] output_shape [3, 4] : memref<12xf32> into memref<3x4xf32>
    return %expand_shape : memref<3x4xf32>
  }
  func.func @collapse_shape(%arg0: memref<3x4xf32, 1>) -> memref<12xf32> {
    %memspacecast = memref.memory_space_cast %arg0 : memref<3x4xf32, 1> to memref<3x4xf32>
    %collapse_shape = memref.collapse_shape %memspacecast [[0, 1]] : memref<3x4xf32> into memref<12xf32>
    return %collapse_shape : memref<12xf32>
  }
  func.func @transpose(%arg0: memref<?x?xf32, 1>) -> memref<?x?xf32, #map> {
    %memspacecast = memref.memory_space_cast %arg0 : memref<?x?xf32, 1> to memref<?x?xf32>
    %transpose = memref.transpose %memspacecast (d0, d1) -> (d1, d0) : memref<?x?xf32> to memref<?x?xf32, #map>
    return %transpose : memref<?x?xf32, #map>
  }
  func.func @atomic_rmw(%arg0: memref<?xf32, 1>, %arg1: index, %arg2: f32) -> f32 {
    %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
    %0 = memref.atomic_rmw addf %arg2, %memspacecast[%arg1] : (f32, memref<?xf32>) -> f32
    return %0 : f32
  }
  func.func @assume_alignment(%arg0: memref<?xf32, 1>) -> memref<?xf32> {
    %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
    %assume_align = memref.assume_alignment %memspacecast, 16 : memref<?xf32>
    return %assume_align : memref<?xf32>
  }
  func.func @op_with_cast_sequence(%arg0: memref<4x4xf32, 1>, %arg1: index, %arg2: f32) -> memref<16xf32> {
    %memspacecast = memref.memory_space_cast %arg0 : memref<4x4xf32, 1> to memref<4x4xf32>
    %c0 = arith.constant 0 : index
    %c4 = arith.constant 4 : index
    %expand_shape = memref.expand_shape %memspacecast [[0], [1, 2]] output_shape [4, 2, 2] : memref<4x4xf32> into memref<4x2x2xf32>
    %collapse_shape = memref.collapse_shape %expand_shape [[0, 1, 2]] : memref<4x2x2xf32> into memref<16xf32>
    %0 = memref.load %collapse_shape[%c0] : memref<16xf32>
    %1 = arith.addf %0, %arg2 : f32
    memref.store %1, %collapse_shape[%c0] : memref<16xf32>
    %2 = memref.atomic_rmw addf %arg2, %collapse_shape[%c4] : (f32, memref<16xf32>) -> f32
    return %collapse_shape : memref<16xf32>
  }
  func.func @transfer_read_write(%arg0: memref<?xf32, 1>, %arg1: index) {
    %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
    %cst = arith.constant 0.000000e+00 : f32
    %0 = vector.transfer_read %memspacecast[%arg1], %cst : memref<?xf32>, vector<4xf32>
    vector.transfer_write %0, %memspacecast[%arg1] : vector<4xf32>, memref<?xf32>
    return
  }
  func.func @transfer_read_write_tensor(%arg0: tensor<?xf32>, %arg1: index) -> tensor<?xf32> {
    %cst = arith.constant 0.000000e+00 : f32
    %0 = vector.transfer_read %arg0[%arg1], %cst : tensor<?xf32>, vector<4xf32>
    %1 = vector.transfer_write %0, %arg0[%arg1] : vector<4xf32>, tensor<?xf32>
    return %1 : tensor<?xf32>
  }
  func.func @vector_load_store(%arg0: memref<?xf32, 1>, %arg1: index) {
    %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
    %0 = vector.load %memspacecast[%arg1] : memref<?xf32>, vector<4xf32>
    vector.store %0, %memspacecast[%arg1] : memref<?xf32>, vector<4xf32>
    return
  }
  func.func @masked_load_store(%arg0: memref<?xf32, 1>, %arg1: index) {
    %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
    %cst = arith.constant dense<[true, true, false, false]> : vector<4xi1>
    %cst_0 = arith.constant dense<0.000000e+00> : vector<4xf32>
    %0 = vector.maskedload %memspacecast[%arg1], %cst, %cst_0 : memref<?xf32>, vector<4xi1>, vector<4xf32> into vector<4xf32>
    vector.maskedstore %memspacecast[%arg1], %cst, %0 : memref<?xf32>, vector<4xi1>, vector<4xf32>
    return
  }
  func.func @gather_scatter(%arg0: memref<?xf32, 1>, %arg1: index) {
    %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
    %c0 = arith.constant 0 : index
    %cst = arith.constant dense<[0, 1, 2, 3]> : vector<4xindex>
    %cst_0 = arith.constant dense<true> : vector<4xi1>
    %cst_1 = arith.constant dense<0.000000e+00> : vector<4xf32>
    %0 = vector.gather %memspacecast[%c0] [%cst], %cst_0, %cst_1 : memref<?xf32>, vector<4xindex>, vector<4xi1>, vector<4xf32> into vector<4xf32>
    vector.scatter %memspacecast[%c0] [%cst], %cst_0, %0 : memref<?xf32>, vector<4xindex>, vector<4xi1>, vector<4xf32>
    return
  }
  func.func @expandload_compressstore(%arg0: memref<?xf32, 1>, %arg1: index) {
    %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
    %cst = arith.constant dense<[true, true, false, false]> : vector<4xi1>
    %cst_0 = arith.constant dense<0.000000e+00> : vector<4xf32>
    %0 = vector.expandload %memspacecast[%arg1], %cst, %cst_0 : memref<?xf32>, vector<4xi1>, vector<4xf32> into vector<4xf32>
    vector.compressstore %memspacecast[%arg1], %cst, %0 : memref<?xf32>, vector<4xi1>, vector<4xf32>
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1)[s0] -> (d1 * s0 + d0)>
#map1 = affine_map<(d0, d1) -> (d1, d0)>
#map2 = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32, 1>, index) -> (), sym_name = "load_store"}> ({
  ^bb0(%arg37: memref<?xf32, 1>, %arg38: index):
    %59 = "memref.memory_space_cast"(%arg37) : (memref<?xf32, 1>) -> memref<?xf32>
    %60 = "memref.load"(%59, %arg38) : (memref<?xf32>, index) -> f32
    "memref.store"(%60, %59, %arg38) : (f32, memref<?xf32>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32, 1>, index) -> (), sym_name = "load_store_unfoldable"}> ({
  ^bb0(%arg35: memref<?xf32, 1>, %arg36: index):
    %57 = "memref.memory_space_cast"(%arg35) : (memref<?xf32, 1>) -> memref<?xf32, 2>
    %58 = "memref.load"(%57, %arg36) : (memref<?xf32, 2>, index) -> f32
    "memref.store"(%58, %57, %arg36) : (f32, memref<?xf32, 2>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<2xf32, 1>, memref<*xf32, 1>) -> (memref<*xf32>, memref<3x2xf32>), sym_name = "cast"}> ({
  ^bb0(%arg33: memref<2xf32, 1>, %arg34: memref<*xf32, 1>):
    %53 = "memref.memory_space_cast"(%arg33) : (memref<2xf32, 1>) -> memref<2xf32>
    %54 = "memref.cast"(%53) : (memref<2xf32>) -> memref<*xf32>
    %55 = "memref.memory_space_cast"(%arg34) : (memref<*xf32, 1>) -> memref<*xf32>
    %56 = "memref.cast"(%55) : (memref<*xf32>) -> memref<3x2xf32>
    "func.return"(%54, %56) : (memref<*xf32>, memref<3x2xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xi8, 1>, index, index) -> memref<?x?xi8>, sym_name = "view"}> ({
  ^bb0(%arg30: memref<?xi8, 1>, %arg31: index, %arg32: index):
    %50 = "memref.memory_space_cast"(%arg30) : (memref<?xi8, 1>) -> memref<?xi8>
    %51 = "arith.constant"() <{value = 100 : index}> : () -> index
    %52 = "memref.view"(%50, %arg31, %arg32, %51) : (memref<?xi8>, index, index, index) -> memref<?x?xi8>
    "func.return"(%52) : (memref<?x?xi8>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?xf32, 1>, index) -> memref<8x2xf32, strided<[?, 2], offset: ?>>, sym_name = "subview"}> ({
  ^bb0(%arg28: memref<?x?xf32, 1>, %arg29: index):
    %48 = "memref.memory_space_cast"(%arg28) : (memref<?x?xf32, 1>) -> memref<?x?xf32>
    %49 = "memref.subview"(%48) <{operandSegmentSizes = array<i32: 1, 0, 0, 0>, static_offsets = array<i64: 4, 2>, static_sizes = array<i64: 8, 2>, static_strides = array<i64: 3, 2>}> : (memref<?x?xf32>) -> memref<8x2xf32, strided<[?, 2], offset: ?>>
    "func.return"(%49) : (memref<8x2xf32, strided<[?, 2], offset: ?>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32, 1>, index) -> memref<10x?xf32, strided<[?, 1], offset: ?>>, sym_name = "reinterpret_cast"}> ({
  ^bb0(%arg26: memref<?xf32, 1>, %arg27: index):
    %44 = "memref.memory_space_cast"(%arg26) : (memref<?xf32, 1>) -> memref<?xf32>
    %45 = "arith.constant"() <{value = 0 : index}> : () -> index
    %46 = "arith.constant"() <{value = 10 : index}> : () -> index
    %47 = "memref.reinterpret_cast"(%44, %45, %46, %46) <{operandSegmentSizes = array<i32: 1, 1, 1, 1>, static_offsets = array<i64: -9223372036854775808>, static_sizes = array<i64: 10, -9223372036854775808>, static_strides = array<i64: -9223372036854775808, 1>}> : (memref<?xf32>, index, index, index) -> memref<10x?xf32, strided<[?, 1], offset: ?>>
    "func.return"(%47) : (memref<10x?xf32, strided<[?, 1], offset: ?>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?xf32, 1>, memref<1xindex>) -> memref<?xf32>, sym_name = "reshape"}> ({
  ^bb0(%arg24: memref<?x?xf32, 1>, %arg25: memref<1xindex>):
    %42 = "memref.memory_space_cast"(%arg24) : (memref<?x?xf32, 1>) -> memref<?x?xf32>
    %43 = "memref.reshape"(%42, %arg25) : (memref<?x?xf32>, memref<1xindex>) -> memref<?xf32>
    "func.return"(%43) : (memref<?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?xf32, 1>, memref<?xindex>) -> memref<*xf32>, sym_name = "reshape_unranked"}> ({
  ^bb0(%arg22: memref<?x?xf32, 1>, %arg23: memref<?xindex>):
    %40 = "memref.memory_space_cast"(%arg22) : (memref<?x?xf32, 1>) -> memref<?x?xf32>
    %41 = "memref.reshape"(%40, %arg23) : (memref<?x?xf32>, memref<?xindex>) -> memref<*xf32>
    "func.return"(%41) : (memref<*xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<12xf32, 1>) -> memref<3x4xf32>, sym_name = "expand_shape"}> ({
  ^bb0(%arg21: memref<12xf32, 1>):
    %38 = "memref.memory_space_cast"(%arg21) : (memref<12xf32, 1>) -> memref<12xf32>
    %39 = "memref.expand_shape"(%38) <{reassociation = [[0, 1]], static_output_shape = array<i64: 3, 4>}> : (memref<12xf32>) -> memref<3x4xf32>
    "func.return"(%39) : (memref<3x4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<3x4xf32, 1>) -> memref<12xf32>, sym_name = "collapse_shape"}> ({
  ^bb0(%arg20: memref<3x4xf32, 1>):
    %36 = "memref.memory_space_cast"(%arg20) : (memref<3x4xf32, 1>) -> memref<3x4xf32>
    %37 = "memref.collapse_shape"(%36) <{reassociation = [[0, 1]]}> : (memref<3x4xf32>) -> memref<12xf32>
    "func.return"(%37) : (memref<12xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?xf32, 1>) -> memref<?x?xf32, #map>, sym_name = "transpose"}> ({
  ^bb0(%arg19: memref<?x?xf32, 1>):
    %34 = "memref.memory_space_cast"(%arg19) : (memref<?x?xf32, 1>) -> memref<?x?xf32>
    %35 = "memref.transpose"(%34) <{permutation = #map1}> : (memref<?x?xf32>) -> memref<?x?xf32, #map>
    "func.return"(%35) : (memref<?x?xf32, #map>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32, 1>, index, f32) -> f32, sym_name = "atomic_rmw"}> ({
  ^bb0(%arg16: memref<?xf32, 1>, %arg17: index, %arg18: f32):
    %32 = "memref.memory_space_cast"(%arg16) : (memref<?xf32, 1>) -> memref<?xf32>
    %33 = "memref.atomic_rmw"(%arg18, %32, %arg17) <{kind = 0 : i64}> : (f32, memref<?xf32>, index) -> f32
    "func.return"(%33) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32, 1>) -> memref<?xf32>, sym_name = "assume_alignment"}> ({
  ^bb0(%arg15: memref<?xf32, 1>):
    %30 = "memref.memory_space_cast"(%arg15) : (memref<?xf32, 1>) -> memref<?xf32>
    %31 = "memref.assume_alignment"(%30) <{alignment = 16 : i32}> : (memref<?xf32>) -> memref<?xf32>
    "func.return"(%31) : (memref<?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<4x4xf32, 1>, index, f32) -> memref<16xf32>, sym_name = "op_with_cast_sequence"}> ({
  ^bb0(%arg12: memref<4x4xf32, 1>, %arg13: index, %arg14: f32):
    %22 = "memref.memory_space_cast"(%arg12) : (memref<4x4xf32, 1>) -> memref<4x4xf32>
    %23 = "arith.constant"() <{value = 0 : index}> : () -> index
    %24 = "arith.constant"() <{value = 4 : index}> : () -> index
    %25 = "memref.expand_shape"(%22) <{reassociation = [[0], [1, 2]], static_output_shape = array<i64: 4, 2, 2>}> : (memref<4x4xf32>) -> memref<4x2x2xf32>
    %26 = "memref.collapse_shape"(%25) <{reassociation = [[0, 1, 2]]}> : (memref<4x2x2xf32>) -> memref<16xf32>
    %27 = "memref.load"(%26, %23) : (memref<16xf32>, index) -> f32
    %28 = "arith.addf"(%27, %arg14) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "memref.store"(%28, %26, %23) : (f32, memref<16xf32>, index) -> ()
    %29 = "memref.atomic_rmw"(%arg14, %26, %24) <{kind = 0 : i64}> : (f32, memref<16xf32>, index) -> f32
    "func.return"(%26) : (memref<16xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32, 1>, index) -> (), sym_name = "transfer_read_write"}> ({
  ^bb0(%arg10: memref<?xf32, 1>, %arg11: index):
    %19 = "memref.memory_space_cast"(%arg10) : (memref<?xf32, 1>) -> memref<?xf32>
    %20 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %21 = "vector.transfer_read"(%19, %arg11, %20) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map2}> : (memref<?xf32>, index, f32) -> vector<4xf32>
    "vector.transfer_write"(%21, %19, %arg11) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map2}> : (vector<4xf32>, memref<?xf32>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xf32>, index) -> tensor<?xf32>, sym_name = "transfer_read_write_tensor"}> ({
  ^bb0(%arg8: tensor<?xf32>, %arg9: index):
    %16 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %17 = "vector.transfer_read"(%arg8, %arg9, %16) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map2}> : (tensor<?xf32>, index, f32) -> vector<4xf32>
    %18 = "vector.transfer_write"(%17, %arg8, %arg9) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map2}> : (vector<4xf32>, tensor<?xf32>, index) -> tensor<?xf32>
    "func.return"(%18) : (tensor<?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32, 1>, index) -> (), sym_name = "vector_load_store"}> ({
  ^bb0(%arg6: memref<?xf32, 1>, %arg7: index):
    %14 = "memref.memory_space_cast"(%arg6) : (memref<?xf32, 1>) -> memref<?xf32>
    %15 = "vector.load"(%14, %arg7) : (memref<?xf32>, index) -> vector<4xf32>
    "vector.store"(%15, %14, %arg7) : (vector<4xf32>, memref<?xf32>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32, 1>, index) -> (), sym_name = "masked_load_store"}> ({
  ^bb0(%arg4: memref<?xf32, 1>, %arg5: index):
    %10 = "memref.memory_space_cast"(%arg4) : (memref<?xf32, 1>) -> memref<?xf32>
    %11 = "arith.constant"() <{value = dense<[true, true, false, false]> : vector<4xi1>}> : () -> vector<4xi1>
    %12 = "arith.constant"() <{value = dense<0.000000e+00> : vector<4xf32>}> : () -> vector<4xf32>
    %13 = "vector.maskedload"(%10, %arg5, %11, %12) : (memref<?xf32>, index, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
    "vector.maskedstore"(%10, %arg5, %11, %13) : (memref<?xf32>, index, vector<4xi1>, vector<4xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32, 1>, index) -> (), sym_name = "gather_scatter"}> ({
  ^bb0(%arg2: memref<?xf32, 1>, %arg3: index):
    %4 = "memref.memory_space_cast"(%arg2) : (memref<?xf32, 1>) -> memref<?xf32>
    %5 = "arith.constant"() <{value = 0 : index}> : () -> index
    %6 = "arith.constant"() <{value = dense<[0, 1, 2, 3]> : vector<4xindex>}> : () -> vector<4xindex>
    %7 = "arith.constant"() <{value = dense<true> : vector<4xi1>}> : () -> vector<4xi1>
    %8 = "arith.constant"() <{value = dense<0.000000e+00> : vector<4xf32>}> : () -> vector<4xf32>
    %9 = "vector.gather"(%4, %5, %6, %7, %8) : (memref<?xf32>, index, vector<4xindex>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
    "vector.scatter"(%4, %5, %6, %7, %9) : (memref<?xf32>, index, vector<4xindex>, vector<4xi1>, vector<4xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32, 1>, index) -> (), sym_name = "expandload_compressstore"}> ({
  ^bb0(%arg0: memref<?xf32, 1>, %arg1: index):
    %0 = "memref.memory_space_cast"(%arg0) : (memref<?xf32, 1>) -> memref<?xf32>
    %1 = "arith.constant"() <{value = dense<[true, true, false, false]> : vector<4xi1>}> : () -> vector<4xi1>
    %2 = "arith.constant"() <{value = dense<0.000000e+00> : vector<4xf32>}> : () -> vector<4xf32>
    %3 = "vector.expandload"(%0, %arg1, %1, %2) : (memref<?xf32>, index, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
    "vector.compressstore"(%0, %arg1, %1, %3) : (memref<?xf32>, index, vector<4xi1>, vector<4xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept memref_dialect_cover_2 {
            input: r#"func.func private @printMemrefF32(memref<*xf32>)

func.func @matmul(%A: memref<?x?xf32>, %B: memref<?x?xf32>) -> (memref<?x?xf32>) {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %f0 = arith.constant 0.0 : f32
  %x = memref.dim %A, %c0 : memref<?x?xf32>
  %y = memref.dim %B, %c1 : memref<?x?xf32>
  %C = memref.alloc(%x, %y) : memref<?x?xf32>
  linalg.fill ins(%f0 : f32) outs(%C : memref<?x?xf32>)
  linalg.matmul ins(%A, %B: memref<?x?xf32>, memref<?x?xf32>)
                outs(%C: memref<?x?xf32>)
  return %C : memref<?x?xf32>
}

func.func @matvec(%A: memref<?x?xf32>, %B: memref<?x?xf32>) -> (memref<?x?xf32>) {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %f0 = arith.constant 0.0 : f32
  %m = memref.dim %A, %c0 : memref<?x?xf32>
  %x = memref.dim %A, %c1 : memref<?x?xf32>
  %n = memref.dim %B, %c1 : memref<?x?xf32>
  %C = memref.alloc(%m, %n) : memref<?x?xf32>
  linalg.fill ins(%f0 : f32) outs(%C : memref<?x?xf32>)
  scf.for %i = %c0 to %n step %c1 {
    %b = memref.subview %B[0, %i][%x, 1][1, 1] : memref<?x?xf32> to memref<?xf32, strided<[?], offset: ?>>
    %c = memref.subview %C[0, %i][%m, 1][1, 1] : memref<?x?xf32> to memref<?xf32, strided<[?], offset: ?>>
    linalg.matvec ins(%A, %b: memref<?x?xf32>, memref<?xf32, strided<[?], offset: ?>>)
                  outs(%c: memref<?xf32, strided<[?], offset: ?>>)
  }
  return %C : memref<?x?xf32>
}

func.func @main() {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %m = arith.constant 5 : index
  %x = arith.constant 3 : index
  %n = arith.constant 2 : index
  %val1 = arith.constant 13.0 : f32
  %val2 = arith.constant 17.0 : f32
  %A = memref.alloc(%m, %x) : memref<?x?xf32>
  %B = memref.alloc(%x, %n) : memref<?x?xf32>
  linalg.fill ins(%val1 : f32) outs(%A : memref<?x?xf32>)
  linalg.fill ins(%val2 : f32) outs(%B : memref<?x?xf32>)
  memref.store %val1, %B[%c0, %c0] : memref<?x?xf32>
  %C1 = call @matmul(%A, %B) : (memref<?x?xf32>, memref<?x?xf32>) -> memref<?x?xf32>
  %C2 = call @matvec(%A, %B) : (memref<?x?xf32>, memref<?x?xf32>) -> memref<?x?xf32>
  scf.for %i = %c0 to %m step %c1 {
    scf.for %j = %c0 to %n step %c1 {
      %e1 = memref.load %C1[%i, %j] : memref<?x?xf32>
      %e2 = memref.load %C2[%i, %j] : memref<?x?xf32>
      %c = arith.cmpf oeq, %e1, %e2 : f32
      cf.assert %c, "Matmul does not produce same output as matvec"
    }
  }
  %C2_ = memref.cast %C2 : memref<?x?xf32> to memref<*xf32>
  call @printMemrefF32(%C2_) : (memref<*xf32>) -> ()
  memref.dealloc %C1 : memref<?x?xf32>
  memref.dealloc %C2 : memref<?x?xf32>
  return
}
"#,
            custom: r#"module {
  func.func private @printMemrefF32(memref<*xf32>)
  func.func @matmul(%arg0: memref<?x?xf32>, %arg1: memref<?x?xf32>) -> memref<?x?xf32> {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %cst = arith.constant 0.000000e+00 : f32
    %dim = memref.dim %arg0, %c0 : memref<?x?xf32>
    %dim_0 = memref.dim %arg1, %c1 : memref<?x?xf32>
    %alloc = memref.alloc(%dim, %dim_0) : memref<?x?xf32>
    linalg.fill ins(%cst : f32) outs(%alloc : memref<?x?xf32>)
    linalg.matmul ins(%arg0, %arg1 : memref<?x?xf32>, memref<?x?xf32>) outs(%alloc : memref<?x?xf32>)
    return %alloc : memref<?x?xf32>
  }
  func.func @matvec(%arg0: memref<?x?xf32>, %arg1: memref<?x?xf32>) -> memref<?x?xf32> {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %cst = arith.constant 0.000000e+00 : f32
    %dim = memref.dim %arg0, %c0 : memref<?x?xf32>
    %dim_0 = memref.dim %arg0, %c1 : memref<?x?xf32>
    %dim_1 = memref.dim %arg1, %c1 : memref<?x?xf32>
    %alloc = memref.alloc(%dim, %dim_1) : memref<?x?xf32>
    linalg.fill ins(%cst : f32) outs(%alloc : memref<?x?xf32>)
    scf.for %arg2 = %c0 to %dim_1 step %c1 {
      %subview = memref.subview %arg1[0, %arg2] [%dim_0, 1] [1, 1] : memref<?x?xf32> to memref<?xf32, strided<[?], offset: ?>>
      %subview_2 = memref.subview %alloc[0, %arg2] [%dim, 1] [1, 1] : memref<?x?xf32> to memref<?xf32, strided<[?], offset: ?>>
      linalg.matvec ins(%arg0, %subview : memref<?x?xf32>, memref<?xf32, strided<[?], offset: ?>>) outs(%subview_2 : memref<?xf32, strided<[?], offset: ?>>)
    }
    return %alloc : memref<?x?xf32>
  }
  func.func @main() {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c5 = arith.constant 5 : index
    %c3 = arith.constant 3 : index
    %c2 = arith.constant 2 : index
    %cst = arith.constant 1.300000e+01 : f32
    %cst_0 = arith.constant 1.700000e+01 : f32
    %alloc = memref.alloc(%c5, %c3) : memref<?x?xf32>
    %alloc_1 = memref.alloc(%c3, %c2) : memref<?x?xf32>
    linalg.fill ins(%cst : f32) outs(%alloc : memref<?x?xf32>)
    linalg.fill ins(%cst_0 : f32) outs(%alloc_1 : memref<?x?xf32>)
    memref.store %cst, %alloc_1[%c0, %c0] : memref<?x?xf32>
    %0 = call @matmul(%alloc, %alloc_1) : (memref<?x?xf32>, memref<?x?xf32>) -> memref<?x?xf32>
    %1 = call @matvec(%alloc, %alloc_1) : (memref<?x?xf32>, memref<?x?xf32>) -> memref<?x?xf32>
    scf.for %arg0 = %c0 to %c5 step %c1 {
      scf.for %arg1 = %c0 to %c2 step %c1 {
        %2 = memref.load %0[%arg0, %arg1] : memref<?x?xf32>
        %3 = memref.load %1[%arg0, %arg1] : memref<?x?xf32>
        %4 = arith.cmpf oeq, %2, %3 : f32
        cf.assert %4, "Matmul does not produce same output as matvec"
      }
    }
    %cast = memref.cast %1 : memref<?x?xf32> to memref<*xf32>
    call @printMemrefF32(%cast) : (memref<*xf32>) -> ()
    memref.dealloc %0 : memref<?x?xf32>
    memref.dealloc %1 : memref<?x?xf32>
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
#map3 = affine_map<(d0, d1) -> (d0, d1)>
#map4 = affine_map<(d0, d1) -> (d1)>
#map5 = affine_map<(d0, d1) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<*xf32>) -> (), sym_name = "printMemrefF32", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?xf32>, memref<?x?xf32>) -> memref<?x?xf32>, sym_name = "matmul"}> ({
  ^bb0(%arg14: memref<?x?xf32>, %arg15: memref<?x?xf32>):
    %26 = "arith.constant"() <{value = 0 : index}> : () -> index
    %27 = "arith.constant"() <{value = 1 : index}> : () -> index
    %28 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %29 = "memref.dim"(%arg14, %26) : (memref<?x?xf32>, index) -> index
    %30 = "memref.dim"(%arg15, %27) : (memref<?x?xf32>, index) -> index
    %31 = "memref.alloc"(%29, %30) <{operandSegmentSizes = array<i32: 2, 0>}> : (index, index) -> memref<?x?xf32>
    "linalg.fill"(%28, %31) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg19: f32, %arg20: f32):
      "linalg.yield"(%arg19) : (f32) -> ()
    }) : (f32, memref<?x?xf32>) -> ()
    "linalg.matmul"(%arg14, %arg15, %31) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg16: f32, %arg17: f32, %arg18: f32):
      %32 = "arith.mulf"(%arg16, %arg17) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %33 = "arith.addf"(%arg18, %32) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%33) : (f32) -> ()
    }) : (memref<?x?xf32>, memref<?x?xf32>, memref<?x?xf32>) -> ()
    "func.return"(%31) : (memref<?x?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?xf32>, memref<?x?xf32>) -> memref<?x?xf32>, sym_name = "matvec"}> ({
  ^bb0(%arg6: memref<?x?xf32>, %arg7: memref<?x?xf32>):
    %15 = "arith.constant"() <{value = 0 : index}> : () -> index
    %16 = "arith.constant"() <{value = 1 : index}> : () -> index
    %17 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %18 = "memref.dim"(%arg6, %15) : (memref<?x?xf32>, index) -> index
    %19 = "memref.dim"(%arg6, %16) : (memref<?x?xf32>, index) -> index
    %20 = "memref.dim"(%arg7, %16) : (memref<?x?xf32>, index) -> index
    %21 = "memref.alloc"(%18, %20) <{operandSegmentSizes = array<i32: 2, 0>}> : (index, index) -> memref<?x?xf32>
    "linalg.fill"(%17, %21) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg12: f32, %arg13: f32):
      "linalg.yield"(%arg12) : (f32) -> ()
    }) : (f32, memref<?x?xf32>) -> ()
    "scf.for"(%15, %20, %16) ({
    ^bb0(%arg8: index):
      %22 = "memref.subview"(%arg7, %arg8, %19) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>, static_offsets = array<i64: 0, -9223372036854775808>, static_sizes = array<i64: -9223372036854775808, 1>, static_strides = array<i64: 1, 1>}> : (memref<?x?xf32>, index, index) -> memref<?xf32, strided<[?], offset: ?>>
      %23 = "memref.subview"(%21, %arg8, %18) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>, static_offsets = array<i64: 0, -9223372036854775808>, static_sizes = array<i64: -9223372036854775808, 1>, static_strides = array<i64: 1, 1>}> : (memref<?x?xf32>, index, index) -> memref<?xf32, strided<[?], offset: ?>>
      "linalg.matvec"(%arg6, %22, %23) <{operandSegmentSizes = array<i32: 2, 1>}> ({
      ^bb0(%arg9: f32, %arg10: f32, %arg11: f32):
        %24 = "arith.mulf"(%arg9, %arg10) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
        %25 = "arith.addf"(%arg11, %24) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
        "linalg.yield"(%25) : (f32) -> ()
      }) {linalg.memoized_indexing_maps = [#map3, #map4, #map5]} : (memref<?x?xf32>, memref<?xf32, strided<[?], offset: ?>>, memref<?xf32, strided<[?], offset: ?>>) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"(%21) : (memref<?x?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 5 : index}> : () -> index
    %3 = "arith.constant"() <{value = 3 : index}> : () -> index
    %4 = "arith.constant"() <{value = 2 : index}> : () -> index
    %5 = "arith.constant"() <{value = 1.300000e+01 : f32}> : () -> f32
    %6 = "arith.constant"() <{value = 1.700000e+01 : f32}> : () -> f32
    %7 = "memref.alloc"(%2, %3) <{operandSegmentSizes = array<i32: 2, 0>}> : (index, index) -> memref<?x?xf32>
    %8 = "memref.alloc"(%3, %4) <{operandSegmentSizes = array<i32: 2, 0>}> : (index, index) -> memref<?x?xf32>
    "linalg.fill"(%5, %7) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32):
      "linalg.yield"(%arg4) : (f32) -> ()
    }) : (f32, memref<?x?xf32>) -> ()
    "linalg.fill"(%6, %8) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32):
      "linalg.yield"(%arg2) : (f32) -> ()
    }) : (f32, memref<?x?xf32>) -> ()
    "memref.store"(%5, %8, %0, %0) : (f32, memref<?x?xf32>, index, index) -> ()
    %9 = "func.call"(%7, %8) <{callee = @matmul}> : (memref<?x?xf32>, memref<?x?xf32>) -> memref<?x?xf32>
    %10 = "func.call"(%7, %8) <{callee = @matvec}> : (memref<?x?xf32>, memref<?x?xf32>) -> memref<?x?xf32>
    "scf.for"(%0, %2, %1) ({
    ^bb0(%arg0: index):
      "scf.for"(%0, %4, %1) ({
      ^bb0(%arg1: index):
        %12 = "memref.load"(%9, %arg0, %arg1) : (memref<?x?xf32>, index, index) -> f32
        %13 = "memref.load"(%10, %arg0, %arg1) : (memref<?x?xf32>, index, index) -> f32
        %14 = "arith.cmpf"(%12, %13) <{fastmath = #arith.fastmath<none>, predicate = 1 : i64}> : (f32, f32) -> i1
        "cf.assert"(%14) <{msg = "Matmul does not produce same output as matvec"}> : (i1) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    %11 = "memref.cast"(%10) : (memref<?x?xf32>) -> memref<*xf32>
    "func.call"(%11) <{callee = @printMemrefF32}> : (memref<*xf32>) -> ()
    "memref.dealloc"(%9) : (memref<?x?xf32>) -> ()
    "memref.dealloc"(%10) : (memref<?x?xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept memref_dialect_cover_3 {
            input: r#"// Round trip test for xevm.truncf followed by xevm.extf.
// Each of the 16 lanes owns a vector<16xf16>, truncates it to f8 (E4M3FN) with
// xevm.truncf and extends it back to f16 with xevm.extf. The integers 1..16 are
// exactly representable in f8E4M3FN, so the round trip must reproduce the input.
module @roundtrip attributes {gpu.container_module} {

  gpu.module @kernel {
    gpu.func @truncf_extf_roundtrip(%ptr: !llvm.ptr<1>) kernel {
      // Each lane processes 16 contiguous f16 values: lane L owns [L*16, L*16+16).
      %lane = gpu.lane_id
      %lane_i64 = arith.index_cast %lane : index to i64
      %c16 = arith.constant 16 : i64
      %offset = arith.muli %lane_i64, %c16 : i64
      %lane_ptr = llvm.getelementptr %ptr[%offset]
          : (!llvm.ptr<1>, i64) -> !llvm.ptr<1>, f16
      %vec = llvm.load %lane_ptr : !llvm.ptr<1> -> vector<16xf16>
      // f16 -> f8 (E4M3FN) -> f16 round trip.
      %trunc = xevm.truncf %vec { src_etype = f16, dst_etype = f8 }
          : (vector<16xf16>) -> vector<16xi8>
      %ext = xevm.extf %trunc { src_etype = f8, dst_etype = f16 }
          : (vector<16xi8>) -> vector<16xf16>
      llvm.store %ext, %lane_ptr : vector<16xf16>, !llvm.ptr<1>
      gpu.return
    }
  }

  func.func @test(%src : memref<16x16xf16>) -> memref<16x16xf16> attributes {llvm.emit_c_interface} {
    %c1 = arith.constant 1 : index
    %c16 = arith.constant 16 : index
    %memref_0 = gpu.alloc() : memref<16x16xf16>
    gpu.memcpy %memref_0, %src : memref<16x16xf16>, memref<16x16xf16>
    %0 = memref.extract_aligned_pointer_as_index %memref_0 : memref<16x16xf16> -> index
    %1 = arith.index_cast %0 : index to i64
    %2 = llvm.inttoptr %1 : i64 to !llvm.ptr
    %src_casted = llvm.addrspacecast %2 : !llvm.ptr to !llvm.ptr<1>
    gpu.launch_func @kernel::@truncf_extf_roundtrip blocks in (%c1, %c1, %c1) threads in (%c16, %c1, %c1)
        args(%src_casted : !llvm.ptr<1>)
    %dst = memref.alloc() : memref<16x16xf16>
    gpu.memcpy %dst, %memref_0 : memref<16x16xf16>, memref<16x16xf16>
    gpu.dealloc %memref_0 : memref<16x16xf16>
    return %dst : memref<16x16xf16>
  }

  func.func @main() attributes {llvm.emit_c_interface} {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c16 = arith.constant 16 : index
    %c1_i32 = arith.constant 1 : i32

    // Fill row L with the value (L + 1), exactly representable in f8E4M3FN.
    %A = memref.alloc() : memref<16x16xf16>
    scf.for %i = %c0 to %c16 step %c1 {
      %i_i32 = arith.index_cast %i : index to i32
      %v_i32 = arith.addi %i_i32, %c1_i32 : i32
      %v = arith.sitofp %v_i32 : i32 to f16
      scf.for %j = %c0 to %c16 step %c1 {
        memref.store %v, %A[%i, %j] : memref<16x16xf16>
      }
    }

    %B = call @test(%A) : (memref<16x16xf16>) -> memref<16x16xf16>

    // Convert the f16 result to f32 so it can be printed with printMemrefF32.
    %Bf32 = memref.alloc() : memref<16x16xf32>
    scf.for %i = %c0 to %c16 step %c1 {
      scf.for %j = %c0 to %c16 step %c1 {
        %v = memref.load %B[%i, %j] : memref<16x16xf16>
        %vf = arith.extf %v : f16 to f32
        memref.store %vf, %Bf32[%i, %j] : memref<16x16xf32>
      }
    }
    %B_cast = memref.cast %Bf32 : memref<16x16xf32> to memref<*xf32>
    call @printMemrefF32(%B_cast) : (memref<*xf32>) -> ()

    memref.dealloc %A : memref<16x16xf16>
    memref.dealloc %B : memref<16x16xf16>
    memref.dealloc %Bf32 : memref<16x16xf32>
    return
  }
  func.func private @printMemrefF32(%ptr : memref<*xf32>) attributes { llvm.emit_c_interface }
}
"#,
            custom: r#"module @roundtrip attributes {gpu.container_module} {
  gpu.module @kernel {
    gpu.func @truncf_extf_roundtrip(%arg0: !llvm.ptr<1>) kernel {
      %0 = gpu.lane_id
      %1 = arith.index_cast %0 : index to i64
      %c16_i64 = arith.constant 16 : i64
      %2 = arith.muli %1, %c16_i64 : i64
      %3 = llvm.getelementptr %arg0[%2] : (!llvm.ptr<1>, i64) -> !llvm.ptr<1>, f16
      %4 = llvm.load %3 : !llvm.ptr<1> -> vector<16xf16>
      %5 = xevm.truncf %4 {src_etype = f16, dst_etype = f8} : (vector<16xf16>) -> vector<16xi8>
      %6 = xevm.extf %5 {src_etype = f8, dst_etype = f16} : (vector<16xi8>) -> vector<16xf16>
      llvm.store %6, %3 : vector<16xf16>, !llvm.ptr<1>
      gpu.return
    }
  }
  func.func @test(%arg0: memref<16x16xf16>) -> memref<16x16xf16> attributes {llvm.emit_c_interface} {
    %c1 = arith.constant 1 : index
    %c16 = arith.constant 16 : index
    %memref = gpu.alloc  () : memref<16x16xf16>
    gpu.memcpy  %memref, %arg0 : memref<16x16xf16>, memref<16x16xf16>
    %intptr = memref.extract_aligned_pointer_as_index %memref : memref<16x16xf16> -> index
    %0 = arith.index_cast %intptr : index to i64
    %1 = llvm.inttoptr %0 : i64 to !llvm.ptr
    %2 = llvm.addrspacecast %1 : !llvm.ptr to !llvm.ptr<1>
    gpu.launch_func  @kernel::@truncf_extf_roundtrip blocks in (%c1, %c1, %c1) threads in (%c16, %c1, %c1)  args(%2 : !llvm.ptr<1>)
    %alloc = memref.alloc() : memref<16x16xf16>
    gpu.memcpy  %alloc, %memref : memref<16x16xf16>, memref<16x16xf16>
    gpu.dealloc  %memref : memref<16x16xf16>
    return %alloc : memref<16x16xf16>
  }
  func.func @main() attributes {llvm.emit_c_interface} {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c16 = arith.constant 16 : index
    %c1_i32 = arith.constant 1 : i32
    %alloc = memref.alloc() : memref<16x16xf16>
    scf.for %arg0 = %c0 to %c16 step %c1 {
      %1 = arith.index_cast %arg0 : index to i32
      %2 = arith.addi %1, %c1_i32 : i32
      %3 = arith.sitofp %2 : i32 to f16
      scf.for %arg1 = %c0 to %c16 step %c1 {
        memref.store %3, %alloc[%arg0, %arg1] : memref<16x16xf16>
      }
    }
    %0 = call @test(%alloc) : (memref<16x16xf16>) -> memref<16x16xf16>
    %alloc_0 = memref.alloc() : memref<16x16xf32>
    scf.for %arg0 = %c0 to %c16 step %c1 {
      scf.for %arg1 = %c0 to %c16 step %c1 {
        %1 = memref.load %0[%arg0, %arg1] : memref<16x16xf16>
        %2 = arith.extf %1 : f16 to f32
        memref.store %2, %alloc_0[%arg0, %arg1] : memref<16x16xf32>
      }
    }
    %cast = memref.cast %alloc_0 : memref<16x16xf32> to memref<*xf32>
    call @printMemrefF32(%cast) : (memref<*xf32>) -> ()
    memref.dealloc %alloc : memref<16x16xf16>
    memref.dealloc %0 : memref<16x16xf16>
    memref.dealloc %alloc_0 : memref<16x16xf32>
    return
  }
  func.func private @printMemrefF32(memref<*xf32>) attributes {llvm.emit_c_interface}
}

"#,
            generic: r#""builtin.module"() <{sym_name = "roundtrip"}> ({
  "gpu.module"() <{sym_name = "kernel"}> ({
    "gpu.func"() <{function_type = (!llvm.ptr<1>) -> (), kernel}> ({
    ^bb0(%arg5: !llvm.ptr<1>):
      %21 = "gpu.lane_id"() : () -> index
      %22 = "arith.index_cast"(%21) : (index) -> i64
      %23 = "arith.constant"() <{value = 16 : i64}> : () -> i64
      %24 = "arith.muli"(%22, %23) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
      %25 = "llvm.getelementptr"(%arg5, %24) <{elem_type = f16, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr<1>, i64) -> !llvm.ptr<1>
      %26 = "llvm.load"(%25) <{ordering = 0 : i64}> : (!llvm.ptr<1>) -> vector<16xf16>
      %27 = "xevm.truncf"(%26) <{dst_etype = #xevm<dst_etype dst_etype = f8>, src_etype = #xevm<src_etype src_etype = f16>}> : (vector<16xf16>) -> vector<16xi8>
      %28 = "xevm.extf"(%27) <{dst_etype = #xevm<ext_dst_etype dst_etype = f16>, src_etype = #xevm<ext_src_etype src_etype = f8>}> : (vector<16xi8>) -> vector<16xf16>
      "llvm.store"(%28, %25) <{ordering = 0 : i64}> : (vector<16xf16>, !llvm.ptr<1>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "truncf_extf_roundtrip"} : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<16x16xf16>) -> memref<16x16xf16>, sym_name = "test"}> ({
  ^bb0(%arg4: memref<16x16xf16>):
    %13 = "arith.constant"() <{value = 1 : index}> : () -> index
    %14 = "arith.constant"() <{value = 16 : index}> : () -> index
    %15 = "gpu.alloc"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> memref<16x16xf16>
    "gpu.memcpy"(%15, %arg4) : (memref<16x16xf16>, memref<16x16xf16>) -> ()
    %16 = "memref.extract_aligned_pointer_as_index"(%15) : (memref<16x16xf16>) -> index
    %17 = "arith.index_cast"(%16) : (index) -> i64
    %18 = "llvm.inttoptr"(%17) : (i64) -> !llvm.ptr
    %19 = "llvm.addrspacecast"(%18) : (!llvm.ptr) -> !llvm.ptr<1>
    "gpu.launch_func"(%13, %13, %13, %14, %13, %13, %19) <{kernel = @kernel::@truncf_extf_roundtrip, operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 1, 0>}> : (index, index, index, index, index, index, !llvm.ptr<1>) -> ()
    %20 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<16x16xf16>
    "gpu.memcpy"(%20, %15) : (memref<16x16xf16>, memref<16x16xf16>) -> ()
    "gpu.dealloc"(%15) : (memref<16x16xf16>) -> ()
    "func.return"(%20) : (memref<16x16xf16>) -> ()
  }) {llvm.emit_c_interface} : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 16 : index}> : () -> index
    %3 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %4 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<16x16xf16>
    "scf.for"(%0, %2, %1) ({
    ^bb0(%arg2: index):
      %10 = "arith.index_cast"(%arg2) : (index) -> i32
      %11 = "arith.addi"(%10, %3) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %12 = "arith.sitofp"(%11) : (i32) -> f16
      "scf.for"(%0, %2, %1) ({
      ^bb0(%arg3: index):
        "memref.store"(%12, %4, %arg2, %arg3) : (f16, memref<16x16xf16>, index, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    %5 = "func.call"(%4) <{callee = @test}> : (memref<16x16xf16>) -> memref<16x16xf16>
    %6 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<16x16xf32>
    "scf.for"(%0, %2, %1) ({
    ^bb0(%arg0: index):
      "scf.for"(%0, %2, %1) ({
      ^bb0(%arg1: index):
        %8 = "memref.load"(%5, %arg0, %arg1) : (memref<16x16xf16>, index, index) -> f16
        %9 = "arith.extf"(%8) : (f16) -> f32
        "memref.store"(%9, %6, %arg0, %arg1) : (f32, memref<16x16xf32>, index, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    %7 = "memref.cast"(%6) : (memref<16x16xf32>) -> memref<*xf32>
    "func.call"(%7) <{callee = @printMemrefF32}> : (memref<*xf32>) -> ()
    "memref.dealloc"(%4) : (memref<16x16xf16>) -> ()
    "memref.dealloc"(%5) : (memref<16x16xf16>) -> ()
    "memref.dealloc"(%6) : (memref<16x16xf32>) -> ()
    "func.return"() : () -> ()
  }) {llvm.emit_c_interface} : () -> ()
  "func.func"() <{function_type = (memref<*xf32>) -> (), sym_name = "printMemrefF32", sym_visibility = "private"}> ({
  }) {llvm.emit_c_interface} : () -> ()
}) {gpu.container_module} : () -> ()

"#,
        }
        accept memref_dialect_cover_4 {
            input: r#"llvm.func @generic_atomic_rmw_in_alloca_scope() {
  %c1 = arith.constant 1 : index
  %alloc = memref.alloc() : memref<2x3xi32>
  memref.alloca_scope  {
    %0 = memref.generic_atomic_rmw %alloc[%c1, %c1] : memref<2x3xi32> {
    ^bb0(%arg0: i32):
      memref.atomic_yield %arg0 : i32
    }
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @generic_atomic_rmw_in_alloca_scope() {
    %c1 = arith.constant 1 : index
    %alloc = memref.alloc() : memref<2x3xi32>
    memref.alloca_scope  {
      %0 = memref.generic_atomic_rmw %alloc[%c1, %c1] : memref<2x3xi32> {
      ^bb0(%arg0: i32):
        memref.atomic_yield %arg0 : i32
      }
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "generic_atomic_rmw_in_alloca_scope", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "arith.constant"() <{value = 1 : index}> : () -> index
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2x3xi32>
    "memref.alloca_scope"() ({
      %2 = "memref.generic_atomic_rmw"(%1, %0, %0) ({
      ^bb0(%arg0: i32):
        "memref.atomic_yield"(%arg0) : (i32) -> ()
      }) : (memref<2x3xi32>, index, index) -> i32
      "memref.alloca_scope.return"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept memref_dialect_cover_5 {
            input: r#"// FIXME: Windows does not have aligned_alloc

func.func @entry() {
  // Set up memory.
  %c0 = arith.constant 0: index
  %c1 = arith.constant 1: index
  %c8 = arith.constant 8: index
  %A = memref.alloc() : memref<8xf32>
  scf.for %i = %c0 to %c8 step %c1 {
    %i32 = arith.index_cast %i : index to i32
    %fi = arith.sitofp %i32 : i32 to f32
    memref.store %fi, %A[%i] : memref<8xf32>
  }

  %d0 = arith.constant -1.0 : f32
  %Av = vector.transfer_read %A[%c0], %d0: memref<8xf32>, vector<8xf32>
  vector.print %Av : vector<8xf32>

  // Realloc with static sizes.
  %B = memref.realloc %A : memref<8xf32> to memref<10xf32>

  %c10 = arith.constant 10: index
  scf.for %i = %c8 to %c10 step %c1 {
    %i32 = arith.index_cast %i : index to i32
    %fi = arith.sitofp %i32 : i32 to f32
    memref.store %fi, %B[%i] : memref<10xf32>
  }

  %Bv = vector.transfer_read %B[%c0], %d0: memref<10xf32>, vector<10xf32>
  vector.print %Bv : vector<10xf32>

  // Realloc with dynamic sizes.
  %Bd = memref.cast %B : memref<10xf32> to memref<?xf32>
  %c13 = arith.constant 13: index
  %Cd = memref.realloc %Bd(%c13) : memref<?xf32> to memref<?xf32>
  %C = memref.cast %Cd : memref<?xf32> to memref<13xf32>

  scf.for %i = %c10 to %c13 step %c1 {
    %i32 = arith.index_cast %i : index to i32
    %fi = arith.sitofp %i32 : i32 to f32
    memref.store %fi, %C[%i] : memref<13xf32>
  }

  %Cv = vector.transfer_read %C[%c0], %d0: memref<13xf32>, vector<13xf32>
  vector.print %Cv : vector<13xf32>

  memref.dealloc %C : memref<13xf32>
  return
}
"#,
            custom: r#"module {
  func.func @entry() {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c8 = arith.constant 8 : index
    %alloc = memref.alloc() : memref<8xf32>
    scf.for %arg0 = %c0 to %c8 step %c1 {
      %5 = arith.index_cast %arg0 : index to i32
      %6 = arith.sitofp %5 : i32 to f32
      memref.store %6, %alloc[%arg0] : memref<8xf32>
    }
    %cst = arith.constant -1.000000e+00 : f32
    %0 = vector.transfer_read %alloc[%c0], %cst : memref<8xf32>, vector<8xf32>
    vector.print %0 : vector<8xf32>
    %1 = memref.realloc %alloc : memref<8xf32> to memref<10xf32>
    %c10 = arith.constant 10 : index
    scf.for %arg0 = %c8 to %c10 step %c1 {
      %5 = arith.index_cast %arg0 : index to i32
      %6 = arith.sitofp %5 : i32 to f32
      memref.store %6, %1[%arg0] : memref<10xf32>
    }
    %2 = vector.transfer_read %1[%c0], %cst : memref<10xf32>, vector<10xf32>
    vector.print %2 : vector<10xf32>
    %cast = memref.cast %1 : memref<10xf32> to memref<?xf32>
    %c13 = arith.constant 13 : index
    %3 = memref.realloc %cast(%c13) : memref<?xf32> to memref<?xf32>
    %cast_0 = memref.cast %3 : memref<?xf32> to memref<13xf32>
    scf.for %arg0 = %c10 to %c13 step %c1 {
      %5 = arith.index_cast %arg0 : index to i32
      %6 = arith.sitofp %5 : i32 to f32
      memref.store %6, %cast_0[%arg0] : memref<13xf32>
    }
    %4 = vector.transfer_read %cast_0[%c0], %cst : memref<13xf32>, vector<13xf32>
    vector.print %4 : vector<13xf32>
    memref.dealloc %cast_0 : memref<13xf32>
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "entry"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 8 : index}> : () -> index
    %3 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<8xf32>
    "scf.for"(%0, %2, %1) ({
    ^bb0(%arg2: index):
      %18 = "arith.index_cast"(%arg2) : (index) -> i32
      %19 = "arith.sitofp"(%18) : (i32) -> f32
      "memref.store"(%19, %3, %arg2) : (f32, memref<8xf32>, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    %4 = "arith.constant"() <{value = -1.000000e+00 : f32}> : () -> f32
    %5 = "vector.transfer_read"(%3, %0, %4) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<8xf32>, index, f32) -> vector<8xf32>
    "vector.print"(%5) <{punctuation = #vector.punctuation<newline>}> : (vector<8xf32>) -> ()
    %6 = "memref.realloc"(%3) : (memref<8xf32>) -> memref<10xf32>
    %7 = "arith.constant"() <{value = 10 : index}> : () -> index
    "scf.for"(%2, %7, %1) ({
    ^bb0(%arg1: index):
      %16 = "arith.index_cast"(%arg1) : (index) -> i32
      %17 = "arith.sitofp"(%16) : (i32) -> f32
      "memref.store"(%17, %6, %arg1) : (f32, memref<10xf32>, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    %8 = "vector.transfer_read"(%6, %0, %4) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<10xf32>, index, f32) -> vector<10xf32>
    "vector.print"(%8) <{punctuation = #vector.punctuation<newline>}> : (vector<10xf32>) -> ()
    %9 = "memref.cast"(%6) : (memref<10xf32>) -> memref<?xf32>
    %10 = "arith.constant"() <{value = 13 : index}> : () -> index
    %11 = "memref.realloc"(%9, %10) : (memref<?xf32>, index) -> memref<?xf32>
    %12 = "memref.cast"(%11) : (memref<?xf32>) -> memref<13xf32>
    "scf.for"(%7, %10, %1) ({
    ^bb0(%arg0: index):
      %14 = "arith.index_cast"(%arg0) : (index) -> i32
      %15 = "arith.sitofp"(%14) : (i32) -> f32
      "memref.store"(%15, %12, %arg0) : (f32, memref<13xf32>, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    %13 = "vector.transfer_read"(%12, %0, %4) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<13xf32>, index, f32) -> vector<13xf32>
    "vector.print"(%13) <{punctuation = #vector.punctuation<newline>}> : (vector<13xf32>) -> ()
    "memref.dealloc"(%12) : (memref<13xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept memref_dialect_cover_6 {
            input: r#"// Test case: Folding of memref.dim(memref.alloca(rank(%v)), %idx) -> rank(%v)
func.func @dim_of_alloca_with_dynamic_size(%arg0: memref<*xf32>) -> index {
  %0 = memref.rank %arg0 : memref<*xf32>
  %1 = memref.alloca(%0) : memref<?xindex>
  %c0 = arith.constant 0 : index
  %2 = memref.dim %1, %c0 : memref<?xindex>
  return %2 : index
}
"#,
            custom: r#"module {
  func.func @dim_of_alloca_with_dynamic_size(%arg0: memref<*xf32>) -> index {
    %0 = memref.rank %arg0 : memref<*xf32>
    %alloca = memref.alloca(%0) : memref<?xindex>
    %c0 = arith.constant 0 : index
    %dim = memref.dim %alloca, %c0 : memref<?xindex>
    return %dim : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<*xf32>) -> index, sym_name = "dim_of_alloca_with_dynamic_size"}> ({
  ^bb0(%arg0: memref<*xf32>):
    %0 = "memref.rank"(%arg0) : (memref<*xf32>) -> index
    %1 = "memref.alloca"(%0) <{operandSegmentSizes = array<i32: 1, 0>}> : (index) -> memref<?xindex>
    %2 = "arith.constant"() <{value = 0 : index}> : () -> index
    %3 = "memref.dim"(%1, %2) : (memref<?xindex>, index) -> index
    "func.return"(%3) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept memref_dialect_cover_7 {
            input: r#"func.func @alloc_and_bbarg(%arg0: memref<5xf32>, %arg1: index, %arg2: index, %arg3: index) -> f32 {
  %true = arith.constant true
  %false = arith.constant false
  %0:2 = scf.for %arg4 = %arg1 to %arg2 step %arg3 iter_args(%arg5 = %arg0, %arg6 = %false) -> (memref<5xf32>, i1) {
    %alloc = memref.alloc() : memref<5xf32>
    memref.copy %arg5, %alloc : memref<5xf32> to memref<5xf32>
    %base_buffer_0, %offset_1, %sizes_2, %strides_3 = memref.extract_strided_metadata %arg5 : memref<5xf32> -> memref<f32>, index, index, index
    %2 = bufferization.dealloc (%base_buffer_0, %alloc : memref<f32>, memref<5xf32>) if (%arg6, %true) retain (%alloc : memref<5xf32>)
    scf.yield %alloc, %2 : memref<5xf32>, i1
  }
  %1 = memref.load %0#0[%arg1] : memref<5xf32>
  %base_buffer, %offset, %sizes, %strides = memref.extract_strided_metadata %0#0 : memref<5xf32> -> memref<f32>, index, index, index
  bufferization.dealloc (%base_buffer : memref<f32>) if (%0#1)
  return %1 : f32
}
"#,
            custom: r#"module {
  func.func @alloc_and_bbarg(%arg0: memref<5xf32>, %arg1: index, %arg2: index, %arg3: index) -> f32 {
    %true = arith.constant true
    %false = arith.constant false
    %0:2 = scf.for %arg4 = %arg1 to %arg2 step %arg3 iter_args(%arg5 = %arg0, %arg6 = %false) -> (memref<5xf32>, i1) {
      %alloc = memref.alloc() : memref<5xf32>
      memref.copy %arg5, %alloc : memref<5xf32> to memref<5xf32>
      %base_buffer_0, %offset_1, %sizes_2, %strides_3 = memref.extract_strided_metadata %arg5 : memref<5xf32> -> memref<f32>, index, index, index
      %2 = bufferization.dealloc (%base_buffer_0, %alloc : memref<f32>, memref<5xf32>) if (%arg6, %true) retain (%alloc : memref<5xf32>)
      scf.yield %alloc, %2 : memref<5xf32>, i1
    }
    %1 = memref.load %0#0[%arg1] : memref<5xf32>
    %base_buffer, %offset, %sizes, %strides = memref.extract_strided_metadata %0#0 : memref<5xf32> -> memref<f32>, index, index, index
    bufferization.dealloc (%base_buffer : memref<f32>) if (%0#1)
    return %1 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<5xf32>, index, index, index) -> f32, sym_name = "alloc_and_bbarg"}> ({
  ^bb0(%arg0: memref<5xf32>, %arg1: index, %arg2: index, %arg3: index):
    %0 = "arith.constant"() <{value = true}> : () -> i1
    %1 = "arith.constant"() <{value = false}> : () -> i1
    %2:2 = "scf.for"(%arg1, %arg2, %arg3, %arg0, %1) ({
    ^bb0(%arg4: index, %arg5: memref<5xf32>, %arg6: i1):
      %5 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<5xf32>
      "memref.copy"(%arg5, %5) : (memref<5xf32>, memref<5xf32>) -> ()
      %6:4 = "memref.extract_strided_metadata"(%arg5) : (memref<5xf32>) -> (memref<f32>, index, index, index)
      %7 = "bufferization.dealloc"(%6#0, %5, %arg6, %0, %5) <{operandSegmentSizes = array<i32: 2, 2, 1>}> : (memref<f32>, memref<5xf32>, i1, i1, memref<5xf32>) -> i1
      "scf.yield"(%5, %7) : (memref<5xf32>, i1) -> ()
    }) : (index, index, index, memref<5xf32>, i1) -> (memref<5xf32>, i1)
    %3 = "memref.load"(%2#0, %arg1) : (memref<5xf32>, index) -> f32
    %4:4 = "memref.extract_strided_metadata"(%2#0) : (memref<5xf32>) -> (memref<f32>, index, index, index)
    "bufferization.dealloc"(%4#0, %2#1) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (memref<f32>, i1) -> ()
    "func.return"(%3) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify memref_rule_cover_0 {
            input: r#"#map = affine_map<(d0, d1)[s0] -> (d0 + s0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "alloc"}> ({
    %93 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1024x64xf32, 1>
    %94 = "arith.constant"() <{value = 0 : index}> : () -> index
    %95 = "arith.constant"() <{value = 1 : index}> : () -> index
    %96 = "memref.alloc"(%94, %95) <{operandSegmentSizes = array<i32: 2, 0>}> : (index, index) -> memref<?x?xf32, 1>
    %97 = "memref.alloc"(%94) <{operandSegmentSizes = array<i32: 0, 1>}> : (index) -> memref<2x4xf32, #map, 1>
    %98 = "memref.alloc"(%95, %94) <{operandSegmentSizes = array<i32: 1, 1>}> : (index, index) -> memref<2x?xf32, #map, 1>
    %99 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xi32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "alloca"}> ({
    %86 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1024x64xf32, 1>
    %87 = "arith.constant"() <{value = 0 : index}> : () -> index
    %88 = "arith.constant"() <{value = 1 : index}> : () -> index
    %89 = "memref.alloca"(%87, %88) <{operandSegmentSizes = array<i32: 2, 0>}> : (index, index) -> memref<?x?xf32, 1>
    %90 = "memref.alloca"(%87) <{operandSegmentSizes = array<i32: 0, 1>}> : (index) -> memref<2x4xf32, #map, 1>
    %91 = "memref.alloca"(%88, %87) <{operandSegmentSizes = array<i32: 1, 1>}> : (index, index) -> memref<2x?xf32, #map, 1>
    %92 = "memref.alloca"() <{alignment = 64 : i64, operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xi32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "dealloc"}> ({
    %85 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1024x64xf32>
    "memref.dealloc"(%85) : (memref<1024x64xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "load_store"}> ({
    %81 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1024x64xf32, 1>
    %82 = "arith.constant"() <{value = 0 : index}> : () -> index
    %83 = "arith.constant"() <{value = 1 : index}> : () -> index
    %84 = "memref.load"(%81, %82, %83) : (memref<1024x64xf32, 1>, index, index) -> f32
    "memref.store"(%84, %81, %82, %83) : (f32, memref<1024x64xf32, 1>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "dma_ops"}> ({
    %74 = "arith.constant"() <{value = 0 : index}> : () -> index
    %75 = "arith.constant"() <{value = 32 : index}> : () -> index
    %76 = "arith.constant"() <{value = 16 : index}> : () -> index
    %77 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<256xf32>
    %78 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<256xf32, 1>
    %79 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1xf32>
    %80 = "arith.constant"() <{value = 256 : index}> : () -> index
    "memref.dma_start"(%77, %74, %78, %74, %80, %79, %74) : (memref<256xf32>, index, memref<256xf32, 1>, index, index, memref<1xf32>, index) -> ()
    "memref.dma_wait"(%79, %74, %80) : (memref<1xf32>, index, index) -> ()
    "memref.dma_start"(%77, %74, %78, %74, %80, %79, %74, %75, %76) : (memref<256xf32>, index, memref<256xf32, 1>, index, index, memref<1xf32>, index, index, index) -> ()
    "memref.dma_wait"(%79, %74, %80) : (memref<1xf32>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32>) -> memref<10x?xf32, strided<[?, 1], offset: ?>>, sym_name = "memref_reinterpret_cast"}> ({
  ^bb0(%arg49: memref<?xf32>):
    %71 = "arith.constant"() <{value = 0 : index}> : () -> index
    %72 = "arith.constant"() <{value = 10 : index}> : () -> index
    %73 = "memref.reinterpret_cast"(%arg49, %71, %72, %72) <{operandSegmentSizes = array<i32: 1, 1, 1, 1>, static_offsets = array<i64: -9223372036854775808>, static_sizes = array<i64: 10, -9223372036854775808>, static_strides = array<i64: -9223372036854775808, 1>}> : (memref<?xf32>, index, index, index) -> memref<10x?xf32, strided<[?, 1], offset: ?>>
    "func.return"(%73) : (memref<10x?xf32, strided<[?, 1], offset: ?>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32>) -> memref<10x?xf32, strided<[?, 1], offset: ?>>, sym_name = "memref_reinterpret_cast_static_to_dynamic_sizes"}> ({
  ^bb0(%arg48: memref<?xf32>):
    %70 = "memref.reinterpret_cast"(%arg48) <{operandSegmentSizes = array<i32: 1, 0, 0, 0>, static_offsets = array<i64: 1>, static_sizes = array<i64: 10, 10>, static_strides = array<i64: 1, 1>}> : (memref<?xf32>) -> memref<10x?xf32, strided<[?, 1], offset: ?>>
    "func.return"(%70) : (memref<10x?xf32, strided<[?, 1], offset: ?>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32>, index) -> memref<10x?xf32, strided<[?, 1], offset: ?>>, sym_name = "memref_reinterpret_cast_dynamic_offset"}> ({
  ^bb0(%arg46: memref<?xf32>, %arg47: index):
    %69 = "memref.reinterpret_cast"(%arg46, %arg47) <{operandSegmentSizes = array<i32: 1, 1, 0, 0>, static_offsets = array<i64: -9223372036854775808>, static_sizes = array<i64: 10, 10>, static_strides = array<i64: 1, 1>}> : (memref<?xf32>, index) -> memref<10x?xf32, strided<[?, 1], offset: ?>>
    "func.return"(%69) : (memref<10x?xf32, strided<[?, 1], offset: ?>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<*xf32>, memref<1xi32>, memref<2xi32>, memref<?xi32>) -> memref<*xf32>, sym_name = "memref_reshape"}> ({
  ^bb0(%arg42: memref<*xf32>, %arg43: memref<1xi32>, %arg44: memref<2xi32>, %arg45: memref<?xi32>):
    %66 = "memref.reshape"(%arg42, %arg43) : (memref<*xf32>, memref<1xi32>) -> memref<?xf32>
    %67 = "memref.reshape"(%66, %arg44) : (memref<?xf32>, memref<2xi32>) -> memref<?x?xf32>
    %68 = "memref.reshape"(%67, %arg45) : (memref<?x?xf32>, memref<?xi32>) -> memref<*xf32>
    "func.return"(%68) : (memref<*xf32>) -> ()
  }) : () -> ()
  "memref.global"() <{sym_name = "memref0", type = memref<2xf32>}> : () -> ()
  "memref.global"() <{constant, initial_value = dense<[0.000000e+00, 1.000000e+00]> : tensor<2xf32>, sym_name = "memref1", type = memref<2xf32>}> : () -> ()
  "memref.global"() <{initial_value, sym_name = "memref2", type = memref<2xf32>}> : () -> ()
  "memref.global"() <{initial_value, sym_name = "memref3", sym_visibility = "private", type = memref<2xf32>}> : () -> ()
  "memref.global"() <{constant, initial_value, sym_name = "memref4", sym_visibility = "private", type = memref<2xf32>}> : () -> ()
  "memref.global"() <{constant, initial_value = dense<1.000000e+00> : tensor<1xf16>, sym_name = "memref5", sym_visibility = "private", type = memref<1xf16, 42 : i32>}> : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "read_global_memref"}> ({
    %65 = "memref.get_global"() <{name = @memref0}> : () -> memref<2xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "memref_copy"}> ({
    %61 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xf32>
    %62 = "memref.cast"(%61) : (memref<2xf32>) -> memref<*xf32>
    %63 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xf32>
    %64 = "memref.cast"(%61) : (memref<2xf32>) -> memref<*xf32>
    "memref.copy"(%62, %64) : (memref<*xf32>, memref<*xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "memref_dealloc"}> ({
    %59 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xf32>
    %60 = "memref.cast"(%59) : (memref<2xf32>) -> memref<*xf32>
    "memref.dealloc"(%60) : (memref<*xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "memref_alloca_scope"}> ({
    "memref.alloca_scope"() ({
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<4xf32>, memref<?xf32>, memref<64x16x4xf32, strided<[64, 4, 1]>>, memref<4x1x8xf32, strided<[32, 16, 1]>>, memref<4x?x8xf32, strided<[32, 8, 1]>>) -> (), sym_name = "memref_cast"}> ({
  ^bb0(%arg37: memref<4xf32>, %arg38: memref<?xf32>, %arg39: memref<64x16x4xf32, strided<[64, 4, 1]>>, %arg40: memref<4x1x8xf32, strided<[32, 16, 1]>>, %arg41: memref<4x?x8xf32, strided<[32, 8, 1]>>):
    %50 = "memref.cast"(%arg37) : (memref<4xf32>) -> memref<?xf32>
    %51 = "memref.cast"(%arg38) : (memref<?xf32>) -> memref<4xf32>
    %52 = "memref.cast"(%arg39) : (memref<64x16x4xf32, strided<[64, 4, 1]>>) -> memref<64x16x4xf32, strided<[?, ?, ?], offset: ?>>
    %53 = "memref.cast"(%52) : (memref<64x16x4xf32, strided<[?, ?, ?], offset: ?>>) -> memref<64x16x4xf32, strided<[64, 4, 1]>>
    %54 = "memref.cast"(%51) : (memref<4xf32>) -> memref<*xf32>
    %55 = "memref.cast"(%54) : (memref<*xf32>) -> memref<4xf32>
    %56 = "memref.cast"(%arg40) : (memref<4x1x8xf32, strided<[32, 16, 1]>>) -> memref<4x?x8xf32, strided<[32, 8, 1]>>
    %57 = "memref.cast"(%arg41) : (memref<4x?x8xf32, strided<[32, 8, 1]>>) -> memref<4x1x8xf32, strided<[32, 16, 1]>>
    %58 = "memref.cast"(%54) : (memref<*xf32>) -> memref<*xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<*xf32, 4>) -> (), sym_name = "unranked_memref_roundtrip", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = (memref<4x4xi32>, index) -> (), sym_name = "load_store_prefetch"}> ({
  ^bb0(%arg35: memref<4x4xi32>, %arg36: index):
    %48 = "memref.load"(%arg35, %arg36, %arg36) : (memref<4x4xi32>, index, index) -> i32
    %49 = "memref.load"(%arg35, %arg36, %arg36) : (memref<4x4xi32>, index, index) -> i32
    "memref.prefetch"(%arg35, %arg36, %arg36) <{isDataCache = true, isWrite = true, localityHint = 1 : i32}> : (memref<4x4xi32>, index, index) -> ()
    "memref.prefetch"(%arg35, %arg36, %arg36) <{isDataCache = false, isWrite = false, localityHint = 3 : i32}> : (memref<4x4xi32>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<i32>, memref<i32>, memref<i32>) -> (), sym_name = "zero_dim_no_idx"}> ({
  ^bb0(%arg32: memref<i32>, %arg33: memref<i32>, %arg34: memref<i32>):
    %47 = "memref.load"(%arg32) : (memref<i32>) -> i32
    "memref.store"(%47, %arg33) : (i32, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<4xi32>) -> (), sym_name = "load_store_alignment"}> ({
  ^bb0(%arg31: memref<4xi32>):
    %45 = "arith.constant"() <{value = 0 : index}> : () -> index
    %46 = "memref.load"(%arg31, %45) <{alignment = 16 : i64}> : (memref<4xi32>, index) -> i32
    "memref.store"(%46, %arg31, %45) <{alignment = 16 : i64}> : (i32, memref<4xi32>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<4xi32>) -> (), sym_name = "load_invariant"}> ({
  ^bb0(%arg30: memref<4xi32>):
    %43 = "arith.constant"() <{value = 0 : index}> : () -> index
    %44 = "memref.load"(%arg30, %43) <{invariant = true}> : (memref<4xi32>, index) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "memref_view"}> ({
  ^bb0(%arg27: index, %arg28: index, %arg29: index):
    %38 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2048xi8>
    %39 = "memref.view"(%38, %arg29, %arg27, %arg28) : (memref<2048xi8>, index, index, index) -> memref<?x?xf32>
    %40 = "memref.view"(%38, %arg29, %arg28) : (memref<2048xi8>, index, index) -> memref<4x?xf32>
    %41 = "arith.constant"() <{value = 0 : index}> : () -> index
    %42 = "memref.view"(%38, %41) : (memref<2048xi8>, index) -> memref<64x4xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<4x4xf16>) -> (), sym_name = "assume_alignment"}> ({
  ^bb0(%arg26: memref<4x4xf16>):
    %37 = "memref.assume_alignment"(%arg26) <{alignment = 16 : i32}> : (memref<4x4xf16>) -> memref<4x4xf16>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf16>, memref<?xf32>, memref<?xf64>) -> (memref<?xf16>, memref<?xf32>, memref<?xf64>), sym_name = "distinct_objects"}> ({
  ^bb0(%arg23: memref<?xf16>, %arg24: memref<?xf32>, %arg25: memref<?xf64>):
    %36:3 = "memref.distinct_objects"(%arg23, %arg24, %arg25) : (memref<?xf16>, memref<?xf32>, memref<?xf64>) -> (memref<?xf16>, memref<?xf32>, memref<?xf64>)
    "func.return"(%36#0, %36#1, %36#2) : (memref<?xf16>, memref<?xf32>, memref<?xf64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<3x4x5xf32>, tensor<3x4x5xf32>, tensor<3x?x5xf32>, memref<30x20xf32, strided<[4000, 2], offset: 100>>, memref<1x5xf32, strided<[5, 1], offset: ?>>, memref<f32>, memref<3x4x5xf32, strided<[240, 60, 10]>>, memref<1x2049xi64, strided<[?, ?], offset: ?>>, memref<1x1x1024xi8, strided<[40960, 4096, 1]>>, memref<24x1x1x1024xi8, strided<[40960, 40960, 4096, 1]>>) -> (), sym_name = "expand_collapse_shape_static"}> ({
  ^bb0(%arg13: memref<3x4x5xf32>, %arg14: tensor<3x4x5xf32>, %arg15: tensor<3x?x5xf32>, %arg16: memref<30x20xf32, strided<[4000, 2], offset: 100>>, %arg17: memref<1x5xf32, strided<[5, 1], offset: ?>>, %arg18: memref<f32>, %arg19: memref<3x4x5xf32, strided<[240, 60, 10]>>, %arg20: memref<1x2049xi64, strided<[?, ?], offset: ?>>, %arg21: memref<1x1x1024xi8, strided<[40960, 4096, 1]>>, %arg22: memref<24x1x1x1024xi8, strided<[40960, 40960, 4096, 1]>>):
    %14 = "memref.collapse_shape"(%arg13) <{reassociation = [[0, 1], [2]]}> : (memref<3x4x5xf32>) -> memref<12x5xf32>
    %15 = "memref.expand_shape"(%14) <{reassociation = [[0, 1], [2]], static_output_shape = array<i64: 3, 4, 5>}> : (memref<12x5xf32>) -> memref<3x4x5xf32>
    %16 = "memref.collapse_shape"(%arg13) <{reassociation = [[0], [1, 2]]}> : (memref<3x4x5xf32>) -> memref<3x20xf32>
    %17 = "memref.expand_shape"(%16) <{reassociation = [[0], [1, 2]], static_output_shape = array<i64: 3, 4, 5>}> : (memref<3x20xf32>) -> memref<3x4x5xf32>
    %18 = "memref.collapse_shape"(%arg13) <{reassociation = [[0, 1, 2]]}> : (memref<3x4x5xf32>) -> memref<60xf32>
    %19 = "memref.expand_shape"(%18) <{reassociation = [[0, 1, 2]], static_output_shape = array<i64: 3, 4, 5>}> : (memref<60xf32>) -> memref<3x4x5xf32>
    %20 = "memref.expand_shape"(%arg18) <{reassociation = [], static_output_shape = array<i64: 1, 1>}> : (memref<f32>) -> memref<1x1xf32>
    %21 = "memref.expand_shape"(%arg16) <{reassociation = [[0], [1, 2]], static_output_shape = array<i64: 30, 4, 5>}> : (memref<30x20xf32, strided<[4000, 2], offset: 100>>) -> memref<30x4x5xf32, strided<[4000, 10, 2], offset: 100>>
    %22 = "memref.expand_shape"(%arg16) <{reassociation = [[0, 1], [2]], static_output_shape = array<i64: 2, 15, 20>}> : (memref<30x20xf32, strided<[4000, 2], offset: 100>>) -> memref<2x15x20xf32, strided<[60000, 4000, 2], offset: 100>>
    %23 = "memref.expand_shape"(%arg17) <{reassociation = [[0], [1, 2]], static_output_shape = array<i64: 1, 1, 5>}> : (memref<1x5xf32, strided<[5, 1], offset: ?>>) -> memref<1x1x5xf32, strided<[5, 5, 1], offset: ?>>
    %24 = "memref.collapse_shape"(%arg19) <{reassociation = [[0, 1], [2]]}> : (memref<3x4x5xf32, strided<[240, 60, 10]>>) -> memref<12x5xf32, strided<[60, 10]>>
    %25 = "memref.collapse_shape"(%arg20) <{reassociation = [[0, 1]]}> : (memref<1x2049xi64, strided<[?, ?], offset: ?>>) -> memref<2049xi64, strided<[?], offset: ?>>
    %26 = "memref.collapse_shape"(%arg21) <{reassociation = [[0, 1, 2]]}> : (memref<1x1x1024xi8, strided<[40960, 4096, 1]>>) -> memref<1024xi8, strided<[1]>>
    %27 = "memref.collapse_shape"(%arg22) <{reassociation = [[0], [1, 2, 3]]}> : (memref<24x1x1x1024xi8, strided<[40960, 40960, 4096, 1]>>) -> memref<24x1024xi8, strided<[40960, 1]>>
    %28 = "memref.expand_shape"(%arg13) <{reassociation = [[0, 1], [2], [3, 4]], static_output_shape = array<i64: 1, 3, 4, 1, 5>}> : (memref<3x4x5xf32>) -> memref<1x3x4x1x5xf32>
    %29 = "memref.collapse_shape"(%28) <{reassociation = [[0, 1], [2], [3, 4]]}> : (memref<1x3x4x1x5xf32>) -> memref<3x4x5xf32>
    %30 = "tensor.expand_shape"(%arg14) <{reassociation = [[0, 1], [2], [3, 4]], static_output_shape = array<i64: 1, 3, 4, 1, 5>}> : (tensor<3x4x5xf32>) -> tensor<1x3x4x1x5xf32>
    %31 = "tensor.collapse_shape"(%30) <{reassociation = [[0, 1], [2], [3, 4]]}> : (tensor<1x3x4x1x5xf32>) -> tensor<3x4x5xf32>
    %32 = "arith.constant"() <{value = 1 : index}> : () -> index
    %33 = "tensor.dim"(%arg15, %32) : (tensor<3x?x5xf32>, index) -> index
    %34 = "tensor.expand_shape"(%arg15, %33) <{reassociation = [[0, 1], [2], [3, 4]], static_output_shape = array<i64: 1, 3, -9223372036854775808, 1, 5>}> : (tensor<3x?x5xf32>, index) -> tensor<1x3x?x1x5xf32>
    %35 = "tensor.collapse_shape"(%34) <{reassociation = [[0], [1, 2], [3, 4]]}> : (tensor<1x3x?x1x5xf32>) -> tensor<1x?x5xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?x?xf32>, memref<?x?x?xf32, strided<[?, ?, 1]>>, memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>, memref<?x42xf32, strided<[42, 1]>>, index, index, index, memref<4x?x4xf32>, memref<1x1x18x?xf32, strided<[?, ?, ?, 1], offset: ?>>, memref<3x3x1x96xf32, strided<[288, 96, 96, 1], offset: 864>>) -> (), sym_name = "expand_collapse_shape_dynamic"}> ({
  ^bb0(%arg3: memref<?x?x?xf32>, %arg4: memref<?x?x?xf32, strided<[?, ?, 1]>>, %arg5: memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>, %arg6: memref<?x42xf32, strided<[42, 1]>>, %arg7: index, %arg8: index, %arg9: index, %arg10: memref<4x?x4xf32>, %arg11: memref<1x1x18x?xf32, strided<[?, ?, ?, 1], offset: ?>>, %arg12: memref<3x3x1x96xf32, strided<[288, 96, 96, 1], offset: 864>>):
    %3 = "memref.collapse_shape"(%arg3) <{reassociation = [[0, 1], [2]]}> : (memref<?x?x?xf32>) -> memref<?x?xf32>
    %4 = "memref.expand_shape"(%3, %arg7, %arg8) <{reassociation = [[0, 1], [2]], static_output_shape = array<i64: -9223372036854775808, 4, -9223372036854775808>}> : (memref<?x?xf32>, index, index) -> memref<?x4x?xf32>
    %5 = "memref.collapse_shape"(%arg4) <{reassociation = [[0, 1], [2]]}> : (memref<?x?x?xf32, strided<[?, ?, 1]>>) -> memref<?x?xf32, strided<[?, 1]>>
    %6 = "memref.expand_shape"(%5, %arg7, %arg8) <{reassociation = [[0, 1], [2]], static_output_shape = array<i64: -9223372036854775808, 4, -9223372036854775808>}> : (memref<?x?xf32, strided<[?, 1]>>, index, index) -> memref<?x4x?xf32, strided<[?, ?, 1]>>
    %7 = "memref.collapse_shape"(%arg5) <{reassociation = [[0, 1], [2]]}> : (memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>) -> memref<?x?xf32, strided<[?, 1], offset: ?>>
    %8 = "memref.expand_shape"(%7, %arg7, %arg8) <{reassociation = [[0, 1], [2]], static_output_shape = array<i64: -9223372036854775808, 4, -9223372036854775808>}> : (memref<?x?xf32, strided<[?, 1], offset: ?>>, index, index) -> memref<?x4x?xf32, strided<[?, ?, 1], offset: ?>>
    %9 = "memref.collapse_shape"(%arg6) <{reassociation = [[0, 1]]}> : (memref<?x42xf32, strided<[42, 1]>>) -> memref<?xf32, strided<[1]>>
    %10 = "memref.expand_shape"(%9, %arg9) <{reassociation = [[0, 1]], static_output_shape = array<i64: -9223372036854775808, 42>}> : (memref<?xf32, strided<[1]>>, index) -> memref<?x42xf32>
    %11 = "memref.expand_shape"(%arg10, %arg7) <{reassociation = [[0, 1], [2], [3, 4]], static_output_shape = array<i64: 2, 2, -9223372036854775808, 2, 2>}> : (memref<4x?x4xf32>, index) -> memref<2x2x?x2x2xf32>
    %12 = "memref.collapse_shape"(%arg11) <{reassociation = [[0, 1], [2], [3]]}> : (memref<1x1x18x?xf32, strided<[?, ?, ?, 1], offset: ?>>) -> memref<1x18x?xf32, strided<[?, ?, 1], offset: ?>>
    %13 = "memref.collapse_shape"(%arg12) <{reassociation = [[0], [1, 2, 3]]}> : (memref<3x3x1x96xf32, strided<[288, 96, 96, 1], offset: 864>>) -> memref<3x288xf32, strided<[288, 1], offset: 864>>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<1x1xf32>, memref<f32>) -> (memref<f32>, memref<1x1xf32>), sym_name = "expand_collapse_shape_zero_dim"}> ({
  ^bb0(%arg1: memref<1x1xf32>, %arg2: memref<f32>):
    %1 = "memref.collapse_shape"(%arg1) <{reassociation = []}> : (memref<1x1xf32>) -> memref<f32>
    %2 = "memref.expand_shape"(%1) <{reassociation = [], static_output_shape = array<i64: 1, 1>}> : (memref<f32>) -> memref<1x1xf32>
    "func.return"(%1, %2) : (memref<f32>, memref<1x1xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?x?x4x?xf32>) -> memref<?x?x?xf32>, sym_name = "collapse_shape_to_dynamic"}> ({
  ^bb0(%arg0: memref<?x?x?x4x?xf32>):
    %0 = "memref.collapse_shape"(%arg0) <{reassociation = [[0], [1], [2, 3, 4]]}> : (memref<?x?x?x4x?xf32>) -> memref<?x?x?xf32>
    "func.return"(%0) : (memref<?x?x?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'memref.alloca_scope' op region #0 ('bodyRegion') failed to verify constraint: region with 1 blocks"#,
        }
        reject_verify memref_rule_cover_1 {
            input: r#"#map = affine_map<(d0, d1)[s0] -> (d0 + s0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "alloc"}> ({
    %93 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1024x64xf32, 1>
    %94 = "arith.constant"() <{value = 0 : index}> : () -> index
    %95 = "arith.constant"() <{value = 1 : index}> : () -> index
    %96 = "memref.alloc"(%94, %95) <{operandSegmentSizes = array<i32: 2, 0>}> : (index, index) -> memref<?x?xf32, 1>
    %97 = "memref.alloc"(%94) <{operandSegmentSizes = array<i32: 0, 1>}> : (index) -> memref<2x4xf32, #map, 1>
    %98 = "memref.alloc"(%95, %94) <{operandSegmentSizes = array<i32: 1, 1>}> : (index, index) -> memref<2x?xf32, #map, 1>
    %99 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xi32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "alloca"}> ({
    %86 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1024x64xf32, 1>
    %87 = "arith.constant"() <{value = 0 : index}> : () -> index
    %88 = "arith.constant"() <{value = 1 : index}> : () -> index
    %89 = "memref.alloca"(%87, %88) <{operandSegmentSizes = array<i32: 2, 0>}> : (index, index) -> memref<?x?xf32, 1>
    %90 = "memref.alloca"(%87) <{operandSegmentSizes = array<i32: 0, 1>}> : (index) -> memref<2x4xf32, #map, 1>
    %91 = "memref.alloca"(%88, %87) <{operandSegmentSizes = array<i32: 1, 1>}> : (index, index) -> memref<2x?xf32, #map, 1>
    %92 = "memref.alloca"() <{alignment = 64 : i64, operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xi32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "dealloc"}> ({
    %85 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1024x64xf32>
    "memref.dealloc"(%85) : (memref<1024x64xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "load_store"}> ({
    %81 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1024x64xf32, 1>
    %82 = "arith.constant"() <{value = 0 : index}> : () -> index
    %83 = "arith.constant"() <{value = 1 : index}> : () -> index
    %84 = "memref.load"(%81, %82, %83) : (memref<1024x64xf32, 1>, index, index) -> f32
    "memref.store"(%84, %81, %82, %83) : (f32, memref<1024x64xf32, 1>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "dma_ops"}> ({
    %74 = "arith.constant"() <{value = 0 : index}> : () -> index
    %75 = "arith.constant"() <{value = 32 : index}> : () -> index
    %76 = "arith.constant"() <{value = 16 : index}> : () -> index
    %77 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<256xf32>
    %78 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<256xf32, 1>
    %79 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1xf32>
    %80 = "arith.constant"() <{value = 256 : index}> : () -> index
    "memref.dma_start"(%77, %74, %78, %74, %80, %79, %74) : (memref<256xf32>, index, memref<256xf32, 1>, index, index, memref<1xf32>, index) -> ()
    "memref.dma_wait"(%79, %74, %80) : (memref<1xf32>, index, index) -> ()
    "memref.dma_start"(%77, %74, %78, %74, %80, %79, %74, %75, %76) : (memref<256xf32>, index, memref<256xf32, 1>, index, index, memref<1xf32>, index, index, index) -> ()
    "memref.dma_wait"(%79, %74, %80) : (memref<1xf32>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32>) -> memref<10x?xf32, strided<[?, 1], offset: ?>>, sym_name = "memref_reinterpret_cast"}> ({
  ^bb0(%arg49: memref<?xf32>):
    %71 = "arith.constant"() <{value = 0 : index}> : () -> index
    %72 = "arith.constant"() <{value = 10 : index}> : () -> index
    %73 = "memref.reinterpret_cast"(%arg49, %71, %72, %72) <{operandSegmentSizes = array<i32: 1, 1, 1, 1>, static_offsets = array<i64: -9223372036854775808>, static_sizes = array<i64: 10, -9223372036854775808>, static_strides = array<i64: -9223372036854775808, 1>}> : (memref<?xf32>, index, index, index) -> memref<10x?xf32, strided<[?, 1], offset: ?>>
    "func.return"(%73) : (memref<10x?xf32, strided<[?, 1], offset: ?>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32>) -> memref<10x?xf32, strided<[?, 1], offset: ?>>, sym_name = "memref_reinterpret_cast_static_to_dynamic_sizes"}> ({
  ^bb0(%arg48: memref<?xf32>):
    %70 = "memref.reinterpret_cast"(%arg48) <{operandSegmentSizes = array<i32: 1, 0, 0, 0>, static_offsets = array<i64: 1>, static_sizes = array<i64: 10, 10>, static_strides = array<i64: 1, 1>}> : (memref<?xf32>) -> memref<10x?xf32, strided<[?, 1], offset: ?>>
    "func.return"(%70) : (memref<10x?xf32, strided<[?, 1], offset: ?>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32>, index) -> memref<10x?xf32, strided<[?, 1], offset: ?>>, sym_name = "memref_reinterpret_cast_dynamic_offset"}> ({
  ^bb0(%arg46: memref<?xf32>, %arg47: index):
    %69 = "memref.reinterpret_cast"(%arg46, %arg47) <{operandSegmentSizes = array<i32: 1, 1, 0, 0>, static_offsets = array<i64: -9223372036854775808>, static_sizes = array<i64: 10, 10>, static_strides = array<i64: 1, 1>}> : (memref<?xf32>, index) -> memref<10x?xf32, strided<[?, 1], offset: ?>>
    "func.return"(%69) : (memref<10x?xf32, strided<[?, 1], offset: ?>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<*xf32>, memref<1xi32>, memref<2xi32>, memref<?xi32>) -> memref<*xf32>, sym_name = "memref_reshape"}> ({
  ^bb0(%arg42: memref<*xf32>, %arg43: memref<1xi32>, %arg44: memref<2xi32>, %arg45: memref<?xi32>):
    %66 = "memref.reshape"(%arg42, %arg43) : (memref<*xf32>, memref<1xi32>) -> memref<?xf32>
    %67 = "memref.reshape"(%66, %arg44) : (memref<?xf32>, memref<2xi32>) -> memref<?x?xf32>
    %68 = "memref.reshape"(%67, %arg45) : (memref<?x?xf32>, memref<?xi32>) -> memref<*xf32>
    "func.return"(%68) : (memref<*xf32>) -> ()
  }) : () -> ()
  "memref.global"() <{sym_name = "memref0", type = memref<2xf32>}> : () -> ()
  "memref.global"() <{constant, initial_value = dense<[0.000000e+00, 1.000000e+00]> : tensor<2xf32>, sym_name = "memref1", type = memref<2xf32>}> : () -> ()
  "memref.global"() <{initial_value, sym_name = "memref2", type = memref<2xf32>}> : () -> ()
  "memref.global"() <{initial_value, sym_name = "memref3", sym_visibility = "private", type = memref<2xf32>}> : () -> ()
  "memref.global"() <{constant, initial_value, sym_name = "memref4", sym_visibility = "private", type = memref<2xf32>}> : () -> ()
  "memref.global"() <{constant, initial_value = dense<1.000000e+00> : tensor<1xf16>, sym_name = "memref5", sym_visibility = "private", type = memref<1xf16, 42 : i32>}> : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "read_global_memref"}> ({
    %65 = "memref.get_global"() <{name = @memref0}> : () -> memref<2xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "memref_copy"}> ({
    %61 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xf32>
    %62 = "memref.cast"(%61) : (memref<2xf32>) -> memref<*xf32>
    %63 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xf32>
    %64 = "memref.cast"(%61) : (memref<2xf32>) -> memref<*xf32>
    "memref.copy"(%62, %64) : (memref<*xf32>, memref<*xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "memref_dealloc"}> ({
    %59 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xf32>
    %60 = "memref.cast"(%59) : (memref<2xf32>) -> memref<*xf32>
    "memref.dealloc"(%60) : (memref<*xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "memref_alloca_scope"}> ({
    "memref.alloca_scope.return"() : () -> ()
    "memref.alloca_scope"() ({
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<4xf32>, memref<?xf32>, memref<64x16x4xf32, strided<[64, 4, 1]>>, memref<4x1x8xf32, strided<[32, 16, 1]>>, memref<4x?x8xf32, strided<[32, 8, 1]>>) -> (), sym_name = "memref_cast"}> ({
  ^bb0(%arg37: memref<4xf32>, %arg38: memref<?xf32>, %arg39: memref<64x16x4xf32, strided<[64, 4, 1]>>, %arg40: memref<4x1x8xf32, strided<[32, 16, 1]>>, %arg41: memref<4x?x8xf32, strided<[32, 8, 1]>>):
    %50 = "memref.cast"(%arg37) : (memref<4xf32>) -> memref<?xf32>
    %51 = "memref.cast"(%arg38) : (memref<?xf32>) -> memref<4xf32>
    %52 = "memref.cast"(%arg39) : (memref<64x16x4xf32, strided<[64, 4, 1]>>) -> memref<64x16x4xf32, strided<[?, ?, ?], offset: ?>>
    %53 = "memref.cast"(%52) : (memref<64x16x4xf32, strided<[?, ?, ?], offset: ?>>) -> memref<64x16x4xf32, strided<[64, 4, 1]>>
    %54 = "memref.cast"(%51) : (memref<4xf32>) -> memref<*xf32>
    %55 = "memref.cast"(%54) : (memref<*xf32>) -> memref<4xf32>
    %56 = "memref.cast"(%arg40) : (memref<4x1x8xf32, strided<[32, 16, 1]>>) -> memref<4x?x8xf32, strided<[32, 8, 1]>>
    %57 = "memref.cast"(%arg41) : (memref<4x?x8xf32, strided<[32, 8, 1]>>) -> memref<4x1x8xf32, strided<[32, 16, 1]>>
    %58 = "memref.cast"(%54) : (memref<*xf32>) -> memref<*xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<*xf32, 4>) -> (), sym_name = "unranked_memref_roundtrip", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = (memref<4x4xi32>, index) -> (), sym_name = "load_store_prefetch"}> ({
  ^bb0(%arg35: memref<4x4xi32>, %arg36: index):
    %48 = "memref.load"(%arg35, %arg36, %arg36) : (memref<4x4xi32>, index, index) -> i32
    %49 = "memref.load"(%arg35, %arg36, %arg36) : (memref<4x4xi32>, index, index) -> i32
    "memref.prefetch"(%arg35, %arg36, %arg36) <{isDataCache = true, isWrite = true, localityHint = 1 : i32}> : (memref<4x4xi32>, index, index) -> ()
    "memref.prefetch"(%arg35, %arg36, %arg36) <{isDataCache = false, isWrite = false, localityHint = 3 : i32}> : (memref<4x4xi32>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<i32>, memref<i32>, memref<i32>) -> (), sym_name = "zero_dim_no_idx"}> ({
  ^bb0(%arg32: memref<i32>, %arg33: memref<i32>, %arg34: memref<i32>):
    %47 = "memref.load"(%arg32) : (memref<i32>) -> i32
    "memref.store"(%47, %arg33) : (i32, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<4xi32>) -> (), sym_name = "load_store_alignment"}> ({
  ^bb0(%arg31: memref<4xi32>):
    %45 = "arith.constant"() <{value = 0 : index}> : () -> index
    %46 = "memref.load"(%arg31, %45) <{alignment = 16 : i64}> : (memref<4xi32>, index) -> i32
    "memref.store"(%46, %arg31, %45) <{alignment = 16 : i64}> : (i32, memref<4xi32>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<4xi32>) -> (), sym_name = "load_invariant"}> ({
  ^bb0(%arg30: memref<4xi32>):
    %43 = "arith.constant"() <{value = 0 : index}> : () -> index
    %44 = "memref.load"(%arg30, %43) <{invariant = true}> : (memref<4xi32>, index) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "memref_view"}> ({
  ^bb0(%arg27: index, %arg28: index, %arg29: index):
    %38 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2048xi8>
    %39 = "memref.view"(%38, %arg29, %arg27, %arg28) : (memref<2048xi8>, index, index, index) -> memref<?x?xf32>
    %40 = "memref.view"(%38, %arg29, %arg28) : (memref<2048xi8>, index, index) -> memref<4x?xf32>
    %41 = "arith.constant"() <{value = 0 : index}> : () -> index
    %42 = "memref.view"(%38, %41) : (memref<2048xi8>, index) -> memref<64x4xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<4x4xf16>) -> (), sym_name = "assume_alignment"}> ({
  ^bb0(%arg26: memref<4x4xf16>):
    %37 = "memref.assume_alignment"(%arg26) <{alignment = 16 : i32}> : (memref<4x4xf16>) -> memref<4x4xf16>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf16>, memref<?xf32>, memref<?xf64>) -> (memref<?xf16>, memref<?xf32>, memref<?xf64>), sym_name = "distinct_objects"}> ({
  ^bb0(%arg23: memref<?xf16>, %arg24: memref<?xf32>, %arg25: memref<?xf64>):
    %36:3 = "memref.distinct_objects"(%arg23, %arg24, %arg25) : (memref<?xf16>, memref<?xf32>, memref<?xf64>) -> (memref<?xf16>, memref<?xf32>, memref<?xf64>)
    "func.return"(%36#0, %36#1, %36#2) : (memref<?xf16>, memref<?xf32>, memref<?xf64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<3x4x5xf32>, tensor<3x4x5xf32>, tensor<3x?x5xf32>, memref<30x20xf32, strided<[4000, 2], offset: 100>>, memref<1x5xf32, strided<[5, 1], offset: ?>>, memref<f32>, memref<3x4x5xf32, strided<[240, 60, 10]>>, memref<1x2049xi64, strided<[?, ?], offset: ?>>, memref<1x1x1024xi8, strided<[40960, 4096, 1]>>, memref<24x1x1x1024xi8, strided<[40960, 40960, 4096, 1]>>) -> (), sym_name = "expand_collapse_shape_static"}> ({
  ^bb0(%arg13: memref<3x4x5xf32>, %arg14: tensor<3x4x5xf32>, %arg15: tensor<3x?x5xf32>, %arg16: memref<30x20xf32, strided<[4000, 2], offset: 100>>, %arg17: memref<1x5xf32, strided<[5, 1], offset: ?>>, %arg18: memref<f32>, %arg19: memref<3x4x5xf32, strided<[240, 60, 10]>>, %arg20: memref<1x2049xi64, strided<[?, ?], offset: ?>>, %arg21: memref<1x1x1024xi8, strided<[40960, 4096, 1]>>, %arg22: memref<24x1x1x1024xi8, strided<[40960, 40960, 4096, 1]>>):
    %14 = "memref.collapse_shape"(%arg13) <{reassociation = [[0, 1], [2]]}> : (memref<3x4x5xf32>) -> memref<12x5xf32>
    %15 = "memref.expand_shape"(%14) <{reassociation = [[0, 1], [2]], static_output_shape = array<i64: 3, 4, 5>}> : (memref<12x5xf32>) -> memref<3x4x5xf32>
    %16 = "memref.collapse_shape"(%arg13) <{reassociation = [[0], [1, 2]]}> : (memref<3x4x5xf32>) -> memref<3x20xf32>
    %17 = "memref.expand_shape"(%16) <{reassociation = [[0], [1, 2]], static_output_shape = array<i64: 3, 4, 5>}> : (memref<3x20xf32>) -> memref<3x4x5xf32>
    %18 = "memref.collapse_shape"(%arg13) <{reassociation = [[0, 1, 2]]}> : (memref<3x4x5xf32>) -> memref<60xf32>
    %19 = "memref.expand_shape"(%18) <{reassociation = [[0, 1, 2]], static_output_shape = array<i64: 3, 4, 5>}> : (memref<60xf32>) -> memref<3x4x5xf32>
    %20 = "memref.expand_shape"(%arg18) <{reassociation = [], static_output_shape = array<i64: 1, 1>}> : (memref<f32>) -> memref<1x1xf32>
    %21 = "memref.expand_shape"(%arg16) <{reassociation = [[0], [1, 2]], static_output_shape = array<i64: 30, 4, 5>}> : (memref<30x20xf32, strided<[4000, 2], offset: 100>>) -> memref<30x4x5xf32, strided<[4000, 10, 2], offset: 100>>
    %22 = "memref.expand_shape"(%arg16) <{reassociation = [[0, 1], [2]], static_output_shape = array<i64: 2, 15, 20>}> : (memref<30x20xf32, strided<[4000, 2], offset: 100>>) -> memref<2x15x20xf32, strided<[60000, 4000, 2], offset: 100>>
    %23 = "memref.expand_shape"(%arg17) <{reassociation = [[0], [1, 2]], static_output_shape = array<i64: 1, 1, 5>}> : (memref<1x5xf32, strided<[5, 1], offset: ?>>) -> memref<1x1x5xf32, strided<[5, 5, 1], offset: ?>>
    %24 = "memref.collapse_shape"(%arg19) <{reassociation = [[0, 1], [2]]}> : (memref<3x4x5xf32, strided<[240, 60, 10]>>) -> memref<12x5xf32, strided<[60, 10]>>
    %25 = "memref.collapse_shape"(%arg20) <{reassociation = [[0, 1]]}> : (memref<1x2049xi64, strided<[?, ?], offset: ?>>) -> memref<2049xi64, strided<[?], offset: ?>>
    %26 = "memref.collapse_shape"(%arg21) <{reassociation = [[0, 1, 2]]}> : (memref<1x1x1024xi8, strided<[40960, 4096, 1]>>) -> memref<1024xi8, strided<[1]>>
    %27 = "memref.collapse_shape"(%arg22) <{reassociation = [[0], [1, 2, 3]]}> : (memref<24x1x1x1024xi8, strided<[40960, 40960, 4096, 1]>>) -> memref<24x1024xi8, strided<[40960, 1]>>
    %28 = "memref.expand_shape"(%arg13) <{reassociation = [[0, 1], [2], [3, 4]], static_output_shape = array<i64: 1, 3, 4, 1, 5>}> : (memref<3x4x5xf32>) -> memref<1x3x4x1x5xf32>
    %29 = "memref.collapse_shape"(%28) <{reassociation = [[0, 1], [2], [3, 4]]}> : (memref<1x3x4x1x5xf32>) -> memref<3x4x5xf32>
    %30 = "tensor.expand_shape"(%arg14) <{reassociation = [[0, 1], [2], [3, 4]], static_output_shape = array<i64: 1, 3, 4, 1, 5>}> : (tensor<3x4x5xf32>) -> tensor<1x3x4x1x5xf32>
    %31 = "tensor.collapse_shape"(%30) <{reassociation = [[0, 1], [2], [3, 4]]}> : (tensor<1x3x4x1x5xf32>) -> tensor<3x4x5xf32>
    %32 = "arith.constant"() <{value = 1 : index}> : () -> index
    %33 = "tensor.dim"(%arg15, %32) : (tensor<3x?x5xf32>, index) -> index
    %34 = "tensor.expand_shape"(%arg15, %33) <{reassociation = [[0, 1], [2], [3, 4]], static_output_shape = array<i64: 1, 3, -9223372036854775808, 1, 5>}> : (tensor<3x?x5xf32>, index) -> tensor<1x3x?x1x5xf32>
    %35 = "tensor.collapse_shape"(%34) <{reassociation = [[0], [1, 2], [3, 4]]}> : (tensor<1x3x?x1x5xf32>) -> tensor<1x?x5xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?x?xf32>, memref<?x?x?xf32, strided<[?, ?, 1]>>, memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>, memref<?x42xf32, strided<[42, 1]>>, index, index, index, memref<4x?x4xf32>, memref<1x1x18x?xf32, strided<[?, ?, ?, 1], offset: ?>>, memref<3x3x1x96xf32, strided<[288, 96, 96, 1], offset: 864>>) -> (), sym_name = "expand_collapse_shape_dynamic"}> ({
  ^bb0(%arg3: memref<?x?x?xf32>, %arg4: memref<?x?x?xf32, strided<[?, ?, 1]>>, %arg5: memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>, %arg6: memref<?x42xf32, strided<[42, 1]>>, %arg7: index, %arg8: index, %arg9: index, %arg10: memref<4x?x4xf32>, %arg11: memref<1x1x18x?xf32, strided<[?, ?, ?, 1], offset: ?>>, %arg12: memref<3x3x1x96xf32, strided<[288, 96, 96, 1], offset: 864>>):
    %3 = "memref.collapse_shape"(%arg3) <{reassociation = [[0, 1], [2]]}> : (memref<?x?x?xf32>) -> memref<?x?xf32>
    %4 = "memref.expand_shape"(%3, %arg7, %arg8) <{reassociation = [[0, 1], [2]], static_output_shape = array<i64: -9223372036854775808, 4, -9223372036854775808>}> : (memref<?x?xf32>, index, index) -> memref<?x4x?xf32>
    %5 = "memref.collapse_shape"(%arg4) <{reassociation = [[0, 1], [2]]}> : (memref<?x?x?xf32, strided<[?, ?, 1]>>) -> memref<?x?xf32, strided<[?, 1]>>
    %6 = "memref.expand_shape"(%5, %arg7, %arg8) <{reassociation = [[0, 1], [2]], static_output_shape = array<i64: -9223372036854775808, 4, -9223372036854775808>}> : (memref<?x?xf32, strided<[?, 1]>>, index, index) -> memref<?x4x?xf32, strided<[?, ?, 1]>>
    %7 = "memref.collapse_shape"(%arg5) <{reassociation = [[0, 1], [2]]}> : (memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>) -> memref<?x?xf32, strided<[?, 1], offset: ?>>
    %8 = "memref.expand_shape"(%7, %arg7, %arg8) <{reassociation = [[0, 1], [2]], static_output_shape = array<i64: -9223372036854775808, 4, -9223372036854775808>}> : (memref<?x?xf32, strided<[?, 1], offset: ?>>, index, index) -> memref<?x4x?xf32, strided<[?, ?, 1], offset: ?>>
    %9 = "memref.collapse_shape"(%arg6) <{reassociation = [[0, 1]]}> : (memref<?x42xf32, strided<[42, 1]>>) -> memref<?xf32, strided<[1]>>
    %10 = "memref.expand_shape"(%9, %arg9) <{reassociation = [[0, 1]], static_output_shape = array<i64: -9223372036854775808, 42>}> : (memref<?xf32, strided<[1]>>, index) -> memref<?x42xf32>
    %11 = "memref.expand_shape"(%arg10, %arg7) <{reassociation = [[0, 1], [2], [3, 4]], static_output_shape = array<i64: 2, 2, -9223372036854775808, 2, 2>}> : (memref<4x?x4xf32>, index) -> memref<2x2x?x2x2xf32>
    %12 = "memref.collapse_shape"(%arg11) <{reassociation = [[0, 1], [2], [3]]}> : (memref<1x1x18x?xf32, strided<[?, ?, ?, 1], offset: ?>>) -> memref<1x18x?xf32, strided<[?, ?, 1], offset: ?>>
    %13 = "memref.collapse_shape"(%arg12) <{reassociation = [[0], [1, 2, 3]]}> : (memref<3x3x1x96xf32, strided<[288, 96, 96, 1], offset: 864>>) -> memref<3x288xf32, strided<[288, 1], offset: 864>>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<1x1xf32>, memref<f32>) -> (memref<f32>, memref<1x1xf32>), sym_name = "expand_collapse_shape_zero_dim"}> ({
  ^bb0(%arg1: memref<1x1xf32>, %arg2: memref<f32>):
    %1 = "memref.collapse_shape"(%arg1) <{reassociation = []}> : (memref<1x1xf32>) -> memref<f32>
    %2 = "memref.expand_shape"(%1) <{reassociation = [], static_output_shape = array<i64: 1, 1>}> : (memref<f32>) -> memref<1x1xf32>
    "func.return"(%1, %2) : (memref<f32>, memref<1x1xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?x?x4x?xf32>) -> memref<?x?x?xf32>, sym_name = "collapse_shape_to_dynamic"}> ({
  ^bb0(%arg0: memref<?x?x?x4x?xf32>):
    %0 = "memref.collapse_shape"(%arg0) <{reassociation = [[0], [1], [2, 3, 4]]}> : (memref<?x?x?x4x?xf32>) -> memref<?x?x?xf32>
    "func.return"(%0) : (memref<?x?x?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'memref.alloca_scope.return' op expects parent op 'memref.alloca_scope'"#,
        }
        reject_verify memref_rule_cover_2 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "generic_atomic_rmw_in_alloca_scope", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "arith.constant"() <{value = 1 : index}> : () -> index
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2x3xi32>
    "memref.alloca_scope"() ({
      %2 = "memref.generic_atomic_rmw"(%1, %0, %0) ({
      ^bb0(%arg0: i32):
      }) : (memref<2x3xi32>, index, index) -> i32
      "memref.alloca_scope.return"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'memref.generic_atomic_rmw' op expects a non-empty block"#,
        }
        reject_verify memref_rule_cover_3 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "generic_atomic_rmw_in_alloca_scope", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "arith.constant"() <{value = 1 : index}> : () -> index
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2x3xi32>
    "memref.alloca_scope"() ({
      "memref.atomic_yield"(%arg0) : (i32) -> ()
      %2 = "memref.generic_atomic_rmw"(%1, %0, %0) ({
      ^bb0(%arg0: i32):
      }) : (memref<2x3xi32>, index, index) -> i32
      "memref.alloca_scope.return"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'memref.atomic_yield' op expects parent op 'memref.generic_atomic_rmw'"#,
        }
        accept memref_types_cover_0 {
            input: r#"func.func @atomic_rmw(%I : memref<10xi32>, %ival : i32, %F : memref<10xf32>, %fval : f32, %i : index) {
  memref.atomic_rmw assign %fval, %F[%i] : (f32, memref<10xf32>) -> f32
  memref.atomic_rmw addi %ival, %I[%i] : (i32, memref<10xi32>) -> i32
  memref.atomic_rmw maxs %ival, %I[%i] : (i32, memref<10xi32>) -> i32
  memref.atomic_rmw mins %ival, %I[%i] : (i32, memref<10xi32>) -> i32
  memref.atomic_rmw maxu %ival, %I[%i] : (i32, memref<10xi32>) -> i32
  memref.atomic_rmw minu %ival, %I[%i] : (i32, memref<10xi32>) -> i32
  memref.atomic_rmw addf %fval, %F[%i] : (f32, memref<10xf32>) -> f32
  memref.atomic_rmw maximumf %fval, %F[%i] : (f32, memref<10xf32>) -> f32
  memref.atomic_rmw maxnumf %fval, %F[%i] : (f32, memref<10xf32>) -> f32
  memref.atomic_rmw minimumf %fval, %F[%i] : (f32, memref<10xf32>) -> f32
  memref.atomic_rmw minnumf %fval, %F[%i] : (f32, memref<10xf32>) -> f32
  memref.atomic_rmw ori %ival, %I[%i] : (i32, memref<10xi32>) -> i32
  memref.atomic_rmw andi %ival, %I[%i] : (i32, memref<10xi32>) -> i32
  memref.atomic_rmw xori %ival, %I[%i] : (i32, memref<10xi32>) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @atomic_rmw(%arg0: memref<10xi32>, %arg1: i32, %arg2: memref<10xf32>, %arg3: f32, %arg4: index) {
    %0 = memref.atomic_rmw assign %arg3, %arg2[%arg4] : (f32, memref<10xf32>) -> f32
    %1 = memref.atomic_rmw addi %arg1, %arg0[%arg4] : (i32, memref<10xi32>) -> i32
    %2 = memref.atomic_rmw maxs %arg1, %arg0[%arg4] : (i32, memref<10xi32>) -> i32
    %3 = memref.atomic_rmw mins %arg1, %arg0[%arg4] : (i32, memref<10xi32>) -> i32
    %4 = memref.atomic_rmw maxu %arg1, %arg0[%arg4] : (i32, memref<10xi32>) -> i32
    %5 = memref.atomic_rmw minu %arg1, %arg0[%arg4] : (i32, memref<10xi32>) -> i32
    %6 = memref.atomic_rmw addf %arg3, %arg2[%arg4] : (f32, memref<10xf32>) -> f32
    %7 = memref.atomic_rmw maximumf %arg3, %arg2[%arg4] : (f32, memref<10xf32>) -> f32
    %8 = memref.atomic_rmw maxnumf %arg3, %arg2[%arg4] : (f32, memref<10xf32>) -> f32
    %9 = memref.atomic_rmw minimumf %arg3, %arg2[%arg4] : (f32, memref<10xf32>) -> f32
    %10 = memref.atomic_rmw minnumf %arg3, %arg2[%arg4] : (f32, memref<10xf32>) -> f32
    %11 = memref.atomic_rmw ori %arg1, %arg0[%arg4] : (i32, memref<10xi32>) -> i32
    %12 = memref.atomic_rmw andi %arg1, %arg0[%arg4] : (i32, memref<10xi32>) -> i32
    %13 = memref.atomic_rmw xori %arg1, %arg0[%arg4] : (i32, memref<10xi32>) -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xi32>, i32, memref<10xf32>, f32, index) -> (), sym_name = "atomic_rmw"}> ({
  ^bb0(%arg0: memref<10xi32>, %arg1: i32, %arg2: memref<10xf32>, %arg3: f32, %arg4: index):
    %0 = "memref.atomic_rmw"(%arg3, %arg2, %arg4) <{kind = 3 : i64}> : (f32, memref<10xf32>, index) -> f32
    %1 = "memref.atomic_rmw"(%arg1, %arg0, %arg4) <{kind = 1 : i64}> : (i32, memref<10xi32>, index) -> i32
    %2 = "memref.atomic_rmw"(%arg1, %arg0, %arg4) <{kind = 6 : i64}> : (i32, memref<10xi32>, index) -> i32
    %3 = "memref.atomic_rmw"(%arg1, %arg0, %arg4) <{kind = 10 : i64}> : (i32, memref<10xi32>, index) -> i32
    %4 = "memref.atomic_rmw"(%arg1, %arg0, %arg4) <{kind = 7 : i64}> : (i32, memref<10xi32>, index) -> i32
    %5 = "memref.atomic_rmw"(%arg1, %arg0, %arg4) <{kind = 11 : i64}> : (i32, memref<10xi32>, index) -> i32
    %6 = "memref.atomic_rmw"(%arg3, %arg2, %arg4) <{kind = 0 : i64}> : (f32, memref<10xf32>, index) -> f32
    %7 = "memref.atomic_rmw"(%arg3, %arg2, %arg4) <{kind = 4 : i64}> : (f32, memref<10xf32>, index) -> f32
    %8 = "memref.atomic_rmw"(%arg3, %arg2, %arg4) <{kind = 5 : i64}> : (f32, memref<10xf32>, index) -> f32
    %9 = "memref.atomic_rmw"(%arg3, %arg2, %arg4) <{kind = 8 : i64}> : (f32, memref<10xf32>, index) -> f32
    %10 = "memref.atomic_rmw"(%arg3, %arg2, %arg4) <{kind = 9 : i64}> : (f32, memref<10xf32>, index) -> f32
    %11 = "memref.atomic_rmw"(%arg1, %arg0, %arg4) <{kind = 14 : i64}> : (i32, memref<10xi32>, index) -> i32
    %12 = "memref.atomic_rmw"(%arg1, %arg0, %arg4) <{kind = 2 : i64}> : (i32, memref<10xi32>, index) -> i32
    %13 = "memref.atomic_rmw"(%arg1, %arg0, %arg4) <{kind = 15 : i64}> : (i32, memref<10xi32>, index) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept memref_types_cover_1 {
            input: r#"#map_ceildiv = affine_map<(i) -> (i ceildiv 42)>
#map_ceildiv_dynamic_divisor = affine_map<(i)[s] -> (i ceildiv s)>
func.func @affine_parallel_with_reductions_i64(%arg0: memref<3x3xi64>, %arg1: memref<3x3xi64>) -> (i64, i64) {
  %0:2 = affine.parallel (%kx, %ky) = (0, 0) to (2, 2) reduce ("addi", "muli") -> (i64, i64) {
            %1 = affine.load %arg0[%kx, %ky] : memref<3x3xi64>
            %2 = affine.load %arg1[%kx, %ky] : memref<3x3xi64>
            %3 = arith.muli %1, %2 : i64
            %4 = arith.addi %1, %2 : i64
            affine.yield %3, %4 : i64, i64
          }
  return %0#0, %0#1 : i64, i64
}
"#,
            custom: r#"module {
  func.func @affine_parallel_with_reductions_i64(%arg0: memref<3x3xi64>, %arg1: memref<3x3xi64>) -> (i64, i64) {
    %0:2 = affine.parallel (%arg2, %arg3) = (0, 0) to (2, 2) reduce ("addi", "muli") -> (i64, i64) {
      %1 = affine.load %arg0[%arg2, %arg3] : memref<3x3xi64>
      %2 = affine.load %arg1[%arg2, %arg3] : memref<3x3xi64>
      %3 = arith.muli %1, %2 : i64
      %4 = arith.addi %1, %2 : i64
      affine.yield %3, %4 : i64, i64
    }
    return %0#0, %0#1 : i64, i64
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
#map1 = affine_map<() -> (0, 0)>
#map2 = affine_map<() -> (2, 2)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<3x3xi64>, memref<3x3xi64>) -> (i64, i64), sym_name = "affine_parallel_with_reductions_i64"}> ({
  ^bb0(%arg0: memref<3x3xi64>, %arg1: memref<3x3xi64>):
    %0:2 = "affine.parallel"() <{lowerBoundsGroups = dense<1> : tensor<2xi32>, lowerBoundsMap = #map1, reductions = [1, 13], steps = [1, 1], upperBoundsGroups = dense<1> : tensor<2xi32>, upperBoundsMap = #map2}> ({
    ^bb0(%arg2: index, %arg3: index):
      %1 = "affine.load"(%arg0, %arg2, %arg3) <{map = #map}> : (memref<3x3xi64>, index, index) -> i64
      %2 = "affine.load"(%arg1, %arg2, %arg3) <{map = #map}> : (memref<3x3xi64>, index, index) -> i64
      %3 = "arith.muli"(%1, %2) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
      %4 = "arith.addi"(%1, %2) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
      "affine.yield"(%3, %4) : (i64, i64) -> ()
    }) : () -> (i64, i64)
    "func.return"(%0#0, %0#1) : (i64, i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept memref_types_cover_2 {
            input: r#"#map_ceildiv = affine_map<(i) -> (i ceildiv 42)>
#map_ceildiv_dynamic_divisor = affine_map<(i)[s] -> (i ceildiv s)>
func.func @affine_parallel_with_reductions(%arg0: memref<3x3xf32>, %arg1: memref<3x3xf32>) -> (f32, f32) {
  %0:2 = affine.parallel (%kx, %ky) = (0, 0) to (2, 2) reduce ("addf", "mulf") -> (f32, f32) {
            %1 = affine.load %arg0[%kx, %ky] : memref<3x3xf32>
            %2 = affine.load %arg1[%kx, %ky] : memref<3x3xf32>
            %3 = arith.mulf %1, %2 : f32
            %4 = arith.addf %1, %2 : f32
            affine.yield %3, %4 : f32, f32
          }
  return %0#0, %0#1 : f32, f32
}

/////////////////////////////////////////////////////////////////////
"#,
            custom: r#"module {
  func.func @affine_parallel_with_reductions(%arg0: memref<3x3xf32>, %arg1: memref<3x3xf32>) -> (f32, f32) {
    %0:2 = affine.parallel (%arg2, %arg3) = (0, 0) to (2, 2) reduce ("addf", "mulf") -> (f32, f32) {
      %1 = affine.load %arg0[%arg2, %arg3] : memref<3x3xf32>
      %2 = affine.load %arg1[%arg2, %arg3] : memref<3x3xf32>
      %3 = arith.mulf %1, %2 : f32
      %4 = arith.addf %1, %2 : f32
      affine.yield %3, %4 : f32, f32
    }
    return %0#0, %0#1 : f32, f32
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
#map1 = affine_map<() -> (0, 0)>
#map2 = affine_map<() -> (2, 2)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<3x3xf32>, memref<3x3xf32>) -> (f32, f32), sym_name = "affine_parallel_with_reductions"}> ({
  ^bb0(%arg0: memref<3x3xf32>, %arg1: memref<3x3xf32>):
    %0:2 = "affine.parallel"() <{lowerBoundsGroups = dense<1> : tensor<2xi32>, lowerBoundsMap = #map1, reductions = [0, 12], steps = [1, 1], upperBoundsGroups = dense<1> : tensor<2xi32>, upperBoundsMap = #map2}> ({
    ^bb0(%arg2: index, %arg3: index):
      %1 = "affine.load"(%arg0, %arg2, %arg3) <{map = #map}> : (memref<3x3xf32>, index, index) -> f32
      %2 = "affine.load"(%arg1, %arg2, %arg3) <{map = #map}> : (memref<3x3xf32>, index, index) -> f32
      %3 = "arith.mulf"(%1, %2) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %4 = "arith.addf"(%1, %2) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "affine.yield"(%3, %4) : (f32, f32) -> ()
    }) : () -> (f32, f32)
    "func.return"(%0#0, %0#1) : (f32, f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept memref_rule_cover_4 {
            input: r#"func.func @alloc() {
^bb0:
  // Test simple alloc.
  %0 = memref.alloc() : memref<1024x64xf32, affine_map<(d0, d1) -> (d0, d1)>, 1>

  %c0 = "arith.constant"() {value = 0: index} : () -> index
  %c1 = "arith.constant"() {value = 1: index} : () -> index

  // Test alloc with dynamic dimensions.
  %1 = memref.alloc(%c0, %c1) : memref<?x?xf32, affine_map<(d0, d1) -> (d0, d1)>, 1>

  // Test alloc with no dynamic dimensions and one symbol.
  %2 = memref.alloc()[%c0] : memref<2x4xf32, affine_map<(d0, d1)[s0] -> ((d0 + s0), d1)>, 1>

  // Test alloc with dynamic dimensions and one symbol.
  %3 = memref.alloc(%c1)[%c0] : memref<2x?xf32, affine_map<(d0, d1)[s0] -> (d0 + s0, d1)>, 1>

  // Alloc with no mappings.
  // b/116054838 Parser crash while parsing ill-formed AllocOp
  %4 = memref.alloc() : memref<2 x i32>

  return
}

func.func @alloca() {
^bb0:
  // Test simple alloc.
  %0 = memref.alloca() : memref<1024x64xf32, affine_map<(d0, d1) -> (d0, d1)>, 1>

  %c0 = "arith.constant"() {value = 0: index} : () -> index
  %c1 = "arith.constant"() {value = 1: index} : () -> index

  // Test alloca with dynamic dimensions.
  %1 = memref.alloca(%c0, %c1) : memref<?x?xf32, affine_map<(d0, d1) -> (d0, d1)>, 1>

  // Test alloca with no dynamic dimensions and one symbol.
  %2 = memref.alloca()[%c0] : memref<2x4xf32, affine_map<(d0, d1)[s0] -> ((d0 + s0), d1)>, 1>

  // Test alloca with dynamic dimensions and one symbol.
  %3 = memref.alloca(%c1)[%c0] : memref<2x?xf32, affine_map<(d0, d1)[s0] -> (d0 + s0, d1)>, 1>

  // Alloca with no mappings, but with alignment.
  %4 = memref.alloca() {alignment = 64} : memref<2 x i32>

  return
}

func.func @dealloc() {
^bb0:
  %0 = memref.alloc() : memref<1024x64xf32, affine_map<(d0, d1) -> (d0, d1)>, 0>

  memref.dealloc %0 : memref<1024x64xf32, affine_map<(d0, d1) -> (d0, d1)>, 0>
  return
}

func.func @load_store() {
^bb0:
  %0 = memref.alloc() : memref<1024x64xf32, affine_map<(d0, d1) -> (d0, d1)>, 1>

  %1 = arith.constant 0 : index
  %2 = arith.constant 1 : index

  %3 = memref.load %0[%1, %2] : memref<1024x64xf32, affine_map<(d0, d1) -> (d0, d1)>, 1>

  memref.store %3, %0[%1, %2] : memref<1024x64xf32, affine_map<(d0, d1) -> (d0, d1)>, 1>

  return
}

func.func @dma_ops() {
  %c0 = arith.constant 0 : index
  %stride = arith.constant 32 : index
  %elt_per_stride = arith.constant 16 : index

  %A = memref.alloc() : memref<256 x f32, affine_map<(d0) -> (d0)>, 0>
  %Ah = memref.alloc() : memref<256 x f32, affine_map<(d0) -> (d0)>, 1>
  %tag = memref.alloc() : memref<1 x f32>

  %num_elements = arith.constant 256 : index

  memref.dma_start %A[%c0], %Ah[%c0], %num_elements, %tag[%c0] : memref<256 x f32>, memref<256 x f32, 1>, memref<1 x f32>
  memref.dma_wait %tag[%c0], %num_elements : memref<1 x f32>

  // DMA with strides
  memref.dma_start %A[%c0], %Ah[%c0], %num_elements, %tag[%c0], %stride, %elt_per_stride : memref<256 x f32>, memref<256 x f32, 1>, memref<1 x f32>
  memref.dma_wait %tag[%c0], %num_elements : memref<1 x f32>

  return
}

func.func @memref_reinterpret_cast(%in: memref<?xf32>)
    -> memref<10x?xf32, strided<[?, 1], offset: ?>> {
  %c0 = arith.constant 0 : index
  %c10 = arith.constant 10 : index
  %out = memref.reinterpret_cast %in to
           offset: [%c0], sizes: [10, %c10], strides: [%c10, 1]
           : memref<?xf32> to memref<10x?xf32, strided<[?, 1], offset: ?>>
  return %out : memref<10x?xf32, strided<[?, 1], offset: ?>>
}

func.func @memref_reinterpret_cast_static_to_dynamic_sizes(%in: memref<?xf32>)
    -> memref<10x?xf32, strided<[?, 1], offset: ?>> {
  %out = memref.reinterpret_cast %in to
           offset: [1], sizes: [10, 10], strides: [1, 1]
           : memref<?xf32> to memref<10x?xf32, strided<[?, 1], offset: ?>>
  return %out : memref<10x?xf32, strided<[?, 1], offset: ?>>
}

func.func @memref_reinterpret_cast_dynamic_offset(%in: memref<?xf32>, %offset: index)
    -> memref<10x?xf32, strided<[?, 1], offset: ?>> {
  %out = memref.reinterpret_cast %in to
           offset: [%offset], sizes: [10, 10], strides: [1, 1]
           : memref<?xf32> to memref<10x?xf32, strided<[?, 1], offset: ?>>
  return %out : memref<10x?xf32, strided<[?, 1], offset: ?>>
}

func.func @memref_reshape(%unranked: memref<*xf32>, %shape1: memref<1xi32>,
         %shape2: memref<2xi32>, %shape3: memref<?xi32>) -> memref<*xf32> {
  %dyn_vec = memref.reshape %unranked(%shape1)
               : (memref<*xf32>, memref<1xi32>) -> memref<?xf32>
  %dyn_mat = memref.reshape %dyn_vec(%shape2)
               : (memref<?xf32>, memref<2xi32>) -> memref<?x?xf32>
  %new_unranked = memref.reshape %dyn_mat(%shape3)
               : (memref<?x?xf32>, memref<?xi32>) -> memref<*xf32>
  return %new_unranked : memref<*xf32>
}

memref.global @memref0 : memref<2xf32>

memref.global constant @memref1 : memref<2xf32> = dense<[0.0, 1.0]>

memref.global @memref2 : memref<2xf32>  = uninitialized

memref.global "private" @memref3 : memref<2xf32>  = uninitialized

memref.global "private" constant @memref4 : memref<2xf32>  = uninitialized

"memref.global"() <{constant, initial_value = dense<1.000000e+00> : tensor<1xf16>, sym_name = "memref5", sym_visibility = "private", type = memref<1xf16, 42 : i32>}> : () -> ()

func.func @read_global_memref() {
  %0 = memref.get_global @memref0 : memref<2xf32>
  return
}

func.func @memref_copy() {
  %0 = memref.alloc() : memref<2xf32>
  %1 = memref.cast %0 : memref<2xf32> to memref<*xf32>
  %2 = memref.alloc() : memref<2xf32>
  %3 = memref.cast %0 : memref<2xf32> to memref<*xf32>
  memref.copy %1, %3 : memref<*xf32> to memref<*xf32>
  return
}

func.func @memref_dealloc() {
  %0 = memref.alloc() : memref<2xf32>
  %1 = memref.cast %0 : memref<2xf32> to memref<*xf32>
  memref.dealloc %1 : memref<*xf32>
  return
}


func.func @memref_alloca_scope() {
  memref.alloca_scope {
  }
  return
}

func.func @memref_cast(%arg0: memref<4xf32>, %arg1 : memref<?xf32>, %arg2 : memref<64x16x4xf32, strided<[64, 4, 1], offset: 0>>, %arg3 : memref<4x1x8xf32, strided<[32, 16, 1]>>, %arg4 : memref<4x?x8xf32, strided<[32, 8, 1]>>) {
  %0 = memref.cast %arg0 : memref<4xf32> to memref<?xf32>

  %1 = memref.cast %arg1 : memref<?xf32> to memref<4xf32>

  %2 = memref.cast %arg2 : memref<64x16x4xf32, strided<[64, 4, 1], offset: 0>> to memref<64x16x4xf32, strided<[?, ?, ?], offset: ?>>

  %3 = memref.cast %2 : memref<64x16x4xf32, strided<[?, ?, ?], offset: ?>> to memref<64x16x4xf32, strided<[64, 4, 1], offset: 0>>

  %4 = memref.cast %1 : memref<4xf32> to memref<*xf32>

  %5 = memref.cast %4 : memref<*xf32> to memref<4xf32>

  %6 = memref.cast %arg3 : memref<4x1x8xf32, strided<[32, 16, 1]>> to memref<4x?x8xf32, strided<[32, 8, 1]>>

  %7 = memref.cast %arg4 : memref<4x?x8xf32, strided<[32, 8, 1]>> to memref<4x1x8xf32, strided<[32, 16, 1]>>

  %8 = memref.cast %4 : memref<*xf32> to memref<*xf32>
  return
}

// Check that unranked memrefs with non-default memory space roundtrip
// properly.
func.func private @unranked_memref_roundtrip(memref<*xf32, 4>)

func.func @load_store_prefetch(memref<4x4xi32>, index) {
^bb0(%0: memref<4x4xi32>, %1: index):
  %2 = "memref.load"(%0, %1, %1) : (memref<4x4xi32>, index, index)->i32

  %3 = memref.load %0[%1, %1] : memref<4x4xi32>

  memref.prefetch %0[%1, %1], write, locality<1>, data : memref<4x4xi32>

  memref.prefetch %0[%1, %1], read, locality<3>, instr : memref<4x4xi32>

  return
}

// Test with zero-dimensional operands using no index in load/store.
func.func @zero_dim_no_idx(%arg0 : memref<i32>, %arg1 : memref<i32>, %arg2 : memref<i32>) {
  %0 = memref.load %arg0[] : memref<i32>
  memref.store %0, %arg1[] : memref<i32>
  return
}


func.func @load_store_alignment(%memref: memref<4xi32>) {
  %c0 = arith.constant 0 : index
  %val = memref.load %memref[%c0] { alignment = 16 } : memref<4xi32>
  memref.store %val, %memref[%c0] { alignment = 16 } : memref<4xi32>
  return
}

func.func @load_invariant(%memref: memref<4xi32>) {
  %c0 = arith.constant 0 : index
  %val = memref.load %memref[%c0] { invariant = true } : memref<4xi32>
  return
}

func.func @memref_view(%arg0 : index, %arg1 : index, %arg2 : index) {
  %0 = memref.alloc() : memref<2048xi8>
  // Test two dynamic sizes and dynamic offset.
  %1 = memref.view %0[%arg2][%arg0, %arg1] : memref<2048xi8> to memref<?x?xf32>

  // Test one dynamic size and dynamic offset.
  %3 = memref.view %0[%arg2][%arg1] : memref<2048xi8> to memref<4x?xf32>

  // Test static sizes and static offset.
  %c0 = arith.constant 0: index
  %5 = memref.view %0[%c0][] : memref<2048xi8> to memref<64x4xf32>
  return
}

func.func @assume_alignment(%0: memref<4x4xf16>) {
  %1 = memref.assume_alignment %0, 16 : memref<4x4xf16>
  return
}

func.func @distinct_objects(%arg0: memref<?xf16>, %arg1: memref<?xf32>, %arg2: memref<?xf64>) -> (memref<?xf16>, memref<?xf32>, memref<?xf64>) {
  %1, %2, %3 = memref.distinct_objects %arg0, %arg1, %arg2 : memref<?xf16>, memref<?xf32>, memref<?xf64>
  return %1, %2, %3 : memref<?xf16>, memref<?xf32>, memref<?xf64>
}

func.func @expand_collapse_shape_static(
    %arg0: memref<3x4x5xf32>,
    %arg1: tensor<3x4x5xf32>,
    %arg2: tensor<3x?x5xf32>,
    %arg3: memref<30x20xf32, strided<[4000, 2], offset: 100>>,
    %arg4: memref<1x5xf32, strided<[5, 1], offset: ?>>,
    %arg5: memref<f32>,
    %arg6: memref<3x4x5xf32, strided<[240, 60, 10], offset: 0>>,
    %arg7: memref<1x2049xi64, strided<[?, ?], offset: ?>>,
    %arg8: memref<1x1x1024xi8, strided<[40960, 4096, 1], offset: 0>>,
    %arg9: memref<24x1x1x1024xi8, strided<[40960, 40960, 4096, 1], offset: 0>>) {
  // Reshapes that collapse and expand back a contiguous buffer.
  %0 = memref.collapse_shape %arg0 [[0, 1], [2]] :
    memref<3x4x5xf32> into memref<12x5xf32>

  %r0 = memref.expand_shape %0 [[0, 1], [2]] output_shape [3, 4, 5] :
    memref<12x5xf32> into memref<3x4x5xf32>

  %1 = memref.collapse_shape %arg0 [[0], [1, 2]] :
    memref<3x4x5xf32> into memref<3x20xf32>

  %r1 = memref.expand_shape %1 [[0], [1, 2]] output_shape [3, 4, 5] :
    memref<3x20xf32> into memref<3x4x5xf32>

  %2 = memref.collapse_shape %arg0 [[0, 1, 2]] :
    memref<3x4x5xf32> into memref<60xf32>

  %r2 = memref.expand_shape %2 [[0, 1, 2]] output_shape [3, 4, 5] :
      memref<60xf32> into memref<3x4x5xf32>

  %r5 = memref.expand_shape %arg5 [] output_shape [1, 1] :
      memref<f32> into memref<1x1xf32>

// Reshapes with a custom layout map.
  %l0 = memref.expand_shape %arg3 [[0], [1, 2]] output_shape [30, 4, 5] :
      memref<30x20xf32, strided<[4000, 2], offset: 100>>
      into memref<30x4x5xf32, strided<[4000, 10, 2], offset: 100>>

  %l1 = memref.expand_shape %arg3 [[0, 1], [2]] output_shape [2, 15, 20] :
      memref<30x20xf32, strided<[4000, 2], offset: 100>>
      into memref<2x15x20xf32, strided<[60000, 4000, 2], offset: 100>>

  %r4 = memref.expand_shape %arg4 [[0], [1, 2]] output_shape [1, 1, 5] :
      memref<1x5xf32, strided<[5, 1], offset: ?>> into
      memref<1x1x5xf32, strided<[5, 5, 1], offset: ?>>

  // Note: Only the collapsed two shapes are contiguous in the follow test case.
  %r6 = memref.collapse_shape %arg6 [[0, 1], [2]] :
      memref<3x4x5xf32, strided<[240, 60, 10], offset: 0>> into
      memref<12x5xf32, strided<[60, 10], offset: 0>>

  %r7 = memref.collapse_shape %arg7 [[0, 1]] :
      memref<1x2049xi64, strided<[?, ?], offset: ?>> into
      memref<2049xi64, strided<[?], offset: ?>>

    // %arg8: memref<1x1x1024xi8, strided<[40960, 4096, 1], offset: 0>>,
    // %arg9: memref<24x1x1x1024xi8, strided<[40960, 40960, 4096, 1], offset: 0>>) {

  %r8 = memref.collapse_shape %arg8 [[0, 1, 2]] :
      memref<1x1x1024xi8, strided<[40960, 4096, 1], offset: 0>> into
      memref<1024xi8, strided<[1], offset: 0>>

  %r9 = memref.collapse_shape %arg9 [[0], [1, 2, 3]] :
      memref<24x1x1x1024xi8, strided<[40960, 40960, 4096, 1], offset: 0>> into
      memref<24x1024xi8, strided<[40960, 1], offset: 0>>

  // Reshapes that expand and collapse back a contiguous buffer with some 1's.
  %3 = memref.expand_shape %arg0 [[0, 1], [2], [3, 4]] output_shape [1, 3, 4, 1, 5]:
    memref<3x4x5xf32> into memref<1x3x4x1x5xf32>

  %r3 = memref.collapse_shape %3 [[0, 1], [2], [3, 4]] :
    memref<1x3x4x1x5xf32> into memref<3x4x5xf32>

  // Reshapes on tensors.
  %t0 = tensor.expand_shape %arg1 [[0, 1], [2], [3, 4]] output_shape [1, 3, 4, 1, 5] :
    tensor<3x4x5xf32> into tensor<1x3x4x1x5xf32>

  %rt0 = tensor.collapse_shape %t0 [[0, 1], [2], [3, 4]] :
    tensor<1x3x4x1x5xf32> into tensor<3x4x5xf32>

  %c1 = arith.constant 1 : index
  %sz1 = tensor.dim %arg2, %c1 : tensor<3x?x5xf32>
  %t1 = tensor.expand_shape %arg2 [[0, 1], [2], [3, 4]] output_shape [1, 3, %sz1, 1, 5] :
    tensor<3x?x5xf32> into tensor<1x3x?x1x5xf32>

  %rt1 = tensor.collapse_shape %t1 [[0], [1, 2], [3, 4]] :
    tensor<1x3x?x1x5xf32> into tensor<1x?x5xf32>
  return
}

func.func @expand_collapse_shape_dynamic(%arg0: memref<?x?x?xf32>,
         %arg1: memref<?x?x?xf32, strided<[?, ?, 1], offset: 0>>,
         %arg2: memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>,
         %arg3: memref<?x42xf32, strided<[42, 1], offset: 0>>,
         %arg4: index,
         %arg5: index,
         %arg6: index,
         %arg7: memref<4x?x4xf32>,
         %arg8: memref<1x1x18x?xf32, strided<[?, ?, ?, 1], offset: ?>>,
         %arg9: memref<3x3x1x96xf32, strided<[288, 96, 96, 1], offset: 864>>) {

  %0 = memref.collapse_shape %arg0 [[0, 1], [2]] :
    memref<?x?x?xf32> into memref<?x?xf32>

  %r0 = memref.expand_shape %0 [[0, 1], [2]] output_shape [%arg4, 4, %arg5] :
    memref<?x?xf32> into memref<?x4x?xf32>

  %1 = memref.collapse_shape %arg1 [[0, 1], [2]] :
    memref<?x?x?xf32, strided<[?, ?, 1], offset: 0>> into
    memref<?x?xf32, strided<[?, 1], offset: 0>>

  %r1 = memref.expand_shape %1 [[0, 1], [2]] output_shape [%arg4, 4, %arg5] :
    memref<?x?xf32, strided<[?, 1], offset: 0>> into
    memref<?x4x?xf32, strided<[?, ?, 1], offset: 0>>

  %2 = memref.collapse_shape %arg2 [[0, 1], [2]] :
    memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>> into
    memref<?x?xf32, strided<[?, 1], offset: ?>>

  %r2 = memref.expand_shape %2 [[0, 1], [2]] output_shape [%arg4, 4, %arg5] :
    memref<?x?xf32, strided<[?, 1], offset: ?>> into
    memref<?x4x?xf32, strided<[?, ?, 1], offset: ?>>

  %3 = memref.collapse_shape %arg3 [[0, 1]] :
    memref<?x42xf32, strided<[42, 1], offset: 0>> into
    memref<?xf32, strided<[1]>>

  %r3 = memref.expand_shape %3 [[0, 1]] output_shape [%arg6, 42] :
    memref<?xf32, strided<[1]>> into memref<?x42xf32>

  %4 = memref.expand_shape %arg7 [[0, 1], [2], [3, 4]] output_shape [2, 2, %arg4, 2, 2]
        : memref<4x?x4xf32> into memref<2x2x?x2x2xf32>

  %5 = memref.collapse_shape %arg8 [[0, 1], [2], [3]] : memref<1x1x18x?xf32, strided<[?, ?, ?, 1], offset: ?>> into memref<1x18x?xf32, strided<[?, ?, 1], offset: ?>>

  %6 = memref.collapse_shape %arg9 [[0], [1, 2, 3]] :
    memref<3x3x1x96xf32, strided<[288, 96, 96, 1], offset: 864>> into
    memref<3x288xf32, strided<[288, 1], offset: 864>>
  return
}

func.func @expand_collapse_shape_zero_dim(%arg0 : memref<1x1xf32>, %arg1 : memref<f32>)
    -> (memref<f32>, memref<1x1xf32>) {
  %0 = memref.collapse_shape %arg0 [] : memref<1x1xf32> into memref<f32>
  %1 = memref.expand_shape %0 [] output_shape [1, 1] : memref<f32> into memref<1x1xf32>
  return %0, %1 : memref<f32>, memref<1x1xf32>
}

func.func @collapse_shape_to_dynamic
  (%arg0: memref<?x?x?x4x?xf32>) -> memref<?x?x?xf32> {
  %0 = memref.collapse_shape %arg0 [[0], [1], [2, 3, 4]] :
    memref<?x?x?x4x?xf32> into memref<?x?x?xf32>
  return %0 : memref<?x?x?xf32>
}
"#,
            custom: r#"#map = affine_map<(d0, d1)[s0] -> (d0 + s0, d1)>
module {
  func.func @alloc() {
    %alloc = memref.alloc() : memref<1024x64xf32, 1>
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %alloc_0 = memref.alloc(%c0, %c1) : memref<?x?xf32, 1>
    %alloc_1 = memref.alloc()[%c0] : memref<2x4xf32, #map, 1>
    %alloc_2 = memref.alloc(%c1)[%c0] : memref<2x?xf32, #map, 1>
    %alloc_3 = memref.alloc() : memref<2xi32>
    return
  }
  func.func @alloca() {
    %alloca = memref.alloca() : memref<1024x64xf32, 1>
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %alloca_0 = memref.alloca(%c0, %c1) : memref<?x?xf32, 1>
    %alloca_1 = memref.alloca()[%c0] : memref<2x4xf32, #map, 1>
    %alloca_2 = memref.alloca(%c1)[%c0] : memref<2x?xf32, #map, 1>
    %alloca_3 = memref.alloca() {alignment = 64 : i64} : memref<2xi32>
    return
  }
  func.func @dealloc() {
    %alloc = memref.alloc() : memref<1024x64xf32>
    memref.dealloc %alloc : memref<1024x64xf32>
    return
  }
  func.func @load_store() {
    %alloc = memref.alloc() : memref<1024x64xf32, 1>
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %0 = memref.load %alloc[%c0, %c1] : memref<1024x64xf32, 1>
    memref.store %0, %alloc[%c0, %c1] : memref<1024x64xf32, 1>
    return
  }
  func.func @dma_ops() {
    %c0 = arith.constant 0 : index
    %c32 = arith.constant 32 : index
    %c16 = arith.constant 16 : index
    %alloc = memref.alloc() : memref<256xf32>
    %alloc_0 = memref.alloc() : memref<256xf32, 1>
    %alloc_1 = memref.alloc() : memref<1xf32>
    %c256 = arith.constant 256 : index
    memref.dma_start %alloc[%c0], %alloc_0[%c0], %c256, %alloc_1[%c0] : memref<256xf32>, memref<256xf32, 1>, memref<1xf32>
    memref.dma_wait %alloc_1[%c0], %c256 : memref<1xf32>
    memref.dma_start %alloc[%c0], %alloc_0[%c0], %c256, %alloc_1[%c0], %c32, %c16 : memref<256xf32>, memref<256xf32, 1>, memref<1xf32>
    memref.dma_wait %alloc_1[%c0], %c256 : memref<1xf32>
    return
  }
  func.func @memref_reinterpret_cast(%arg0: memref<?xf32>) -> memref<10x?xf32, strided<[?, 1], offset: ?>> {
    %c0 = arith.constant 0 : index
    %c10 = arith.constant 10 : index
    %reinterpret_cast = memref.reinterpret_cast %arg0 to offset: [%c0], sizes: [10, %c10], strides: [%c10, 1] : memref<?xf32> to memref<10x?xf32, strided<[?, 1], offset: ?>>
    return %reinterpret_cast : memref<10x?xf32, strided<[?, 1], offset: ?>>
  }
  func.func @memref_reinterpret_cast_static_to_dynamic_sizes(%arg0: memref<?xf32>) -> memref<10x?xf32, strided<[?, 1], offset: ?>> {
    %reinterpret_cast = memref.reinterpret_cast %arg0 to offset: [1], sizes: [10, 10], strides: [1, 1] : memref<?xf32> to memref<10x?xf32, strided<[?, 1], offset: ?>>
    return %reinterpret_cast : memref<10x?xf32, strided<[?, 1], offset: ?>>
  }
  func.func @memref_reinterpret_cast_dynamic_offset(%arg0: memref<?xf32>, %arg1: index) -> memref<10x?xf32, strided<[?, 1], offset: ?>> {
    %reinterpret_cast = memref.reinterpret_cast %arg0 to offset: [%arg1], sizes: [10, 10], strides: [1, 1] : memref<?xf32> to memref<10x?xf32, strided<[?, 1], offset: ?>>
    return %reinterpret_cast : memref<10x?xf32, strided<[?, 1], offset: ?>>
  }
  func.func @memref_reshape(%arg0: memref<*xf32>, %arg1: memref<1xi32>, %arg2: memref<2xi32>, %arg3: memref<?xi32>) -> memref<*xf32> {
    %reshape = memref.reshape %arg0(%arg1) : (memref<*xf32>, memref<1xi32>) -> memref<?xf32>
    %reshape_0 = memref.reshape %reshape(%arg2) : (memref<?xf32>, memref<2xi32>) -> memref<?x?xf32>
    %reshape_1 = memref.reshape %reshape_0(%arg3) : (memref<?x?xf32>, memref<?xi32>) -> memref<*xf32>
    return %reshape_1 : memref<*xf32>
  }
  memref.global @memref0 : memref<2xf32>
  memref.global constant @memref1 : memref<2xf32> = dense<[0.000000e+00, 1.000000e+00]>
  memref.global @memref2 : memref<2xf32> = uninitialized
  memref.global "private" @memref3 : memref<2xf32> = uninitialized
  memref.global "private" constant @memref4 : memref<2xf32> = uninitialized
  memref.global "private" constant @memref5 : memref<1xf16, 42 : i32> = dense<1.000000e+00>
  func.func @read_global_memref() {
    %0 = memref.get_global @memref0 : memref<2xf32>
    return
  }
  func.func @memref_copy() {
    %alloc = memref.alloc() : memref<2xf32>
    %cast = memref.cast %alloc : memref<2xf32> to memref<*xf32>
    %alloc_0 = memref.alloc() : memref<2xf32>
    %cast_1 = memref.cast %alloc : memref<2xf32> to memref<*xf32>
    memref.copy %cast, %cast_1 : memref<*xf32> to memref<*xf32>
    return
  }
  func.func @memref_dealloc() {
    %alloc = memref.alloc() : memref<2xf32>
    %cast = memref.cast %alloc : memref<2xf32> to memref<*xf32>
    memref.dealloc %cast : memref<*xf32>
    return
  }
  func.func @memref_alloca_scope() {
    memref.alloca_scope  {
    }
    return
  }
  func.func @memref_cast(%arg0: memref<4xf32>, %arg1: memref<?xf32>, %arg2: memref<64x16x4xf32, strided<[64, 4, 1]>>, %arg3: memref<4x1x8xf32, strided<[32, 16, 1]>>, %arg4: memref<4x?x8xf32, strided<[32, 8, 1]>>) {
    %cast = memref.cast %arg0 : memref<4xf32> to memref<?xf32>
    %cast_0 = memref.cast %arg1 : memref<?xf32> to memref<4xf32>
    %cast_1 = memref.cast %arg2 : memref<64x16x4xf32, strided<[64, 4, 1]>> to memref<64x16x4xf32, strided<[?, ?, ?], offset: ?>>
    %cast_2 = memref.cast %cast_1 : memref<64x16x4xf32, strided<[?, ?, ?], offset: ?>> to memref<64x16x4xf32, strided<[64, 4, 1]>>
    %cast_3 = memref.cast %cast_0 : memref<4xf32> to memref<*xf32>
    %cast_4 = memref.cast %cast_3 : memref<*xf32> to memref<4xf32>
    %cast_5 = memref.cast %arg3 : memref<4x1x8xf32, strided<[32, 16, 1]>> to memref<4x?x8xf32, strided<[32, 8, 1]>>
    %cast_6 = memref.cast %arg4 : memref<4x?x8xf32, strided<[32, 8, 1]>> to memref<4x1x8xf32, strided<[32, 16, 1]>>
    %cast_7 = memref.cast %cast_3 : memref<*xf32> to memref<*xf32>
    return
  }
  func.func private @unranked_memref_roundtrip(memref<*xf32, 4>)
  func.func @load_store_prefetch(%arg0: memref<4x4xi32>, %arg1: index) {
    %0 = memref.load %arg0[%arg1, %arg1] : memref<4x4xi32>
    %1 = memref.load %arg0[%arg1, %arg1] : memref<4x4xi32>
    memref.prefetch %arg0[%arg1, %arg1], write, locality<1>, data : memref<4x4xi32>
    memref.prefetch %arg0[%arg1, %arg1], read, locality<3>, instr : memref<4x4xi32>
    return
  }
  func.func @zero_dim_no_idx(%arg0: memref<i32>, %arg1: memref<i32>, %arg2: memref<i32>) {
    %0 = memref.load %arg0[] : memref<i32>
    memref.store %0, %arg1[] : memref<i32>
    return
  }
  func.func @load_store_alignment(%arg0: memref<4xi32>) {
    %c0 = arith.constant 0 : index
    %0 = memref.load %arg0[%c0] {alignment = 16 : i64} : memref<4xi32>
    memref.store %0, %arg0[%c0] {alignment = 16 : i64} : memref<4xi32>
    return
  }
  func.func @load_invariant(%arg0: memref<4xi32>) {
    %c0 = arith.constant 0 : index
    %0 = memref.load %arg0[%c0] {invariant = true} : memref<4xi32>
    return
  }
  func.func @memref_view(%arg0: index, %arg1: index, %arg2: index) {
    %alloc = memref.alloc() : memref<2048xi8>
    %view = memref.view %alloc[%arg2][%arg0, %arg1] : memref<2048xi8> to memref<?x?xf32>
    %view_0 = memref.view %alloc[%arg2][%arg1] : memref<2048xi8> to memref<4x?xf32>
    %c0 = arith.constant 0 : index
    %view_1 = memref.view %alloc[%c0][] : memref<2048xi8> to memref<64x4xf32>
    return
  }
  func.func @assume_alignment(%arg0: memref<4x4xf16>) {
    %assume_align = memref.assume_alignment %arg0, 16 : memref<4x4xf16>
    return
  }
  func.func @distinct_objects(%arg0: memref<?xf16>, %arg1: memref<?xf32>, %arg2: memref<?xf64>) -> (memref<?xf16>, memref<?xf32>, memref<?xf64>) {
    %0:3 = memref.distinct_objects %arg0, %arg1, %arg2 : memref<?xf16>, memref<?xf32>, memref<?xf64>
    return %0#0, %0#1, %0#2 : memref<?xf16>, memref<?xf32>, memref<?xf64>
  }
  func.func @expand_collapse_shape_static(%arg0: memref<3x4x5xf32>, %arg1: tensor<3x4x5xf32>, %arg2: tensor<3x?x5xf32>, %arg3: memref<30x20xf32, strided<[4000, 2], offset: 100>>, %arg4: memref<1x5xf32, strided<[5, 1], offset: ?>>, %arg5: memref<f32>, %arg6: memref<3x4x5xf32, strided<[240, 60, 10]>>, %arg7: memref<1x2049xi64, strided<[?, ?], offset: ?>>, %arg8: memref<1x1x1024xi8, strided<[40960, 4096, 1]>>, %arg9: memref<24x1x1x1024xi8, strided<[40960, 40960, 4096, 1]>>) {
    %collapse_shape = memref.collapse_shape %arg0 [[0, 1], [2]] : memref<3x4x5xf32> into memref<12x5xf32>
    %expand_shape = memref.expand_shape %collapse_shape [[0, 1], [2]] output_shape [3, 4, 5] : memref<12x5xf32> into memref<3x4x5xf32>
    %collapse_shape_0 = memref.collapse_shape %arg0 [[0], [1, 2]] : memref<3x4x5xf32> into memref<3x20xf32>
    %expand_shape_1 = memref.expand_shape %collapse_shape_0 [[0], [1, 2]] output_shape [3, 4, 5] : memref<3x20xf32> into memref<3x4x5xf32>
    %collapse_shape_2 = memref.collapse_shape %arg0 [[0, 1, 2]] : memref<3x4x5xf32> into memref<60xf32>
    %expand_shape_3 = memref.expand_shape %collapse_shape_2 [[0, 1, 2]] output_shape [3, 4, 5] : memref<60xf32> into memref<3x4x5xf32>
    %expand_shape_4 = memref.expand_shape %arg5 [] output_shape [1, 1] : memref<f32> into memref<1x1xf32>
    %expand_shape_5 = memref.expand_shape %arg3 [[0], [1, 2]] output_shape [30, 4, 5] : memref<30x20xf32, strided<[4000, 2], offset: 100>> into memref<30x4x5xf32, strided<[4000, 10, 2], offset: 100>>
    %expand_shape_6 = memref.expand_shape %arg3 [[0, 1], [2]] output_shape [2, 15, 20] : memref<30x20xf32, strided<[4000, 2], offset: 100>> into memref<2x15x20xf32, strided<[60000, 4000, 2], offset: 100>>
    %expand_shape_7 = memref.expand_shape %arg4 [[0], [1, 2]] output_shape [1, 1, 5] : memref<1x5xf32, strided<[5, 1], offset: ?>> into memref<1x1x5xf32, strided<[5, 5, 1], offset: ?>>
    %collapse_shape_8 = memref.collapse_shape %arg6 [[0, 1], [2]] : memref<3x4x5xf32, strided<[240, 60, 10]>> into memref<12x5xf32, strided<[60, 10]>>
    %collapse_shape_9 = memref.collapse_shape %arg7 [[0, 1]] : memref<1x2049xi64, strided<[?, ?], offset: ?>> into memref<2049xi64, strided<[?], offset: ?>>
    %collapse_shape_10 = memref.collapse_shape %arg8 [[0, 1, 2]] : memref<1x1x1024xi8, strided<[40960, 4096, 1]>> into memref<1024xi8, strided<[1]>>
    %collapse_shape_11 = memref.collapse_shape %arg9 [[0], [1, 2, 3]] : memref<24x1x1x1024xi8, strided<[40960, 40960, 4096, 1]>> into memref<24x1024xi8, strided<[40960, 1]>>
    %expand_shape_12 = memref.expand_shape %arg0 [[0, 1], [2], [3, 4]] output_shape [1, 3, 4, 1, 5] : memref<3x4x5xf32> into memref<1x3x4x1x5xf32>
    %collapse_shape_13 = memref.collapse_shape %expand_shape_12 [[0, 1], [2], [3, 4]] : memref<1x3x4x1x5xf32> into memref<3x4x5xf32>
    %expanded = tensor.expand_shape %arg1 [[0, 1], [2], [3, 4]] output_shape [1, 3, 4, 1, 5] : tensor<3x4x5xf32> into tensor<1x3x4x1x5xf32>
    %collapsed = tensor.collapse_shape %expanded [[0, 1], [2], [3, 4]] : tensor<1x3x4x1x5xf32> into tensor<3x4x5xf32>
    %c1 = arith.constant 1 : index
    %dim = tensor.dim %arg2, %c1 : tensor<3x?x5xf32>
    %expanded_14 = tensor.expand_shape %arg2 [[0, 1], [2], [3, 4]] output_shape [1, 3, %dim, 1, 5] : tensor<3x?x5xf32> into tensor<1x3x?x1x5xf32>
    %collapsed_15 = tensor.collapse_shape %expanded_14 [[0], [1, 2], [3, 4]] : tensor<1x3x?x1x5xf32> into tensor<1x?x5xf32>
    return
  }
  func.func @expand_collapse_shape_dynamic(%arg0: memref<?x?x?xf32>, %arg1: memref<?x?x?xf32, strided<[?, ?, 1]>>, %arg2: memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>, %arg3: memref<?x42xf32, strided<[42, 1]>>, %arg4: index, %arg5: index, %arg6: index, %arg7: memref<4x?x4xf32>, %arg8: memref<1x1x18x?xf32, strided<[?, ?, ?, 1], offset: ?>>, %arg9: memref<3x3x1x96xf32, strided<[288, 96, 96, 1], offset: 864>>) {
    %collapse_shape = memref.collapse_shape %arg0 [[0, 1], [2]] : memref<?x?x?xf32> into memref<?x?xf32>
    %expand_shape = memref.expand_shape %collapse_shape [[0, 1], [2]] output_shape [%arg4, 4, %arg5] : memref<?x?xf32> into memref<?x4x?xf32>
    %collapse_shape_0 = memref.collapse_shape %arg1 [[0, 1], [2]] : memref<?x?x?xf32, strided<[?, ?, 1]>> into memref<?x?xf32, strided<[?, 1]>>
    %expand_shape_1 = memref.expand_shape %collapse_shape_0 [[0, 1], [2]] output_shape [%arg4, 4, %arg5] : memref<?x?xf32, strided<[?, 1]>> into memref<?x4x?xf32, strided<[?, ?, 1]>>
    %collapse_shape_2 = memref.collapse_shape %arg2 [[0, 1], [2]] : memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>> into memref<?x?xf32, strided<[?, 1], offset: ?>>
    %expand_shape_3 = memref.expand_shape %collapse_shape_2 [[0, 1], [2]] output_shape [%arg4, 4, %arg5] : memref<?x?xf32, strided<[?, 1], offset: ?>> into memref<?x4x?xf32, strided<[?, ?, 1], offset: ?>>
    %collapse_shape_4 = memref.collapse_shape %arg3 [[0, 1]] : memref<?x42xf32, strided<[42, 1]>> into memref<?xf32, strided<[1]>>
    %expand_shape_5 = memref.expand_shape %collapse_shape_4 [[0, 1]] output_shape [%arg6, 42] : memref<?xf32, strided<[1]>> into memref<?x42xf32>
    %expand_shape_6 = memref.expand_shape %arg7 [[0, 1], [2], [3, 4]] output_shape [2, 2, %arg4, 2, 2] : memref<4x?x4xf32> into memref<2x2x?x2x2xf32>
    %collapse_shape_7 = memref.collapse_shape %arg8 [[0, 1], [2], [3]] : memref<1x1x18x?xf32, strided<[?, ?, ?, 1], offset: ?>> into memref<1x18x?xf32, strided<[?, ?, 1], offset: ?>>
    %collapse_shape_8 = memref.collapse_shape %arg9 [[0], [1, 2, 3]] : memref<3x3x1x96xf32, strided<[288, 96, 96, 1], offset: 864>> into memref<3x288xf32, strided<[288, 1], offset: 864>>
    return
  }
  func.func @expand_collapse_shape_zero_dim(%arg0: memref<1x1xf32>, %arg1: memref<f32>) -> (memref<f32>, memref<1x1xf32>) {
    %collapse_shape = memref.collapse_shape %arg0 [] : memref<1x1xf32> into memref<f32>
    %expand_shape = memref.expand_shape %collapse_shape [] output_shape [1, 1] : memref<f32> into memref<1x1xf32>
    return %collapse_shape, %expand_shape : memref<f32>, memref<1x1xf32>
  }
  func.func @collapse_shape_to_dynamic(%arg0: memref<?x?x?x4x?xf32>) -> memref<?x?x?xf32> {
    %collapse_shape = memref.collapse_shape %arg0 [[0], [1], [2, 3, 4]] : memref<?x?x?x4x?xf32> into memref<?x?x?xf32>
    return %collapse_shape : memref<?x?x?xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1)[s0] -> (d0 + s0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "alloc"}> ({
    %93 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1024x64xf32, 1>
    %94 = "arith.constant"() <{value = 0 : index}> : () -> index
    %95 = "arith.constant"() <{value = 1 : index}> : () -> index
    %96 = "memref.alloc"(%94, %95) <{operandSegmentSizes = array<i32: 2, 0>}> : (index, index) -> memref<?x?xf32, 1>
    %97 = "memref.alloc"(%94) <{operandSegmentSizes = array<i32: 0, 1>}> : (index) -> memref<2x4xf32, #map, 1>
    %98 = "memref.alloc"(%95, %94) <{operandSegmentSizes = array<i32: 1, 1>}> : (index, index) -> memref<2x?xf32, #map, 1>
    %99 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xi32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "alloca"}> ({
    %86 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1024x64xf32, 1>
    %87 = "arith.constant"() <{value = 0 : index}> : () -> index
    %88 = "arith.constant"() <{value = 1 : index}> : () -> index
    %89 = "memref.alloca"(%87, %88) <{operandSegmentSizes = array<i32: 2, 0>}> : (index, index) -> memref<?x?xf32, 1>
    %90 = "memref.alloca"(%87) <{operandSegmentSizes = array<i32: 0, 1>}> : (index) -> memref<2x4xf32, #map, 1>
    %91 = "memref.alloca"(%88, %87) <{operandSegmentSizes = array<i32: 1, 1>}> : (index, index) -> memref<2x?xf32, #map, 1>
    %92 = "memref.alloca"() <{alignment = 64 : i64, operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xi32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "dealloc"}> ({
    %85 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1024x64xf32>
    "memref.dealloc"(%85) : (memref<1024x64xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "load_store"}> ({
    %81 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1024x64xf32, 1>
    %82 = "arith.constant"() <{value = 0 : index}> : () -> index
    %83 = "arith.constant"() <{value = 1 : index}> : () -> index
    %84 = "memref.load"(%81, %82, %83) : (memref<1024x64xf32, 1>, index, index) -> f32
    "memref.store"(%84, %81, %82, %83) : (f32, memref<1024x64xf32, 1>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "dma_ops"}> ({
    %74 = "arith.constant"() <{value = 0 : index}> : () -> index
    %75 = "arith.constant"() <{value = 32 : index}> : () -> index
    %76 = "arith.constant"() <{value = 16 : index}> : () -> index
    %77 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<256xf32>
    %78 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<256xf32, 1>
    %79 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1xf32>
    %80 = "arith.constant"() <{value = 256 : index}> : () -> index
    "memref.dma_start"(%77, %74, %78, %74, %80, %79, %74) : (memref<256xf32>, index, memref<256xf32, 1>, index, index, memref<1xf32>, index) -> ()
    "memref.dma_wait"(%79, %74, %80) : (memref<1xf32>, index, index) -> ()
    "memref.dma_start"(%77, %74, %78, %74, %80, %79, %74, %75, %76) : (memref<256xf32>, index, memref<256xf32, 1>, index, index, memref<1xf32>, index, index, index) -> ()
    "memref.dma_wait"(%79, %74, %80) : (memref<1xf32>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32>) -> memref<10x?xf32, strided<[?, 1], offset: ?>>, sym_name = "memref_reinterpret_cast"}> ({
  ^bb0(%arg49: memref<?xf32>):
    %71 = "arith.constant"() <{value = 0 : index}> : () -> index
    %72 = "arith.constant"() <{value = 10 : index}> : () -> index
    %73 = "memref.reinterpret_cast"(%arg49, %71, %72, %72) <{operandSegmentSizes = array<i32: 1, 1, 1, 1>, static_offsets = array<i64: -9223372036854775808>, static_sizes = array<i64: 10, -9223372036854775808>, static_strides = array<i64: -9223372036854775808, 1>}> : (memref<?xf32>, index, index, index) -> memref<10x?xf32, strided<[?, 1], offset: ?>>
    "func.return"(%73) : (memref<10x?xf32, strided<[?, 1], offset: ?>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32>) -> memref<10x?xf32, strided<[?, 1], offset: ?>>, sym_name = "memref_reinterpret_cast_static_to_dynamic_sizes"}> ({
  ^bb0(%arg48: memref<?xf32>):
    %70 = "memref.reinterpret_cast"(%arg48) <{operandSegmentSizes = array<i32: 1, 0, 0, 0>, static_offsets = array<i64: 1>, static_sizes = array<i64: 10, 10>, static_strides = array<i64: 1, 1>}> : (memref<?xf32>) -> memref<10x?xf32, strided<[?, 1], offset: ?>>
    "func.return"(%70) : (memref<10x?xf32, strided<[?, 1], offset: ?>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32>, index) -> memref<10x?xf32, strided<[?, 1], offset: ?>>, sym_name = "memref_reinterpret_cast_dynamic_offset"}> ({
  ^bb0(%arg46: memref<?xf32>, %arg47: index):
    %69 = "memref.reinterpret_cast"(%arg46, %arg47) <{operandSegmentSizes = array<i32: 1, 1, 0, 0>, static_offsets = array<i64: -9223372036854775808>, static_sizes = array<i64: 10, 10>, static_strides = array<i64: 1, 1>}> : (memref<?xf32>, index) -> memref<10x?xf32, strided<[?, 1], offset: ?>>
    "func.return"(%69) : (memref<10x?xf32, strided<[?, 1], offset: ?>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<*xf32>, memref<1xi32>, memref<2xi32>, memref<?xi32>) -> memref<*xf32>, sym_name = "memref_reshape"}> ({
  ^bb0(%arg42: memref<*xf32>, %arg43: memref<1xi32>, %arg44: memref<2xi32>, %arg45: memref<?xi32>):
    %66 = "memref.reshape"(%arg42, %arg43) : (memref<*xf32>, memref<1xi32>) -> memref<?xf32>
    %67 = "memref.reshape"(%66, %arg44) : (memref<?xf32>, memref<2xi32>) -> memref<?x?xf32>
    %68 = "memref.reshape"(%67, %arg45) : (memref<?x?xf32>, memref<?xi32>) -> memref<*xf32>
    "func.return"(%68) : (memref<*xf32>) -> ()
  }) : () -> ()
  "memref.global"() <{sym_name = "memref0", type = memref<2xf32>}> : () -> ()
  "memref.global"() <{constant, initial_value = dense<[0.000000e+00, 1.000000e+00]> : tensor<2xf32>, sym_name = "memref1", type = memref<2xf32>}> : () -> ()
  "memref.global"() <{initial_value, sym_name = "memref2", type = memref<2xf32>}> : () -> ()
  "memref.global"() <{initial_value, sym_name = "memref3", sym_visibility = "private", type = memref<2xf32>}> : () -> ()
  "memref.global"() <{constant, initial_value, sym_name = "memref4", sym_visibility = "private", type = memref<2xf32>}> : () -> ()
  "memref.global"() <{constant, initial_value = dense<1.000000e+00> : tensor<1xf16>, sym_name = "memref5", sym_visibility = "private", type = memref<1xf16, 42 : i32>}> : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "read_global_memref"}> ({
    %65 = "memref.get_global"() <{name = @memref0}> : () -> memref<2xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "memref_copy"}> ({
    %61 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xf32>
    %62 = "memref.cast"(%61) : (memref<2xf32>) -> memref<*xf32>
    %63 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xf32>
    %64 = "memref.cast"(%61) : (memref<2xf32>) -> memref<*xf32>
    "memref.copy"(%62, %64) : (memref<*xf32>, memref<*xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "memref_dealloc"}> ({
    %59 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xf32>
    %60 = "memref.cast"(%59) : (memref<2xf32>) -> memref<*xf32>
    "memref.dealloc"(%60) : (memref<*xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "memref_alloca_scope"}> ({
    "memref.alloca_scope"() ({
      "memref.alloca_scope.return"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<4xf32>, memref<?xf32>, memref<64x16x4xf32, strided<[64, 4, 1]>>, memref<4x1x8xf32, strided<[32, 16, 1]>>, memref<4x?x8xf32, strided<[32, 8, 1]>>) -> (), sym_name = "memref_cast"}> ({
  ^bb0(%arg37: memref<4xf32>, %arg38: memref<?xf32>, %arg39: memref<64x16x4xf32, strided<[64, 4, 1]>>, %arg40: memref<4x1x8xf32, strided<[32, 16, 1]>>, %arg41: memref<4x?x8xf32, strided<[32, 8, 1]>>):
    %50 = "memref.cast"(%arg37) : (memref<4xf32>) -> memref<?xf32>
    %51 = "memref.cast"(%arg38) : (memref<?xf32>) -> memref<4xf32>
    %52 = "memref.cast"(%arg39) : (memref<64x16x4xf32, strided<[64, 4, 1]>>) -> memref<64x16x4xf32, strided<[?, ?, ?], offset: ?>>
    %53 = "memref.cast"(%52) : (memref<64x16x4xf32, strided<[?, ?, ?], offset: ?>>) -> memref<64x16x4xf32, strided<[64, 4, 1]>>
    %54 = "memref.cast"(%51) : (memref<4xf32>) -> memref<*xf32>
    %55 = "memref.cast"(%54) : (memref<*xf32>) -> memref<4xf32>
    %56 = "memref.cast"(%arg40) : (memref<4x1x8xf32, strided<[32, 16, 1]>>) -> memref<4x?x8xf32, strided<[32, 8, 1]>>
    %57 = "memref.cast"(%arg41) : (memref<4x?x8xf32, strided<[32, 8, 1]>>) -> memref<4x1x8xf32, strided<[32, 16, 1]>>
    %58 = "memref.cast"(%54) : (memref<*xf32>) -> memref<*xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<*xf32, 4>) -> (), sym_name = "unranked_memref_roundtrip", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = (memref<4x4xi32>, index) -> (), sym_name = "load_store_prefetch"}> ({
  ^bb0(%arg35: memref<4x4xi32>, %arg36: index):
    %48 = "memref.load"(%arg35, %arg36, %arg36) : (memref<4x4xi32>, index, index) -> i32
    %49 = "memref.load"(%arg35, %arg36, %arg36) : (memref<4x4xi32>, index, index) -> i32
    "memref.prefetch"(%arg35, %arg36, %arg36) <{isDataCache = true, isWrite = true, localityHint = 1 : i32}> : (memref<4x4xi32>, index, index) -> ()
    "memref.prefetch"(%arg35, %arg36, %arg36) <{isDataCache = false, isWrite = false, localityHint = 3 : i32}> : (memref<4x4xi32>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<i32>, memref<i32>, memref<i32>) -> (), sym_name = "zero_dim_no_idx"}> ({
  ^bb0(%arg32: memref<i32>, %arg33: memref<i32>, %arg34: memref<i32>):
    %47 = "memref.load"(%arg32) : (memref<i32>) -> i32
    "memref.store"(%47, %arg33) : (i32, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<4xi32>) -> (), sym_name = "load_store_alignment"}> ({
  ^bb0(%arg31: memref<4xi32>):
    %45 = "arith.constant"() <{value = 0 : index}> : () -> index
    %46 = "memref.load"(%arg31, %45) <{alignment = 16 : i64}> : (memref<4xi32>, index) -> i32
    "memref.store"(%46, %arg31, %45) <{alignment = 16 : i64}> : (i32, memref<4xi32>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<4xi32>) -> (), sym_name = "load_invariant"}> ({
  ^bb0(%arg30: memref<4xi32>):
    %43 = "arith.constant"() <{value = 0 : index}> : () -> index
    %44 = "memref.load"(%arg30, %43) <{invariant = true}> : (memref<4xi32>, index) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "memref_view"}> ({
  ^bb0(%arg27: index, %arg28: index, %arg29: index):
    %38 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2048xi8>
    %39 = "memref.view"(%38, %arg29, %arg27, %arg28) : (memref<2048xi8>, index, index, index) -> memref<?x?xf32>
    %40 = "memref.view"(%38, %arg29, %arg28) : (memref<2048xi8>, index, index) -> memref<4x?xf32>
    %41 = "arith.constant"() <{value = 0 : index}> : () -> index
    %42 = "memref.view"(%38, %41) : (memref<2048xi8>, index) -> memref<64x4xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<4x4xf16>) -> (), sym_name = "assume_alignment"}> ({
  ^bb0(%arg26: memref<4x4xf16>):
    %37 = "memref.assume_alignment"(%arg26) <{alignment = 16 : i32}> : (memref<4x4xf16>) -> memref<4x4xf16>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf16>, memref<?xf32>, memref<?xf64>) -> (memref<?xf16>, memref<?xf32>, memref<?xf64>), sym_name = "distinct_objects"}> ({
  ^bb0(%arg23: memref<?xf16>, %arg24: memref<?xf32>, %arg25: memref<?xf64>):
    %36:3 = "memref.distinct_objects"(%arg23, %arg24, %arg25) : (memref<?xf16>, memref<?xf32>, memref<?xf64>) -> (memref<?xf16>, memref<?xf32>, memref<?xf64>)
    "func.return"(%36#0, %36#1, %36#2) : (memref<?xf16>, memref<?xf32>, memref<?xf64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<3x4x5xf32>, tensor<3x4x5xf32>, tensor<3x?x5xf32>, memref<30x20xf32, strided<[4000, 2], offset: 100>>, memref<1x5xf32, strided<[5, 1], offset: ?>>, memref<f32>, memref<3x4x5xf32, strided<[240, 60, 10]>>, memref<1x2049xi64, strided<[?, ?], offset: ?>>, memref<1x1x1024xi8, strided<[40960, 4096, 1]>>, memref<24x1x1x1024xi8, strided<[40960, 40960, 4096, 1]>>) -> (), sym_name = "expand_collapse_shape_static"}> ({
  ^bb0(%arg13: memref<3x4x5xf32>, %arg14: tensor<3x4x5xf32>, %arg15: tensor<3x?x5xf32>, %arg16: memref<30x20xf32, strided<[4000, 2], offset: 100>>, %arg17: memref<1x5xf32, strided<[5, 1], offset: ?>>, %arg18: memref<f32>, %arg19: memref<3x4x5xf32, strided<[240, 60, 10]>>, %arg20: memref<1x2049xi64, strided<[?, ?], offset: ?>>, %arg21: memref<1x1x1024xi8, strided<[40960, 4096, 1]>>, %arg22: memref<24x1x1x1024xi8, strided<[40960, 40960, 4096, 1]>>):
    %14 = "memref.collapse_shape"(%arg13) <{reassociation = [[0, 1], [2]]}> : (memref<3x4x5xf32>) -> memref<12x5xf32>
    %15 = "memref.expand_shape"(%14) <{reassociation = [[0, 1], [2]], static_output_shape = array<i64: 3, 4, 5>}> : (memref<12x5xf32>) -> memref<3x4x5xf32>
    %16 = "memref.collapse_shape"(%arg13) <{reassociation = [[0], [1, 2]]}> : (memref<3x4x5xf32>) -> memref<3x20xf32>
    %17 = "memref.expand_shape"(%16) <{reassociation = [[0], [1, 2]], static_output_shape = array<i64: 3, 4, 5>}> : (memref<3x20xf32>) -> memref<3x4x5xf32>
    %18 = "memref.collapse_shape"(%arg13) <{reassociation = [[0, 1, 2]]}> : (memref<3x4x5xf32>) -> memref<60xf32>
    %19 = "memref.expand_shape"(%18) <{reassociation = [[0, 1, 2]], static_output_shape = array<i64: 3, 4, 5>}> : (memref<60xf32>) -> memref<3x4x5xf32>
    %20 = "memref.expand_shape"(%arg18) <{reassociation = [], static_output_shape = array<i64: 1, 1>}> : (memref<f32>) -> memref<1x1xf32>
    %21 = "memref.expand_shape"(%arg16) <{reassociation = [[0], [1, 2]], static_output_shape = array<i64: 30, 4, 5>}> : (memref<30x20xf32, strided<[4000, 2], offset: 100>>) -> memref<30x4x5xf32, strided<[4000, 10, 2], offset: 100>>
    %22 = "memref.expand_shape"(%arg16) <{reassociation = [[0, 1], [2]], static_output_shape = array<i64: 2, 15, 20>}> : (memref<30x20xf32, strided<[4000, 2], offset: 100>>) -> memref<2x15x20xf32, strided<[60000, 4000, 2], offset: 100>>
    %23 = "memref.expand_shape"(%arg17) <{reassociation = [[0], [1, 2]], static_output_shape = array<i64: 1, 1, 5>}> : (memref<1x5xf32, strided<[5, 1], offset: ?>>) -> memref<1x1x5xf32, strided<[5, 5, 1], offset: ?>>
    %24 = "memref.collapse_shape"(%arg19) <{reassociation = [[0, 1], [2]]}> : (memref<3x4x5xf32, strided<[240, 60, 10]>>) -> memref<12x5xf32, strided<[60, 10]>>
    %25 = "memref.collapse_shape"(%arg20) <{reassociation = [[0, 1]]}> : (memref<1x2049xi64, strided<[?, ?], offset: ?>>) -> memref<2049xi64, strided<[?], offset: ?>>
    %26 = "memref.collapse_shape"(%arg21) <{reassociation = [[0, 1, 2]]}> : (memref<1x1x1024xi8, strided<[40960, 4096, 1]>>) -> memref<1024xi8, strided<[1]>>
    %27 = "memref.collapse_shape"(%arg22) <{reassociation = [[0], [1, 2, 3]]}> : (memref<24x1x1x1024xi8, strided<[40960, 40960, 4096, 1]>>) -> memref<24x1024xi8, strided<[40960, 1]>>
    %28 = "memref.expand_shape"(%arg13) <{reassociation = [[0, 1], [2], [3, 4]], static_output_shape = array<i64: 1, 3, 4, 1, 5>}> : (memref<3x4x5xf32>) -> memref<1x3x4x1x5xf32>
    %29 = "memref.collapse_shape"(%28) <{reassociation = [[0, 1], [2], [3, 4]]}> : (memref<1x3x4x1x5xf32>) -> memref<3x4x5xf32>
    %30 = "tensor.expand_shape"(%arg14) <{reassociation = [[0, 1], [2], [3, 4]], static_output_shape = array<i64: 1, 3, 4, 1, 5>}> : (tensor<3x4x5xf32>) -> tensor<1x3x4x1x5xf32>
    %31 = "tensor.collapse_shape"(%30) <{reassociation = [[0, 1], [2], [3, 4]]}> : (tensor<1x3x4x1x5xf32>) -> tensor<3x4x5xf32>
    %32 = "arith.constant"() <{value = 1 : index}> : () -> index
    %33 = "tensor.dim"(%arg15, %32) : (tensor<3x?x5xf32>, index) -> index
    %34 = "tensor.expand_shape"(%arg15, %33) <{reassociation = [[0, 1], [2], [3, 4]], static_output_shape = array<i64: 1, 3, -9223372036854775808, 1, 5>}> : (tensor<3x?x5xf32>, index) -> tensor<1x3x?x1x5xf32>
    %35 = "tensor.collapse_shape"(%34) <{reassociation = [[0], [1, 2], [3, 4]]}> : (tensor<1x3x?x1x5xf32>) -> tensor<1x?x5xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?x?xf32>, memref<?x?x?xf32, strided<[?, ?, 1]>>, memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>, memref<?x42xf32, strided<[42, 1]>>, index, index, index, memref<4x?x4xf32>, memref<1x1x18x?xf32, strided<[?, ?, ?, 1], offset: ?>>, memref<3x3x1x96xf32, strided<[288, 96, 96, 1], offset: 864>>) -> (), sym_name = "expand_collapse_shape_dynamic"}> ({
  ^bb0(%arg3: memref<?x?x?xf32>, %arg4: memref<?x?x?xf32, strided<[?, ?, 1]>>, %arg5: memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>, %arg6: memref<?x42xf32, strided<[42, 1]>>, %arg7: index, %arg8: index, %arg9: index, %arg10: memref<4x?x4xf32>, %arg11: memref<1x1x18x?xf32, strided<[?, ?, ?, 1], offset: ?>>, %arg12: memref<3x3x1x96xf32, strided<[288, 96, 96, 1], offset: 864>>):
    %3 = "memref.collapse_shape"(%arg3) <{reassociation = [[0, 1], [2]]}> : (memref<?x?x?xf32>) -> memref<?x?xf32>
    %4 = "memref.expand_shape"(%3, %arg7, %arg8) <{reassociation = [[0, 1], [2]], static_output_shape = array<i64: -9223372036854775808, 4, -9223372036854775808>}> : (memref<?x?xf32>, index, index) -> memref<?x4x?xf32>
    %5 = "memref.collapse_shape"(%arg4) <{reassociation = [[0, 1], [2]]}> : (memref<?x?x?xf32, strided<[?, ?, 1]>>) -> memref<?x?xf32, strided<[?, 1]>>
    %6 = "memref.expand_shape"(%5, %arg7, %arg8) <{reassociation = [[0, 1], [2]], static_output_shape = array<i64: -9223372036854775808, 4, -9223372036854775808>}> : (memref<?x?xf32, strided<[?, 1]>>, index, index) -> memref<?x4x?xf32, strided<[?, ?, 1]>>
    %7 = "memref.collapse_shape"(%arg5) <{reassociation = [[0, 1], [2]]}> : (memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>) -> memref<?x?xf32, strided<[?, 1], offset: ?>>
    %8 = "memref.expand_shape"(%7, %arg7, %arg8) <{reassociation = [[0, 1], [2]], static_output_shape = array<i64: -9223372036854775808, 4, -9223372036854775808>}> : (memref<?x?xf32, strided<[?, 1], offset: ?>>, index, index) -> memref<?x4x?xf32, strided<[?, ?, 1], offset: ?>>
    %9 = "memref.collapse_shape"(%arg6) <{reassociation = [[0, 1]]}> : (memref<?x42xf32, strided<[42, 1]>>) -> memref<?xf32, strided<[1]>>
    %10 = "memref.expand_shape"(%9, %arg9) <{reassociation = [[0, 1]], static_output_shape = array<i64: -9223372036854775808, 42>}> : (memref<?xf32, strided<[1]>>, index) -> memref<?x42xf32>
    %11 = "memref.expand_shape"(%arg10, %arg7) <{reassociation = [[0, 1], [2], [3, 4]], static_output_shape = array<i64: 2, 2, -9223372036854775808, 2, 2>}> : (memref<4x?x4xf32>, index) -> memref<2x2x?x2x2xf32>
    %12 = "memref.collapse_shape"(%arg11) <{reassociation = [[0, 1], [2], [3]]}> : (memref<1x1x18x?xf32, strided<[?, ?, ?, 1], offset: ?>>) -> memref<1x18x?xf32, strided<[?, ?, 1], offset: ?>>
    %13 = "memref.collapse_shape"(%arg12) <{reassociation = [[0], [1, 2, 3]]}> : (memref<3x3x1x96xf32, strided<[288, 96, 96, 1], offset: 864>>) -> memref<3x288xf32, strided<[288, 1], offset: 864>>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<1x1xf32>, memref<f32>) -> (memref<f32>, memref<1x1xf32>), sym_name = "expand_collapse_shape_zero_dim"}> ({
  ^bb0(%arg1: memref<1x1xf32>, %arg2: memref<f32>):
    %1 = "memref.collapse_shape"(%arg1) <{reassociation = []}> : (memref<1x1xf32>) -> memref<f32>
    %2 = "memref.expand_shape"(%1) <{reassociation = [], static_output_shape = array<i64: 1, 1>}> : (memref<f32>) -> memref<1x1xf32>
    "func.return"(%1, %2) : (memref<f32>, memref<1x1xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?x?x4x?xf32>) -> memref<?x?x?xf32>, sym_name = "collapse_shape_to_dynamic"}> ({
  ^bb0(%arg0: memref<?x?x?x4x?xf32>):
    %0 = "memref.collapse_shape"(%arg0) <{reassociation = [[0], [1], [2, 3, 4]]}> : (memref<?x?x?x4x?xf32>) -> memref<?x?x?xf32>
    "func.return"(%0) : (memref<?x?x?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
