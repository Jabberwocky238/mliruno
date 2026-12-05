//! The `affine` dialect, as upstream's `AffineOps.td` define it.

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use crate::{AffineExpr, IntegerSet};
use crate::AffineMap;
use crate::mlir;
use crate::Attribute;
use crate::op::Content;
use crate::Dim;
use crate::Extended;
use crate::op::Op;
use crate::op::Parse;
use crate::op::Print;
use crate::Shaped;
use crate::ShapedKind;
use crate::Signedness;
use crate::Str;
use crate::Type;
use crate::RegionId;
use crate::ValueId;
use crate::print::Printer;
use crate::Sep;
use crate::parse::Parser;
use crate::parse::R;
use alloc::string::String;
use alloc::format;
use alloc::vec::Vec;
use core::fmt;
use core::fmt::Write;
use mlirformat::BlockId;

mod _syntax;
mod _verify;
pub(crate) use _verify::Affine as Rules;
pub use _syntax::*;
mod apply;
pub use apply::*;
mod delinearize_index;
pub use delinearize_index::*;
mod dma_start;
pub use dma_start::*;
mod dma_wait;
pub use dma_wait::*;
mod r#for;
pub use r#for::*;
mod r#if;
pub use r#if::*;
mod linearize_index;
pub use linearize_index::*;
mod load;
pub use load::*;
mod max;
pub use max::*;
mod min;
pub use min::*;
mod parallel;
pub use parallel::*;
mod prefetch;
pub use prefetch::*;
mod store;
pub use store::*;
mod vector_load;
pub use vector_load::*;
mod vector_store;
pub use vector_store::*;
mod r#yield;
pub use r#yield::*;

/// The `affine` dialect.
#[mlir::dialect(
    "affine",
    ops = [
        crate::dialects::affine::Apply<'a>,
        AffineDelinearizeIndexOp<'a>,
        AffineDmaStartOp<'a>,
        AffineDmaWaitOp<'a>,
        crate::dialects::affine::For<'a>,
        crate::dialects::affine::If<'a>,
        AffineLinearizeIndexOp<'a>,
        crate::dialects::affine::Load<'a>,
        crate::dialects::affine::Max<'a>,
        crate::dialects::affine::Min<'a>,
        crate::dialects::affine::Parallel<'a>,
        AffinePrefetchOp<'a>,
        crate::dialects::affine::Store<'a>,
        AffineVectorLoadOp<'a>,
        AffineVectorStoreOp<'a>,
        AffineYieldOp<'a>
    ],
    interfaces = [
        MemoryEffectOpInterface(
            AffineDmaStartOp,
            AffineDmaWaitOp
        ),
        ConditionallySpeculatable(
            For
        ),
        LoopLikeOpInterface(
            For,
            Parallel
        ),
        RegionBranchOpInterface(
            For,
            If
        ),
        RegionBranchTerminatorOpInterface(
            AffineYieldOp
        )
    ]
)]
pub enum AffineDialect<'a> {}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept affine_combined_0 {
            input: r#"func.func @test7() {
  %0 = memref.alloc() : memref<10xf32>
  affine.for %i0 = 0 to 10 {
    %1 = affine.apply affine_map<(d1) -> (d1 + 1)>(%i0)
    %2 = affine.load %0[%1] : memref<10xf32>
    affine.store %2, %0[%1] : memref<10xf32>
  }
  return
}
"#,
            custom: r#"#map = affine_map<(d0) -> (d0 + 1)>
