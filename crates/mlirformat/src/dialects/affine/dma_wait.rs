#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `affine.dma_wait`: affine dma wait operation
///
/// The `affine.dma_wait` op blocks until the completion of a DMA operation
/// associated with the tag element `%tag[%index]`. `%tag` is a memref, and
/// `%index` has to be an index with the same restrictions as any load/store
/// index. In particular, index for each memref dimension must be an affine
/// expression of loop induction variables and symbols. `%num_elements` is the
/// number of elements associated with the DMA operation.
///
/// Example:
///
/// ```mlir
/// affine.dma_start %src[%i, %j], %dst[%k, %l], %tag[%index], %num_elements :
///   memref<2048xf32, 0>, memref<256xf32, 1>, memref<1xi32, 2>
/// ...
/// affine.dma_wait %tag[%index], %num_elements : memref<1xi32, 2>
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op("affine.dma_wait", traits(MemRefsNormalizable), effects(custom))]
pub struct AffineDmaWaitOp<'a> {
    #[slot(operand_ty)]
    pub operand: Vec<ValueId>,
    pub tag_map: Attribute<'a>,
    pub operand_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept dma_wait_accept_0 {
            input: r#"func.func @same_memref_source_and_tag(%arg0: index, %arg1: index) {
  %c0 = arith.constant 0 : index
  %alloc = memref.alloc() : memref<1xf32>
  %alloc_0 = memref.alloc() : memref<100x100xf32, 2>
  affine.for %arg2 = 0 to 1 {
    affine.dma_start %alloc[%arg0], %alloc_0[%arg0, %arg0], %alloc[%c0], %c0 : memref<1xf32>, memref<100x100xf32, 2>, memref<1xf32>
    affine.dma_wait %alloc[%c0], %c0 : memref<1xf32>
  }
  return
}
"#,
            custom: r#"module {
  func.func @same_memref_source_and_tag(%arg0: index, %arg1: index) {
    %c0 = arith.constant 0 : index
    %alloc = memref.alloc() : memref<1xf32>
    %alloc_0 = memref.alloc() : memref<100x100xf32, 2>
    affine.for %arg2 = 0 to 1 {
      affine.dma_start %alloc[%arg0], %alloc_0[%arg0, %arg0], %alloc[%c0], %c0 : memref<1xf32>, memref<100x100xf32, 2>, memref<1xf32>
      affine.dma_wait %alloc[%c0], %c0 : memref<1xf32>
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0, d0)>
#map1 = affine_map<(d0) -> (d0)>
#map2 = affine_map<() -> (0)>
#map3 = affine_map<() -> (1)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> (), sym_name = "same_memref_source_and_tag"}> ({
  ^bb0(%arg0: index, %arg1: index):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1xf32>
    %2 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<100x100xf32, 2>
    "affine.for"() <{lowerBoundMap = #map2, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map3}> ({
    ^bb0(%arg2: index):
      "affine.dma_start"(%1, %arg0, %2, %arg0, %1, %0, %0) <{dst_map = #map, src_map = #map1, tag_map = #map1}> : (memref<1xf32>, index, memref<100x100xf32, 2>, index, memref<1xf32>, index, index) -> ()
      "affine.dma_wait"(%1, %0, %0) <{tag_map = #map1}> : (memref<1xf32>, index, index) -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept dma_wait_accept_1 {
            input: r#"func.func @test0(%arg0 : index, %arg1 : index) {
  %0 = memref.alloc() : memref<100x100xf32>
  %1 = memref.alloc() : memref<100x100xf32, affine_map<(d0, d1) -> (d0, d1)>, 2>
  %2 = memref.alloc() : memref<1xi32>
  %c0 = arith.constant 0 : index
  %c64 = arith.constant 64 : index
  affine.for %i0 = 0 to 10 {
    affine.for %i1 = 0 to 10 {
      affine.dma_start %0[%i0, %i1], %1[%i0, %i1], %2[%c0], %c64
        : memref<100x100xf32>, memref<100x100xf32, 2>, memref<1xi32>
      affine.dma_wait %2[%c0], %c64 : memref<1xi32>
    }
  }
  return
}
"#,
            custom: r#"module {
  func.func @test0(%arg0: index, %arg1: index) {
    %alloc = memref.alloc() : memref<100x100xf32>
    %alloc_0 = memref.alloc() : memref<100x100xf32, 2>
    %alloc_1 = memref.alloc() : memref<1xi32>
    %c0 = arith.constant 0 : index
    %c64 = arith.constant 64 : index
    affine.for %arg2 = 0 to 10 {
      affine.for %arg3 = 0 to 10 {
        affine.dma_start %alloc[%arg2, %arg3], %alloc_0[%arg2, %arg3], %alloc_1[%c0], %c64 : memref<100x100xf32>, memref<100x100xf32, 2>, memref<1xi32>
        affine.dma_wait %alloc_1[%c0], %c64 : memref<1xi32>
      }
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
#map1 = affine_map<(d0) -> (d0)>
#map2 = affine_map<() -> (0)>
#map3 = affine_map<() -> (10)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> (), sym_name = "test0"}> ({
  ^bb0(%arg0: index, %arg1: index):
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<100x100xf32>
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<100x100xf32, 2>
    %2 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1xi32>
    %3 = "arith.constant"() <{value = 0 : index}> : () -> index
    %4 = "arith.constant"() <{value = 64 : index}> : () -> index
    "affine.for"() <{lowerBoundMap = #map2, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map3}> ({
    ^bb0(%arg2: index):
      "affine.for"() <{lowerBoundMap = #map2, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map3}> ({
      ^bb0(%arg3: index):
        "affine.dma_start"(%0, %arg2, %arg3, %1, %arg2, %arg3, %2, %3, %4) <{dst_map = #map, src_map = #map, tag_map = #map1}> : (memref<100x100xf32>, index, index, memref<100x100xf32, 2>, index, index, memref<1xi32>, index, index) -> ()
        "affine.dma_wait"(%2, %3, %4) <{tag_map = #map1}> : (memref<1xi32>, index, index) -> ()
        "affine.yield"() : () -> ()
      }) : () -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept dma_wait_accept_2 {
            input: r#"func.func @test2(%arg0 : index, %arg1 : index) {
  %0 = memref.alloc() : memref<100x100xf32>
  %1 = memref.alloc() : memref<100x100xf32, affine_map<(d0, d1) -> (d0, d1)>, 2>
  %2 = memref.alloc() : memref<1xi32>
  %c0 = arith.constant 0 : index
  %c64 = arith.constant 64 : index
  affine.for %i0 = 0 to 10 {
    affine.for %i1 = 0 to 10 {
      affine.dma_start %0[%i0 + %arg0, %i1], %1[%i0, %i1 + %arg1 + 5],
                       %2[%c0], %c64
        : memref<100x100xf32>, memref<100x100xf32, 2>, memref<1xi32>
      affine.dma_wait %2[%c0], %c64 : memref<1xi32>
    }
  }
  return
}
"#,
            custom: r#"module {
  func.func @test2(%arg0: index, %arg1: index) {
    %alloc = memref.alloc() : memref<100x100xf32>
    %alloc_0 = memref.alloc() : memref<100x100xf32, 2>
    %alloc_1 = memref.alloc() : memref<1xi32>
    %c0 = arith.constant 0 : index
    %c64 = arith.constant 64 : index
    affine.for %arg2 = 0 to 10 {
      affine.for %arg3 = 0 to 10 {
        affine.dma_start %alloc[%arg2 + %arg0, %arg3], %alloc_0[%arg2, %arg3 + %arg1 + 5], %alloc_1[%c0], %c64 : memref<100x100xf32>, memref<100x100xf32, 2>, memref<1xi32>
        affine.dma_wait %alloc_1[%c0], %c64 : memref<1xi32>
      }
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d1 + d2 + 5)>
#map1 = affine_map<(d0, d1, d2) -> (d0 + d1, d2)>
#map2 = affine_map<(d0) -> (d0)>
#map3 = affine_map<() -> (0)>
#map4 = affine_map<() -> (10)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> (), sym_name = "test2"}> ({
  ^bb0(%arg0: index, %arg1: index):
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<100x100xf32>
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<100x100xf32, 2>
    %2 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1xi32>
    %3 = "arith.constant"() <{value = 0 : index}> : () -> index
    %4 = "arith.constant"() <{value = 64 : index}> : () -> index
    "affine.for"() <{lowerBoundMap = #map3, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map4}> ({
    ^bb0(%arg2: index):
      "affine.for"() <{lowerBoundMap = #map3, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map4}> ({
      ^bb0(%arg3: index):
        "affine.dma_start"(%0, %arg2, %arg0, %arg3, %1, %arg2, %arg3, %arg1, %2, %3, %4) <{dst_map = #map, src_map = #map1, tag_map = #map2}> : (memref<100x100xf32>, index, index, index, memref<100x100xf32, 2>, index, index, index, memref<1xi32>, index, index) -> ()
        "affine.dma_wait"(%2, %3, %4) <{tag_map = #map2}> : (memref<1xi32>, index, index) -> ()
        "affine.yield"() : () -> ()
      }) : () -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify dma_wait_cover_0 {
            input: r#"#map = affine_map<(d0) -> (d0, d0)>
#map1 = affine_map<(d0) -> (d0)>
#map2 = affine_map<() -> (0)>
#map3 = affine_map<() -> (1)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> (), sym_name = "same_memref_source_and_tag"}> ({
  ^bb0(%arg0: index, %arg1: index):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1xf32>
    %2 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<100x100xf32, 2>
    "affine.for"() <{lowerBoundMap = #map2, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map3}> ({
    ^bb0(%arg2: index):
      "affine.dma_start"(%1, %arg0, %2, %arg0, %1, %0, %0) <{dst_map = #map, src_map = #map1, tag_map = #map1}> : (memref<1xf32>, index, memref<100x100xf32, 2>, index, memref<1xf32>, index, index) -> ()
      "affine.dma_wait"() <{tag_map = #map1}> : () -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"PLEASE submit a bug report to https://github.com/llvm/llvm-project/issues/ and include the crash backtrace and instructions to reproduce the bug.
Stack dump:
0.	Program arguments: /Users/jw238/llvm-project/build-mlir/bin/mlir-opt -
Stack dump without symbol names (ensure you have llvm-symbolizer in your PATH or set the environment var `LLVM_SYMBOLIZER_PATH` to point to it):
0  mlir-opt                 0x0000000104351d74 llvm::sys::PrintStackTrace(llvm::raw_ostream&, int) + 56
1  mlir-opt                 0x000000010434f3f4 llvm::sys::RunSignalHandlers() + 172
2  mlir-opt                 0x0000000104352850 SignalHandler(int, __siginfo*, void*) + 328
3  libsystem_platform.dylib 0x0000000189769744 _sigtramp + 56
4  mlir-opt                 0x0000000107130260 mlir::RegisteredOperationName::Model<mlir::affine::AffineDmaWaitOp>::verifyInvariants(mlir::Operation*) + 108
5  mlir-opt                 0x0000000107130260 mlir::RegisteredOperationName::Model<mlir::affine::AffineDmaWaitOp>::verifyInvariants(mlir::Operation*) + 108
6  mlir-opt                 0x0000000108ea79c4 (anonymous namespace)::OperationVerifier::verifyOpAndDominance(mlir::Operation&) + 2864
7  mlir-opt                 0x0000000108ea7bb4 (anonymous namespace)::OperationVerifier::verifyOpAndDominance(mlir::Operation&) + 3360
8  mlir-opt                 0x0000000108ea7bb4 (anonymous namespace)::OperationVerifier::verifyOpAndDominance(mlir::Operation&) + 3360
9  mlir-opt                 0x0000000108ea6e80 mlir::verify(mlir::Operation*, bool) + 68
10 mlir-opt                 0x0000000108dba518 mlir::parseAsmSourceFile(llvm::SourceMgr const&, mlir::Block*, mlir::ParserConfig const&, mlir::AsmParserState*, mlir::AsmParserCodeCompleteContext*) + 3116
11 mlir-opt                 0x0000000108d8eef0 mlir::parseSourceFile(std::__1::shared_ptr<llvm::SourceMgr> const&, mlir::Block*, mlir::ParserConfig const&, mlir::LocationAttr*) + 272
12 mlir-opt                 0x00000001043b02e8 mlir::parseSourceFileForTool(std::__1::shared_ptr<llvm::SourceMgr> const&, mlir::ParserConfig const&, bool) + 100
13 mlir-opt                 0x00000001043af75c performActions(llvm::raw_ostream&, std::__1::shared_ptr<llvm::SourceMgr> const&, mlir::MLIRContext*, mlir::MlirOptMainConfig const&) + 400
14 mlir-opt                 0x00000001043af538 llvm::LogicalResult llvm::function_ref<llvm::LogicalResult (std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&)>::callback_fn<mlir::MlirOptMain(llvm::raw_ostream&, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, mlir::DialectRegistry&, mlir::MlirOptMainConfig const&)::$_0>(long, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&) + 712
15 mlir-opt                 0x0000000108eb4d44 mlir::splitAndProcessBuffer(std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::function_ref<llvm::LogicalResult (std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&)>, llvm::raw_ostream&, llvm::StringRef, llvm::StringRef) + 268
16 mlir-opt                 0x00000001043a8ae4 mlir::MlirOptMain(llvm::raw_ostream&, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, mlir::DialectRegistry&, mlir::MlirOptMainConfig const&) + 456
17 mlir-opt                 0x00000001043a8fc4 mlir::MlirOptMain(int, char**, llvm::StringRef, llvm::StringRef, mlir::DialectRegistry&) + 388
18 mlir-opt                 0x00000001043a9234 mlir::MlirOptMain(int, char**, llvm::StringRef, mlir::DialectRegistry&) + 212
19 mlir-opt                 0x000000010405d970 main + 160
20 dyld                     0x00000001893944e4 start + 6992"#,
        }
    }
}