module {
  func.func @test7() {
    %alloc = memref.alloc() : memref<10xf32>
    affine.for %arg0 = 0 to 10 {
      %0 = affine.apply #map(%arg0)
      %1 = affine.load %alloc[%0] : memref<10xf32>
      affine.store %1, %alloc[%0] : memref<10xf32>
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0 + 1)>
#map1 = affine_map<(d0) -> (d0)>
#map2 = affine_map<() -> (0)>
#map3 = affine_map<() -> (10)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test7"}> ({
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
    "affine.for"() <{lowerBoundMap = #map2, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map3}> ({
    ^bb0(%arg0: index):
      %1 = "affine.apply"(%arg0) <{map = #map}> : (index) -> index
      %2 = "affine.load"(%0, %1) <{map = #map1}> : (memref<10xf32>, index) -> f32
      "affine.store"(%2, %0, %1) <{map = #map1}> : (f32, memref<10xf32>, index) -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept affine_combined_1 {
            input: r#"func.func @test_read_write_region_union() {
  %0 = memref.alloc() : memref<256xf32>
  affine.for %i0 = 0 to 10 {
    %a0 = affine.apply affine_map<(d0) -> (d0 + 100)>(%i0)
    %a1 = affine.apply affine_map<(d0) -> (d0 + 25)>(%i0)
    %1 = affine.load %0[%a0] : memref<256xf32>
    affine.store %1, %0[%a1] : memref<256xf32>
  }
  return
}
"#,
            custom: r#"#map = affine_map<(d0) -> (d0 + 100)>
#map1 = affine_map<(d0) -> (d0 + 25)>
module {
  func.func @test_read_write_region_union() {
    %alloc = memref.alloc() : memref<256xf32>
    affine.for %arg0 = 0 to 10 {
      %0 = affine.apply #map(%arg0)
      %1 = affine.apply #map1(%arg0)
      %2 = affine.load %alloc[%0] : memref<256xf32>
      affine.store %2, %alloc[%1] : memref<256xf32>
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0 + 100)>
#map1 = affine_map<(d0) -> (d0 + 25)>
#map2 = affine_map<(d0) -> (d0)>
#map3 = affine_map<() -> (0)>
#map4 = affine_map<() -> (10)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_read_write_region_union"}> ({
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<256xf32>
    "affine.for"() <{lowerBoundMap = #map3, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map4}> ({
    ^bb0(%arg0: index):
      %1 = "affine.apply"(%arg0) <{map = #map}> : (index) -> index
      %2 = "affine.apply"(%arg0) <{map = #map1}> : (index) -> index
      %3 = "affine.load"(%0, %1) <{map = #map2}> : (memref<256xf32>, index) -> f32
      "affine.store"(%3, %0, %2) <{map = #map2}> : (f32, memref<256xf32>, index) -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept affine_combined_2 {
            input: r#"func.func @should_not_fuse_dest_loop_nest_return_value(
    %a : memref<10xf32>) -> () {
  %cst = arith.constant 0.000000e+00 : f32
  affine.for %i0 = 0 to 10 {
    affine.store %cst, %a[%i0] : memref<10xf32>
  }
  %b = affine.for %i1 = 0 to 10 step 2 iter_args(%b_iter = %cst) -> f32 {
    %load_a = affine.load %a[%i1] : memref<10xf32>
    affine.yield %load_a: f32
  }


  return
}
"#,
            custom: r#"module {
  func.func @should_not_fuse_dest_loop_nest_return_value(%arg0: memref<10xf32>) {
    %cst = arith.constant 0.000000e+00 : f32
    affine.for %arg1 = 0 to 10 {
      affine.store %cst, %arg0[%arg1] : memref<10xf32>
    }
    %0 = affine.for %arg1 = 0 to 10 step 2 iter_args(%arg2 = %cst) -> (f32) {
      %1 = affine.load %arg0[%arg1] : memref<10xf32>
      affine.yield %1 : f32
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0)>
#map1 = affine_map<() -> (0)>
#map2 = affine_map<() -> (10)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "should_not_fuse_dest_loop_nest_return_value"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    "affine.for"() <{lowerBoundMap = #map1, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map2}> ({
    ^bb0(%arg3: index):
      "affine.store"(%0, %arg0, %arg3) <{map = #map}> : (f32, memref<10xf32>, index) -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    %1 = "affine.for"(%0) <{lowerBoundMap = #map1, operandSegmentSizes = array<i32: 0, 0, 1>, step = 2 : index, upperBoundMap = #map2}> ({
    ^bb0(%arg1: index, %arg2: f32):
      %2 = "affine.load"(%arg0, %arg1) <{map = #map}> : (memref<10xf32>, index) -> f32
      "affine.yield"(%2) : (f32) -> ()
    }) : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept affine_dialect_cover_0 {
            input: r#"#map = affine_map<(d0) -> (d0 * 163840)>
func.func @affine_invariant_use_after_dma(%arg0: memref<10485760xi32>, %arg1: memref<1xi32>, %arg2: memref<10485760xi32>) {
  %c320 = arith.constant 320 : index
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %alloc = memref.alloc() {alignment = 16 : i64} : memref<0xi32, 2>
  %alloc_0 = memref.alloc() : memref<1xi32, 2>
  affine.for %arg3 = 0 to 64 {
    %0 = affine.apply #map(%arg3)
    %alloc_1 = memref.alloc() {alignment = 16 : i64} : memref<0xi32, 2>
    %alloc_2 = memref.alloc() : memref<320xi32, 2>
    affine.dma_start %arg0[%0], %alloc_2[%c0], %alloc_1[%c0], %c320 : memref<10485760xi32>, memref<320xi32, 2>, memref<0xi32, 2>
    affine.dma_start %arg1[%c0], %alloc_0[%c0], %alloc[%c0], %c1 : memref<1xi32>, memref<1xi32, 2>, memref<0xi32, 2>
    affine.dma_wait %alloc_1[%c0], %c320 : memref<0xi32, 2>
    affine.dma_wait %alloc[%c0], %c1 : memref<0xi32, 2>
    %1 = affine.apply #map(%arg3)
    %alloc_3 = memref.alloc() {alignment = 16 : i64} : memref<0xi32, 2>
    %alloc_4 = memref.alloc() : memref<320xi32, 2>
    affine.for %arg4 = 0 to 320 {
      %2 = affine.load %alloc_2[%arg4] : memref<320xi32, 2>
      %3 = affine.load %alloc_0[0] : memref<1xi32, 2>
      %4 = arith.addi %2, %3 : i32
      %5 = arith.addi %4, %2 : i32
      affine.store %5, %alloc_4[%arg4] : memref<320xi32, 2>
    }
    affine.dma_start %alloc_4[%c0], %arg2[%1], %alloc_3[%c0], %c320 : memref<320xi32, 2>, memref<10485760xi32>, memref<0xi32, 2>
    affine.dma_wait %alloc_3[%c0], %c320 : memref<0xi32, 2>
  }
  return
}
"#,
            custom: r#"#map = affine_map<(d0) -> (d0 * 163840)>
module {
  func.func @affine_invariant_use_after_dma(%arg0: memref<10485760xi32>, %arg1: memref<1xi32>, %arg2: memref<10485760xi32>) {
    %c320 = arith.constant 320 : index
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %alloc = memref.alloc() {alignment = 16 : i64} : memref<0xi32, 2>
    %alloc_0 = memref.alloc() : memref<1xi32, 2>
    affine.for %arg3 = 0 to 64 {
      %0 = affine.apply #map(%arg3)
      %alloc_1 = memref.alloc() {alignment = 16 : i64} : memref<0xi32, 2>
      %alloc_2 = memref.alloc() : memref<320xi32, 2>
      affine.dma_start %arg0[%0], %alloc_2[%c0], %alloc_1[%c0], %c320 : memref<10485760xi32>, memref<320xi32, 2>, memref<0xi32, 2>
      affine.dma_start %arg1[%c0], %alloc_0[%c0], %alloc[%c0], %c1 : memref<1xi32>, memref<1xi32, 2>, memref<0xi32, 2>
      affine.dma_wait %alloc_1[%c0], %c320 : memref<0xi32, 2>
      affine.dma_wait %alloc[%c0], %c1 : memref<0xi32, 2>
      %1 = affine.apply #map(%arg3)
      %alloc_3 = memref.alloc() {alignment = 16 : i64} : memref<0xi32, 2>
      %alloc_4 = memref.alloc() : memref<320xi32, 2>
      affine.for %arg4 = 0 to 320 {
        %2 = affine.load %alloc_2[%arg4] : memref<320xi32, 2>
        %3 = affine.load %alloc_0[0] : memref<1xi32, 2>
        %4 = arith.addi %2, %3 : i32
        %5 = arith.addi %4, %2 : i32
        affine.store %5, %alloc_4[%arg4] : memref<320xi32, 2>
      }
      affine.dma_start %alloc_4[%c0], %arg2[%1], %alloc_3[%c0], %c320 : memref<320xi32, 2>, memref<10485760xi32>, memref<0xi32, 2>
      affine.dma_wait %alloc_3[%c0], %c320 : memref<0xi32, 2>
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0 * 163840)>
#map1 = affine_map<(d0) -> (d0)>
#map2 = affine_map<() -> (0)>
#map3 = affine_map<() -> (320)>
#map4 = affine_map<() -> (64)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<10485760xi32>, memref<1xi32>, memref<10485760xi32>) -> (), sym_name = "affine_invariant_use_after_dma"}> ({
  ^bb0(%arg0: memref<10485760xi32>, %arg1: memref<1xi32>, %arg2: memref<10485760xi32>):
    %0 = "arith.constant"() <{value = 320 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    %3 = "memref.alloc"() <{alignment = 16 : i64, operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<0xi32, 2>
    %4 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1xi32, 2>
    "affine.for"() <{lowerBoundMap = #map2, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map4}> ({
    ^bb0(%arg3: index):
      %5 = "affine.apply"(%arg3) <{map = #map}> : (index) -> index
      %6 = "memref.alloc"() <{alignment = 16 : i64, operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<0xi32, 2>
      %7 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<320xi32, 2>
      "affine.dma_start"(%arg0, %5, %7, %1, %6, %1, %0) <{dst_map = #map1, src_map = #map1, tag_map = #map1}> : (memref<10485760xi32>, index, memref<320xi32, 2>, index, memref<0xi32, 2>, index, index) -> ()
      "affine.dma_start"(%arg1, %1, %4, %1, %3, %1, %2) <{dst_map = #map1, src_map = #map1, tag_map = #map1}> : (memref<1xi32>, index, memref<1xi32, 2>, index, memref<0xi32, 2>, index, index) -> ()
      "affine.dma_wait"(%6, %1, %0) <{tag_map = #map1}> : (memref<0xi32, 2>, index, index) -> ()
      "affine.dma_wait"(%3, %1, %2) <{tag_map = #map1}> : (memref<0xi32, 2>, index, index) -> ()
      %8 = "affine.apply"(%arg3) <{map = #map}> : (index) -> index
      %9 = "memref.alloc"() <{alignment = 16 : i64, operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<0xi32, 2>
      %10 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<320xi32, 2>
      "affine.for"() <{lowerBoundMap = #map2, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map3}> ({
      ^bb0(%arg4: index):
        %11 = "affine.load"(%7, %arg4) <{map = #map1}> : (memref<320xi32, 2>, index) -> i32
        %12 = "affine.load"(%4) <{map = #map2}> : (memref<1xi32, 2>) -> i32
        %13 = "arith.addi"(%11, %12) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
        %14 = "arith.addi"(%13, %11) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
        "affine.store"(%14, %10, %arg4) <{map = #map1}> : (i32, memref<320xi32, 2>, index) -> ()
        "affine.yield"() : () -> ()
      }) : () -> ()
      "affine.dma_start"(%10, %1, %arg2, %8, %9, %1, %0) <{dst_map = #map1, src_map = #map1, tag_map = #map1}> : (memref<320xi32, 2>, index, memref<10485760xi32>, index, memref<0xi32, 2>, index, index) -> ()
      "affine.dma_wait"(%9, %1, %0) <{tag_map = #map1}> : (memref<0xi32, 2>, index, index) -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept affine_dialect_cover_2 {
            input: r#"func.func @affine_prefetch_invariant() {
  %0 = memref.alloc() : memref<10x10xf32>
  affine.for %i0 = 0 to 10 {
    affine.for %i1 = 0 to 10 {
      %1 = affine.load %0[%i0, %i1] : memref<10x10xf32>
      // A prefetch shouldn't be hoisted.
      affine.prefetch %0[%i0, %i0], write, locality<0>, data : memref<10x10xf32>
    }
  }

  return
}

// Side-effecting ops shouldn't be hoisted.

func.func @side_effecting_ops() {
  %cst = arith.constant 0.0 : f32
  %m0 = memref.alloc(): memref<1x512x16x16xf32>
  %0 = gpu.wait async
  affine.for %arg783 = 0 to 14 {
    affine.for %arg784 = 0 to 14 {
      affine.parallel (%arg785) = (0) to (512) {
        affine.for %arg786 = 0 to 1 {
          affine.for %arg787 = 0 to 1 {
            affine.for %arg788 = 0 to 1 {
              %m1 = memref.alloc() : memref<1xf32, 3>
              %m2 = memref.alloc() : memref<1xf32, 3>
              affine.store %cst, %m1[0] : memref<1xf32, 3>
              affine.store %cst, %m2[0] : memref<1xf32, 3>
              %memref_2897, %asyncToken_2898 = gpu.alloc async [%0] () : memref<1x512x16x16xf32>
              %2432 = gpu.memcpy async [%0] %memref_2897, %m0 : memref<1x512x16x16xf32>, memref<1x512x16x16xf32>
              affine.for %arg789 = 0 to 16 {
                affine.for %arg790 = 0 to 16 {
                  affine.store %cst, %memref_2897[0, %arg785 + %arg788, %arg789, %arg790] : memref<1x512x16x16xf32>
                }
              }
              memref.dealloc %m2 : memref<1xf32, 3>
              memref.dealloc %m1 : memref<1xf32, 3>
              %2433 = gpu.memcpy async [%0] %m0, %memref_2897 : memref<1x512x16x16xf32>, memref<1x512x16x16xf32>
              %2434 = gpu.dealloc async [%asyncToken_2898] %memref_2897 : memref<1x512x16x16xf32>
            }
          }
        }
      }
    }
  }
  return
}
"#,
            custom: r#"module {
  func.func @affine_prefetch_invariant() {
    %alloc = memref.alloc() : memref<10x10xf32>
    affine.for %arg0 = 0 to 10 {
      affine.for %arg1 = 0 to 10 {
        %0 = affine.load %alloc[%arg0, %arg1] : memref<10x10xf32>
        affine.prefetch %alloc[%arg0, %arg0], write, locality<0>, data : memref<10x10xf32>
      }
    }
    return
  }
  func.func @side_effecting_ops() {
    %cst = arith.constant 0.000000e+00 : f32
    %alloc = memref.alloc() : memref<1x512x16x16xf32>
    %0 = gpu.wait async
    affine.for %arg0 = 0 to 14 {
      affine.for %arg1 = 0 to 14 {
        affine.parallel (%arg2) = (0) to (512) {
          affine.for %arg3 = 0 to 1 {
            affine.for %arg4 = 0 to 1 {
              affine.for %arg5 = 0 to 1 {
                %alloc_0 = memref.alloc() : memref<1xf32, 3>
                %alloc_1 = memref.alloc() : memref<1xf32, 3>
                affine.store %cst, %alloc_0[0] : memref<1xf32, 3>
                affine.store %cst, %alloc_1[0] : memref<1xf32, 3>
                %memref, %asyncToken = gpu.alloc async [%0] () : memref<1x512x16x16xf32>
                %1 = gpu.memcpy async [%0] %memref, %alloc : memref<1x512x16x16xf32>, memref<1x512x16x16xf32>
                affine.for %arg6 = 0 to 16 {
                  affine.for %arg7 = 0 to 16 {
                    affine.store %cst, %memref[0, %arg2 + %arg5, %arg6, %arg7] : memref<1x512x16x16xf32>
                  }
                }
                memref.dealloc %alloc_1 : memref<1xf32, 3>
                memref.dealloc %alloc_0 : memref<1xf32, 3>
                %2 = gpu.memcpy async [%0] %alloc, %memref : memref<1x512x16x16xf32>, memref<1x512x16x16xf32>
                %3 = gpu.dealloc async [%asyncToken] %memref : memref<1x512x16x16xf32>
              }
            }
          }
        }
      }
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
#map1 = affine_map<(d0) -> (d0, d0)>
#map2 = affine_map<() -> (0)>
#map3 = affine_map<() -> (10)>
#map4 = affine_map<(d0, d1, d2, d3) -> (0, d0 + d1, d2, d3)>
#map5 = affine_map<() -> (16)>
#map6 = affine_map<() -> (1)>
#map7 = affine_map<() -> (512)>
#map8 = affine_map<() -> (14)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "affine_prefetch_invariant"}> ({
    %9 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10x10xf32>
    "affine.for"() <{lowerBoundMap = #map2, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map3}> ({
    ^bb0(%arg8: index):
      "affine.for"() <{lowerBoundMap = #map2, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map3}> ({
      ^bb0(%arg9: index):
        %10 = "affine.load"(%9, %arg8, %arg9) <{map = #map}> : (memref<10x10xf32>, index, index) -> f32
        "affine.prefetch"(%9, %arg8) <{isDataCache = true, isWrite = true, localityHint = 0 : i32, map = #map1}> : (memref<10x10xf32>, index) -> ()
        "affine.yield"() : () -> ()
      }) : () -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "side_effecting_ops"}> ({
    %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1x512x16x16xf32>
    %2 = "gpu.wait"() : () -> !gpu.async.token
    "affine.for"() <{lowerBoundMap = #map2, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map8}> ({
    ^bb0(%arg0: index):
      "affine.for"() <{lowerBoundMap = #map2, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map8}> ({
      ^bb0(%arg1: index):
        "affine.parallel"() <{lowerBoundsGroups = dense<1> : tensor<1xi32>, lowerBoundsMap = #map2, reductions = [], steps = [1], upperBoundsGroups = dense<1> : tensor<1xi32>, upperBoundsMap = #map7}> ({
        ^bb0(%arg2: index):
          "affine.for"() <{lowerBoundMap = #map2, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map6}> ({
          ^bb0(%arg3: index):
            "affine.for"() <{lowerBoundMap = #map2, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map6}> ({
            ^bb0(%arg4: index):
              "affine.for"() <{lowerBoundMap = #map2, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map6}> ({
              ^bb0(%arg5: index):
                %3 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1xf32, 3>
                %4 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1xf32, 3>
                "affine.store"(%0, %3) <{map = #map2}> : (f32, memref<1xf32, 3>) -> ()
                "affine.store"(%0, %4) <{map = #map2}> : (f32, memref<1xf32, 3>) -> ()
                %5:2 = "gpu.alloc"(%2) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (!gpu.async.token) -> (memref<1x512x16x16xf32>, !gpu.async.token)
                %6 = "gpu.memcpy"(%2, %5#0, %1) : (!gpu.async.token, memref<1x512x16x16xf32>, memref<1x512x16x16xf32>) -> !gpu.async.token
                "affine.for"() <{lowerBoundMap = #map2, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map5}> ({
                ^bb0(%arg6: index):
                  "affine.for"() <{lowerBoundMap = #map2, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map5}> ({
                  ^bb0(%arg7: index):
                    "affine.store"(%0, %5#0, %arg2, %arg5, %arg6, %arg7) <{map = #map4}> : (f32, memref<1x512x16x16xf32>, index, index, index, index) -> ()
                    "affine.yield"() : () -> ()
                  }) : () -> ()
                  "affine.yield"() : () -> ()
                }) : () -> ()
                "memref.dealloc"(%4) : (memref<1xf32, 3>) -> ()
                "memref.dealloc"(%3) : (memref<1xf32, 3>) -> ()
                %7 = "gpu.memcpy"(%2, %1, %5#0) : (!gpu.async.token, memref<1x512x16x16xf32>, memref<1x512x16x16xf32>) -> !gpu.async.token
                %8 = "gpu.dealloc"(%5#1, %5#0) : (!gpu.async.token, memref<1x512x16x16xf32>) -> !gpu.async.token
                "affine.yield"() : () -> ()
              }) : () -> ()
              "affine.yield"() : () -> ()
            }) : () -> ()
            "affine.yield"() : () -> ()
          }) : () -> ()
          "affine.yield"() : () -> ()
        }) : () -> ()
        "affine.yield"() : () -> ()
      }) : () -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept affine_dialect_cover_3 {
            input: r#"// A test case with affine.parallel.

#flb1 = affine_map<(d0) -> (d0 * 3)>
#fub1 = affine_map<(d0) -> (d0 * 3 + 3)>
#flb0 = affine_map<(d0) -> (d0 * 16)>
#fub0 = affine_map<(d0) -> (d0 * 16 + 16)>
#pub1 = affine_map<(d0)[s0] -> (s0, d0 * 3 + 3)>
#pub0 = affine_map<(d0)[s0] -> (s0, d0 * 16 + 16)>
#lb1 = affine_map<(d0) -> (d0 * 480)>
#ub1 = affine_map<(d0)[s0] -> (s0, d0 * 480 + 480)>
#lb0 = affine_map<(d0) -> (d0 * 110)>
#ub0 = affine_map<(d0)[s0] -> (d0 * 110 + 110, s0 floordiv 3)>

#set0 = affine_set<(d0, d1)[s0, s1] : (d0 * -16 + s0 - 16 >= 0, d1 * -3 + s1 - 3 >= 0)>

func.func @perfect_if_else(%arg0 : memref<?x?xf64>, %arg1 : memref<?x?xf64>, %v : f64,
            %arg4 : index, %arg5 : index, %arg6 : index, %sym : index) {
  affine.for %arg7 = #lb0(%arg5) to min #ub0(%arg5)[%sym] {
    affine.parallel (%i0, %j0) = (0, 0) to (symbol(%sym), 100) step (10, 10) {
      affine.for %arg8 = #lb1(%arg4) to min #ub1(%arg4)[%sym] {
        affine.if #set0(%arg6, %arg7)[%sym, %sym] {
          affine.for %arg9 = #flb0(%arg6) to #fub0(%arg6) {
            affine.for %arg10 = #flb1(%arg7) to #fub1(%arg7) {
              affine.store %v, %arg0[0, 0] : memref<?x?xf64>
            }
          }
        } else {
          affine.for %arg9 = #lb0(%arg6) to min #pub0(%arg6)[%sym] {
            affine.for %arg10 = #lb1(%arg7) to min #pub1(%arg7)[%sym] {
              affine.store %v, %arg0[0, 0] : memref<?x?xf64>
            }
          }
        }
      }
    }
  }
  return
}


// With multiple if ops in a function, the test pass just looks for the first if
// op that it is able to successfully hoist.

func.func @multiple_if(%N : index) {
  affine.if affine_set<() : (0 == 0)>() {
    func.call @external() : () -> ()
  }
  affine.for %i = 0 to 100 {
    affine.if affine_set<()[s0] : (s0 >= 0)>()[%N] {
      func.call @external() : () -> ()
    }
  }
  return
}

func.func private @external()

// Check to ensure affine.parallel ops are handled as well.

#set = affine_set<(d0) : (-d0 + 3 >= 0)>
func.func @affine_parallel(%arg0: memref<35xf32>) -> memref<35xf32> {
  %0 = llvm.mlir.constant(1.000000e+00 : f32) : f32
  %alloc = memref.alloc() {alignment = 64 : i64} : memref<35xf32>
  affine.parallel (%arg1) = (0) to (35) step (32) {
    // This can't be hoisted further.
    affine.if #set(%arg1) {
      affine.parallel (%arg2) = (%arg1) to (%arg1 + 32) {
        %1 = affine.load %arg0[%arg2] : memref<35xf32>
        %2 = llvm.fdiv %0, %1 : f32
        affine.store %2, %alloc[%arg2] : memref<35xf32>
      }
    } else {
      affine.parallel (%arg2) = (%arg1) to (min(%arg1 + 32, 35)) {
        %1 = affine.load %arg0[%arg2] : memref<35xf32>
        %2 = llvm.fdiv %0, %1 : f32
        affine.store %2, %alloc[%arg2] : memref<35xf32>
      }
    }
  }
  return %alloc : memref<35xf32>
}
"#,
            custom: r#"#map = affine_map<(d0) -> (d0 * 110)>
#map1 = affine_map<(d0)[s0] -> (d0 * 110 + 110, s0 floordiv 3)>
#map2 = affine_map<(d0) -> (d0 * 480)>
#map3 = affine_map<(d0)[s0] -> (s0, d0 * 480 + 480)>
#map4 = affine_map<(d0) -> (d0 * 16)>
#map5 = affine_map<(d0) -> (d0 * 16 + 16)>
#map6 = affine_map<(d0) -> (d0 * 3)>
#map7 = affine_map<(d0) -> (d0 * 3 + 3)>
#map8 = affine_map<(d0)[s0] -> (s0, d0 * 16 + 16)>
#map9 = affine_map<(d0)[s0] -> (s0, d0 * 3 + 3)>
#set = affine_set<(d0, d1)[s0, s1] : (d0 * -16 + s0 - 16 >= 0, d1 * -3 + s1 - 3 >= 0)>
#set1 = affine_set<() : (0 == 0)>
#set2 = affine_set<()[s0] : (s0 >= 0)>
#set3 = affine_set<(d0) : (-d0 + 3 >= 0)>
module {
  func.func @perfect_if_else(%arg0: memref<?x?xf64>, %arg1: memref<?x?xf64>, %arg2: f64, %arg3: index, %arg4: index, %arg5: index, %arg6: index) {
    affine.for %arg7 = #map(%arg4) to min #map1(%arg4)[%arg6] {
      affine.parallel (%arg8, %arg9) = (0, 0) to (symbol(%arg6), 100) step (10, 10) {
        affine.for %arg10 = #map2(%arg3) to min #map3(%arg3)[%arg6] {
          affine.if #set(%arg5, %arg7)[%arg6, %arg6] {
            affine.for %arg11 = #map4(%arg5) to #map5(%arg5) {
              affine.for %arg12 = #map6(%arg7) to #map7(%arg7) {
                affine.store %arg2, %arg0[0, 0] : memref<?x?xf64>
              }
            }
          } else {
            affine.for %arg11 = #map(%arg5) to min #map8(%arg5)[%arg6] {
              affine.for %arg12 = #map2(%arg7) to min #map9(%arg7)[%arg6] {
                affine.store %arg2, %arg0[0, 0] : memref<?x?xf64>
              }
            }
          }
        }
      }
    }
    return
  }
  func.func @multiple_if(%arg0: index) {
    affine.if #set1() {
      func.call @external() : () -> ()
    }
    affine.for %arg1 = 0 to 100 {
      affine.if #set2()[%arg0] {
        func.call @external() : () -> ()
      }
    }
    return
  }
  func.func private @external()
  func.func @affine_parallel(%arg0: memref<35xf32>) -> memref<35xf32> {
    %0 = llvm.mlir.constant(1.000000e+00 : f32) : f32
    %alloc = memref.alloc() {alignment = 64 : i64} : memref<35xf32>
    affine.parallel (%arg1) = (0) to (35) step (32) {
      affine.if #set3(%arg1) {
        affine.parallel (%arg2) = (%arg1) to (%arg1 + 32) {
          %1 = affine.load %arg0[%arg2] : memref<35xf32>
          %2 = llvm.fdiv %0, %1 : f32
          affine.store %2, %alloc[%arg2] : memref<35xf32>
        }
      } else {
        affine.parallel (%arg2) = (%arg1) to (min(%arg1 + 32, 35)) {
          %1 = affine.load %arg0[%arg2] : memref<35xf32>
          %2 = llvm.fdiv %0, %1 : f32
          affine.store %2, %alloc[%arg2] : memref<35xf32>
        }
      }
    }
    return %alloc : memref<35xf32>
  }
}

"#,
            generic: r#"#map = affine_map<() -> (0, 0)>
#map1 = affine_map<(d0) -> (d0 * 3)>
#map2 = affine_map<(d0) -> (d0 * 3 + 3)>
#map3 = affine_map<(d0) -> (d0 * 16)>
#map4 = affine_map<(d0) -> (d0 * 16 + 16)>
#map5 = affine_map<(d0) -> (d0 * 480)>
#map6 = affine_map<(d0)[s0] -> (s0, d0 * 3 + 3)>
#map7 = affine_map<(d0) -> (d0 * 110)>
#map8 = affine_map<(d0)[s0] -> (s0, d0 * 16 + 16)>
#map9 = affine_map<(d0)[s0] -> (s0, d0 * 480 + 480)>
#map10 = affine_map<()[s0] -> (s0, 100)>
#map11 = affine_map<(d0)[s0] -> (d0 * 110 + 110, s0 floordiv 3)>
#map12 = affine_map<() -> (0)>
#map13 = affine_map<() -> (100)>
#map14 = affine_map<(d0) -> (d0)>
#map15 = affine_map<(d0) -> (d0 + 32)>
#map16 = affine_map<(d0) -> (d0 + 32, 35)>
#map17 = affine_map<() -> (35)>
#set = affine_set<(d0, d1)[s0, s1] : (d0 * -16 + s0 - 16 >= 0, d1 * -3 + s1 - 3 >= 0)>
#set1 = affine_set<() : (0 == 0)>
#set2 = affine_set<()[s0] : (s0 >= 0)>
#set3 = affine_set<(d0) : (-d0 + 3 >= 0)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?xf64>, memref<?x?xf64>, f64, index, index, index, index) -> (), sym_name = "perfect_if_else"}> ({
  ^bb0(%arg6: memref<?x?xf64>, %arg7: memref<?x?xf64>, %arg8: f64, %arg9: index, %arg10: index, %arg11: index, %arg12: index):
    "affine.for"(%arg10, %arg10, %arg12) <{lowerBoundMap = #map7, operandSegmentSizes = array<i32: 1, 2, 0>, step = 1 : index, upperBoundMap = #map11}> ({
    ^bb0(%arg13: index):
      "affine.parallel"(%arg12) <{lowerBoundsGroups = dense<1> : tensor<2xi32>, lowerBoundsMap = #map, reductions = [], steps = [10, 10], upperBoundsGroups = dense<1> : tensor<2xi32>, upperBoundsMap = #map10}> ({
      ^bb0(%arg14: index, %arg15: index):
        "affine.for"(%arg9, %arg9, %arg12) <{lowerBoundMap = #map5, operandSegmentSizes = array<i32: 1, 2, 0>, step = 1 : index, upperBoundMap = #map9}> ({
        ^bb0(%arg16: index):
          "affine.if"(%arg11, %arg13, %arg12, %arg12) <{condition = #set}> ({
            "affine.for"(%arg11, %arg11) <{lowerBoundMap = #map3, operandSegmentSizes = array<i32: 1, 1, 0>, step = 1 : index, upperBoundMap = #map4}> ({
            ^bb0(%arg19: index):
              "affine.for"(%arg13, %arg13) <{lowerBoundMap = #map1, operandSegmentSizes = array<i32: 1, 1, 0>, step = 1 : index, upperBoundMap = #map2}> ({
              ^bb0(%arg20: index):
                "affine.store"(%arg8, %arg6) <{map = #map}> : (f64, memref<?x?xf64>) -> ()
                "affine.yield"() : () -> ()
              }) : (index, index) -> ()
              "affine.yield"() : () -> ()
            }) : (index, index) -> ()
            "affine.yield"() : () -> ()
          }, {
            "affine.for"(%arg11, %arg11, %arg12) <{lowerBoundMap = #map7, operandSegmentSizes = array<i32: 1, 2, 0>, step = 1 : index, upperBoundMap = #map8}> ({
            ^bb0(%arg17: index):
              "affine.for"(%arg13, %arg13, %arg12) <{lowerBoundMap = #map5, operandSegmentSizes = array<i32: 1, 2, 0>, step = 1 : index, upperBoundMap = #map6}> ({
              ^bb0(%arg18: index):
                "affine.store"(%arg8, %arg6) <{map = #map}> : (f64, memref<?x?xf64>) -> ()
                "affine.yield"() : () -> ()
              }) : (index, index, index) -> ()
              "affine.yield"() : () -> ()
            }) : (index, index, index) -> ()
            "affine.yield"() : () -> ()
          }) : (index, index, index, index) -> ()
          "affine.yield"() : () -> ()
        }) : (index, index, index) -> ()
        "affine.yield"() : () -> ()
      }) : (index) -> ()
      "affine.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index) -> (), sym_name = "multiple_if"}> ({
  ^bb0(%arg4: index):
    "affine.if"() <{condition = #set1}> ({
      "func.call"() <{callee = @external}> : () -> ()
      "affine.yield"() : () -> ()
    }, {
    }) : () -> ()
    "affine.for"() <{lowerBoundMap = #map12, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map13}> ({
    ^bb0(%arg5: index):
      "affine.if"(%arg4) <{condition = #set2}> ({
        "func.call"() <{callee = @external}> : () -> ()
        "affine.yield"() : () -> ()
      }, {
      }) : (index) -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "external", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = (memref<35xf32>) -> memref<35xf32>, sym_name = "affine_parallel"}> ({
  ^bb0(%arg0: memref<35xf32>):
    %0 = "llvm.mlir.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %1 = "memref.alloc"() <{alignment = 64 : i64, operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<35xf32>
    "affine.parallel"() <{lowerBoundsGroups = dense<1> : tensor<1xi32>, lowerBoundsMap = #map12, reductions = [], steps = [32], upperBoundsGroups = dense<1> : tensor<1xi32>, upperBoundsMap = #map17}> ({
    ^bb0(%arg1: index):
      "affine.if"(%arg1) <{condition = #set3}> ({
        "affine.parallel"(%arg1, %arg1) <{lowerBoundsGroups = dense<1> : tensor<1xi32>, lowerBoundsMap = #map14, reductions = [], steps = [1], upperBoundsGroups = dense<1> : tensor<1xi32>, upperBoundsMap = #map15}> ({
        ^bb0(%arg3: index):
          %4 = "affine.load"(%arg0, %arg3) <{map = #map14}> : (memref<35xf32>, index) -> f32
          %5 = "llvm.fdiv"(%0, %4) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32) -> f32
          "affine.store"(%5, %1, %arg3) <{map = #map14}> : (f32, memref<35xf32>, index) -> ()
          "affine.yield"() : () -> ()
        }) : (index, index) -> ()
        "affine.yield"() : () -> ()
      }, {
        "affine.parallel"(%arg1, %arg1) <{lowerBoundsGroups = dense<1> : tensor<1xi32>, lowerBoundsMap = #map14, reductions = [], steps = [1], upperBoundsGroups = dense<2> : tensor<1xi32>, upperBoundsMap = #map16}> ({
        ^bb0(%arg2: index):
          %2 = "affine.load"(%arg0, %arg2) <{map = #map14}> : (memref<35xf32>, index) -> f32
          %3 = "llvm.fdiv"(%0, %2) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32) -> f32
          "affine.store"(%3, %1, %arg2) <{map = #map14}> : (f32, memref<35xf32>, index) -> ()
          "affine.yield"() : () -> ()
        }) : (index, index) -> ()
        "affine.yield"() : () -> ()
      }) : (index) -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"(%1) : (memref<35xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept affine_dialect_cover_4 {
            input: r#"func.func @vector_load_vector_store_2d() {
  %0 = memref.alloc() : memref<100x100xf32>
  affine.for %i0 = 0 to 16 step 2{
    affine.for %i1 = 0 to 16 step 8 {
      %1 = affine.vector_load %0[%i0, %i1] : memref<100x100xf32>, vector<2x8xf32>
      affine.vector_store %1, %0[%i0, %i1] : memref<100x100xf32>, vector<2x8xf32>
    }
  }
  return
}
"#,
            custom: r#"module {
  func.func @vector_load_vector_store_2d() {
    %alloc = memref.alloc() : memref<100x100xf32>
    affine.for %arg0 = 0 to 16 step 2 {
      affine.for %arg1 = 0 to 16 step 8 {
        %0 = affine.vector_load %alloc[%arg0, %arg1] : memref<100x100xf32>, vector<2x8xf32>
        affine.vector_store %0, %alloc[%arg0, %arg1] : memref<100x100xf32>, vector<2x8xf32>
      }
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
#map1 = affine_map<() -> (0)>
#map2 = affine_map<() -> (16)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "vector_load_vector_store_2d"}> ({
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<100x100xf32>
    "affine.for"() <{lowerBoundMap = #map1, operandSegmentSizes = array<i32: 0, 0, 0>, step = 2 : index, upperBoundMap = #map2}> ({
    ^bb0(%arg0: index):
      "affine.for"() <{lowerBoundMap = #map1, operandSegmentSizes = array<i32: 0, 0, 0>, step = 8 : index, upperBoundMap = #map2}> ({
      ^bb0(%arg1: index):
        %1 = "affine.vector_load"(%0, %arg0, %arg1) <{map = #map}> : (memref<100x100xf32>, index, index) -> vector<2x8xf32>
        "affine.vector_store"(%1, %0, %arg0, %arg1) <{map = #map}> : (vector<2x8xf32>, memref<100x100xf32>, index, index) -> ()
        "affine.yield"() : () -> ()
      }) : () -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept affine_dialect_cover_5 {
            input: r#"// Loop unrolling when the yielded value is loop iv.
func.func @loop_unroll_yield_loop_iv() {
  %c1 = arith.constant 1 : index
  %103 = affine.for %arg2 = 0 to 40 step 2 iter_args(%arg3 = %c1) -> (index) {
    %324 = affine.max affine_map<(d0) -> (-d0 + 64, (d0 floordiv 8) ceildiv 64, -d0 - 16, d0 * -64)>(%arg2)
    affine.yield %arg2 : index
  }
  return
}
"#,
            custom: r#"#map = affine_map<(d0) -> (-d0 + 64, (d0 floordiv 8) ceildiv 64, -d0 - 16, d0 * -64)>
module {
  func.func @loop_unroll_yield_loop_iv() {
    %c1 = arith.constant 1 : index
    %0 = affine.for %arg0 = 0 to 40 step 2 iter_args(%arg1 = %c1) -> (index) {
      %1 = affine.max #map(%arg0)
      affine.yield %arg0 : index
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (-d0 + 64, (d0 floordiv 8) ceildiv 64, -d0 - 16, d0 * -64)>
#map1 = affine_map<() -> (0)>
#map2 = affine_map<() -> (40)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "loop_unroll_yield_loop_iv"}> ({
    %0 = "arith.constant"() <{value = 1 : index}> : () -> index
    %1 = "affine.for"(%0) <{lowerBoundMap = #map1, operandSegmentSizes = array<i32: 0, 0, 1>, step = 2 : index, upperBoundMap = #map2}> ({
    ^bb0(%arg0: index, %arg1: index):
      %2 = "affine.max"(%arg0) <{map = #map}> : (index) -> index
      "affine.yield"(%arg0) : (index) -> ()
    }) : (index) -> index
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept affine_dialect_cover_6 {
            input: r#"func.func @reduce() {
  %c2 = arith.constant 2 : index
  %cst_0 = arith.constant -0.000000e+00 : f32
  %0 = memref.alloc() : memref<128x384xf32>
  linalg.fill ins(%cst_0 : f32) outs(%0 : memref<128x384xf32>)
  %2 = memref.alloc() : memref<128xf32>
  linalg.fill ins(%cst_0 : f32) outs(%2 : memref<128xf32>)
  scf.forall (%arg0) in (%c2) {
    %7 = affine.min affine_map<(d0) -> (d0 * -64 + 128, 64)>(%arg0)
    %8 = affine.max affine_map<(d0) -> (0, d0)>(%7)
    %9 = affine.apply affine_map<(d0) -> (d0 * 64)>(%arg0)
    %10 = affine.min affine_map<(d0, d1) -> (d1 * -64 + 128, d0)>(%8, %arg0)

    %11 = memref.subview %0[%9, 0] [%10, 384] [1, 1] :
      memref<128x384xf32> to memref<?x384xf32, affine_map<(d0, d1)[s0] -> (d0 * 384 + s0 + d1)>>
    %12 = memref.subview %2[%9] [%10] [1] :
      memref<128xf32> to memref<?xf32, affine_map<(d0)[s0] -> (d0 + s0)>>

    linalg.generic {indexing_maps = [affine_map<(d0, d1) -> (d0, d1)>,
                                      affine_map<(d0, d1) -> (d0)>],
                     iterator_types = ["parallel", "reduction"]}
      ins(%11 : memref<?x384xf32, affine_map<(d0, d1)[s0] -> (d0 * 384 + s0 + d1)>>)
      outs(%12 : memref<?xf32, affine_map<(d0)[s0] -> (d0 + s0)>>) {
        ^bb0(%arg1: f32, %arg2: f32):
          %14 = arith.addf %arg1, %arg2 : f32
          linalg.yield %14 : f32
      }
  }
  return
}
"#,
            custom: r#"#map = affine_map<(d0) -> (d0 * -64 + 128, 64)>
#map1 = affine_map<(d0) -> (0, d0)>
#map2 = affine_map<(d0) -> (d0 * 64)>
#map3 = affine_map<(d0, d1) -> (d1 * -64 + 128, d0)>
#map4 = affine_map<(d0, d1)[s0] -> (d0 * 384 + s0 + d1)>
#map5 = affine_map<(d0)[s0] -> (d0 + s0)>
#map6 = affine_map<(d0, d1) -> (d0, d1)>
#map7 = affine_map<(d0, d1) -> (d0)>
module {
  func.func @reduce() {
    %c2 = arith.constant 2 : index
    %cst = arith.constant -0.000000e+00 : f32
    %alloc = memref.alloc() : memref<128x384xf32>
    linalg.fill ins(%cst : f32) outs(%alloc : memref<128x384xf32>)
    %alloc_0 = memref.alloc() : memref<128xf32>
    linalg.fill ins(%cst : f32) outs(%alloc_0 : memref<128xf32>)
    scf.forall (%arg0) in (%c2) {
      %0 = affine.min #map(%arg0)
      %1 = affine.max #map1(%0)
      %2 = affine.apply #map2(%arg0)
      %3 = affine.min #map3(%1, %arg0)
      %subview = memref.subview %alloc[%2, 0] [%3, 384] [1, 1] : memref<128x384xf32> to memref<?x384xf32, #map4>
      %subview_1 = memref.subview %alloc_0[%2] [%3] [1] : memref<128xf32> to memref<?xf32, #map5>
      linalg.generic {indexing_maps = [#map6, #map7], iterator_types = ["parallel", "reduction"]} ins(%subview : memref<?x384xf32, #map4>) outs(%subview_1 : memref<?xf32, #map5>) {
      ^bb0(%in: f32, %out: f32):
        %4 = arith.addf %in, %out : f32
        linalg.yield %4 : f32
      }
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0 * -64 + 128, 64)>
#map1 = affine_map<(d0) -> (0, d0)>
#map2 = affine_map<(d0) -> (d0 * 64)>
#map3 = affine_map<(d0, d1) -> (d1 * -64 + 128, d0)>
#map4 = affine_map<(d0, d1)[s0] -> (d0 * 384 + s0 + d1)>
#map5 = affine_map<(d0)[s0] -> (d0 + s0)>
#map6 = affine_map<(d0, d1) -> (d0, d1)>
#map7 = affine_map<(d0, d1) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "reduce"}> ({
    %0 = "arith.constant"() <{value = 2 : index}> : () -> index
    %1 = "arith.constant"() <{value = -0.000000e+00 : f32}> : () -> f32
    %2 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<128x384xf32>
    "linalg.fill"(%1, %2) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg5: f32, %arg6: f32):
      "linalg.yield"(%arg5) : (f32) -> ()
    }) : (f32, memref<128x384xf32>) -> ()
    %3 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<128xf32>
    "linalg.fill"(%1, %3) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg3: f32, %arg4: f32):
      "linalg.yield"(%arg3) : (f32) -> ()
    }) : (f32, memref<128xf32>) -> ()
    "scf.forall"(%0) <{operandSegmentSizes = array<i32: 0, 1, 0, 0>, staticLowerBound = array<i64: 0>, staticStep = array<i64: 1>, staticUpperBound = array<i64: -9223372036854775808>}> ({
    ^bb0(%arg0: index):
      %4 = "affine.min"(%arg0) <{map = #map}> : (index) -> index
      %5 = "affine.max"(%4) <{map = #map1}> : (index) -> index
      %6 = "affine.apply"(%arg0) <{map = #map2}> : (index) -> index
      %7 = "affine.min"(%5, %arg0) <{map = #map3}> : (index, index) -> index
      %8 = "memref.subview"(%2, %6, %7) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>, static_offsets = array<i64: -9223372036854775808, 0>, static_sizes = array<i64: -9223372036854775808, 384>, static_strides = array<i64: 1, 1>}> : (memref<128x384xf32>, index, index) -> memref<?x384xf32, #map4>
      %9 = "memref.subview"(%3, %6, %7) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>, static_offsets = array<i64: -9223372036854775808>, static_sizes = array<i64: -9223372036854775808>, static_strides = array<i64: 1>}> : (memref<128xf32>, index, index) -> memref<?xf32, #map5>
      "linalg.generic"(%8, %9) <{indexing_maps = [#map6, #map7], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<reduction>], operandSegmentSizes = array<i32: 1, 1>}> ({
      ^bb0(%arg1: f32, %arg2: f32):
        %10 = "arith.addf"(%arg1, %arg2) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
        "linalg.yield"(%10) : (f32) -> ()
      }) : (memref<?x384xf32, #map4>, memref<?xf32, #map5>) -> ()
      "scf.forall.in_parallel"() ({
      ^bb0:
      }) : () -> ()
    }) : (index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify affine_rule_cover_0 {
            input: r#"#map = affine_map<(d0) -> (d0 + 1)>
#map1 = affine_map<(d0) -> (d0)>
#map2 = affine_map<() -> (0)>
#map3 = affine_map<() -> (10)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test7"}> ({
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
    "affine.for"() <{lowerBoundMap = #map2, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map3}> ({
    ^bb0(%arg0: index):
      %1 = "affine.apply"(%arg0) <{map = #map}> : (index) -> index
      %2 = "affine.load"(%0, %1) <{map = #map1}> : (memref<10xf32>, index) -> f32
      "affine.store"(%2, %0, %1) <{map = #map1}> : (f32, memref<10xf32>, index) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"block with no terminator, has "affine.store"(%2, %0, %1) <{map = affine_map<(d0) -> (d0)>}> : (f32, memref<10xf32>, index) -> ()"#,
        }
        accept affine_rule_cover_1 {
            input: r#"func.func @affine_constant_loops() {
  affine.for %i = 0 to 10 {
  }
  affine.for %i = 0 to 10 step 2 {
    affine.yield
  }
  affine.for %i = 10 to 0 {
    affine.yield
  }
  return
}
"#,
            custom: r#"module {
  func.func @affine_constant_loops() {
    affine.for %arg0 = 0 to 10 {
    }
    affine.for %arg0 = 0 to 10 step 2 {
    }
    affine.for %arg0 = 10 to 0 {
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<() -> (0)>
#map1 = affine_map<() -> (10)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "affine_constant_loops"}> ({
    "affine.for"() <{lowerBoundMap = #map, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map1}> ({
    ^bb0(%arg2: index):
      "affine.yield"() : () -> ()
    }) : () -> ()
    "affine.for"() <{lowerBoundMap = #map, operandSegmentSizes = array<i32: 0, 0, 0>, step = 2 : index, upperBoundMap = #map1}> ({
    ^bb0(%arg1: index):
      "affine.yield"() : () -> ()
    }) : () -> ()
    "affine.for"() <{lowerBoundMap = #map1, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map}> ({
    ^bb0(%arg0: index):
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept affine_dialect_cover_1 {
            input: r#"func.func @delin_apply_cancel_exact_dim(%arg0: memref<?xindex>) {
  affine.for %arg1 = 0 to 256 {
    %a:3 = affine.delinearize_index %arg1 into (2, 2, 64) : index, index, index
    %i = affine.apply affine_map<(d0, d1, d2) -> (d0 + d1 * 128 + d2 * 64)>(%a#2, %a#0, %a#1)
    memref.store %i, %arg0[%i] : memref<?xindex>
  }
  return
}

func.func @many_to_one_dynamic_tail(%a: index, %b: index, %c: index, %dyn: index) -> (index, index) {
  %dyn_times_8 = affine.apply affine_map<()[s0] -> (s0 * 8)>()[%dyn]
  %0 = affine.linearize_index disjoint [%a, %b, %c] by (4, %dyn, 8) : index
  %1:2 = affine.delinearize_index %0 into (4, %dyn_times_8) : index, index
  return %1#0, %1#1 : index, index
}
"#,
            custom: r#"#map = affine_map<(d0, d1, d2) -> (d0 + d1 * 128 + d2 * 64)>
#map1 = affine_map<()[s0] -> (s0 * 8)>
module {
  func.func @delin_apply_cancel_exact_dim(%arg0: memref<?xindex>) {
    affine.for %arg1 = 0 to 256 {
      %0:3 = affine.delinearize_index %arg1 into (2, 2, 64) : index, index, index
      %1 = affine.apply #map(%0#2, %0#0, %0#1)
      memref.store %1, %arg0[%1] : memref<?xindex>
    }
    return
  }
  func.func @many_to_one_dynamic_tail(%arg0: index, %arg1: index, %arg2: index, %arg3: index) -> (index, index) {
    %0 = affine.apply #map1()[%arg3]
    %1 = affine.linearize_index disjoint [%arg0, %arg1, %arg2] by (4, %arg3, 8) : index
    %2:2 = affine.delinearize_index %1 into (4, %0) : index, index
    return %2#0, %2#1 : index, index
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0 + d1 * 128 + d2 * 64)>
#map1 = affine_map<() -> (0)>
#map2 = affine_map<() -> (256)>
#map3 = affine_map<()[s0] -> (s0 * 8)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<?xindex>) -> (), sym_name = "delin_apply_cancel_exact_dim"}> ({
  ^bb0(%arg4: memref<?xindex>):
    "affine.for"() <{lowerBoundMap = #map1, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map2}> ({
    ^bb0(%arg5: index):
      %3:3 = "affine.delinearize_index"(%arg5) <{static_basis = array<i64: 2, 2, 64>}> : (index) -> (index, index, index)
      %4 = "affine.apply"(%3#2, %3#0, %3#1) <{map = #map}> : (index, index, index) -> index
      "memref.store"(%4, %arg4, %4) : (index, memref<?xindex>, index) -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index, index, index) -> (index, index), sym_name = "many_to_one_dynamic_tail"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: index):
    %0 = "affine.apply"(%arg3) <{map = #map3}> : (index) -> index
    %1 = "affine.linearize_index"(%arg0, %arg1, %arg2, %arg3) <{disjoint, operandSegmentSizes = array<i32: 3, 1>, static_basis = array<i64: 4, -9223372036854775808, 8>}> : (index, index, index, index) -> index
    %2:2 = "affine.delinearize_index"(%1, %0) <{static_basis = array<i64: 4, -9223372036854775808>}> : (index, index) -> (index, index)
    "func.return"(%2#0, %2#1) : (index, index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
