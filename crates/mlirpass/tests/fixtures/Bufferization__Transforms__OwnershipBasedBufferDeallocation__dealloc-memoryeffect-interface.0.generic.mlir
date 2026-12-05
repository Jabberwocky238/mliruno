// UNSUPPORTED: mlir-opt reads it with its test dialect only
// -----
// UNSUPPORTED: mlir-opt reads it with its test dialect only
// -----
// UNSUPPORTED: mlir-opt reads it with its test dialect only
// -----
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "alloca_ownership_indicator_is_false"}> ({
    %0 = "arith.constant"() <{value = false}> : () -> i1
    %1 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xf32>
    "cf.br"(%1, %0)[^bb1] : (memref<2xf32>, i1) -> ()
  ^bb1(%2: memref<2xf32>, %3: i1):  // pred: ^bb0
    %4:4 = "memref.extract_strided_metadata"(%2) : (memref<2xf32>) -> (memref<f32>, index, index, index)
    "bufferization.dealloc"(%4#0, %3) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (memref<f32>, i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

// -----
"builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?xf64>, memref<?x?xf64>) -> memref<?x?xf64>, sym_name = "dealloc_existing_clones"}> ({
  ^bb0(%arg0: memref<?x?xf64>, %arg1: memref<?x?xf64>):
    %0 = "arith.constant"() <{value = true}> : () -> i1
    %1 = "bufferization.clone"(%arg0) : (memref<?x?xf64>) -> memref<?x?xf64>
    %2 = "bufferization.clone"(%arg1) : (memref<?x?xf64>) -> memref<?x?xf64>
    "bufferization.dealloc"(%2, %0) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (memref<?x?xf64>, i1) -> ()
    "func.return"(%1) : (memref<?x?xf64>) -> ()
  }) : () -> ()
}) : () -> ()

// -----
"builtin.module"() ({
  "memref.global"() <{constant, initial_value = dense<[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00]> : tensor<4xf32>, sym_name = "__constant_4xf32", sym_visibility = "private", type = memref<4xf32>}> : () -> ()
  "func.func"() <{function_type = () -> memref<4xf32>, sym_name = "op_without_aliasing_and_allocation"}> ({
    %0 = "arith.constant"() <{value = false}> : () -> i1
    %1 = "memref.get_global"() <{name = @__constant_4xf32}> : () -> memref<4xf32>
    %2 = "scf.if"(%0) ({
      "scf.yield"(%1) : (memref<4xf32>) -> ()
    }, {
      %3 = "bufferization.clone"(%1) : (memref<4xf32>) -> memref<4xf32>
      "scf.yield"(%3) : (memref<4xf32>) -> ()
    }) : (i1) -> memref<4xf32>
    "func.return"(%2) : (memref<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i1, f32, index) -> f32, sym_name = "manual_deallocation"}> ({
  ^bb0(%arg0: i1, %arg1: f32, %arg2: index):
    %0 = "arith.constant"() <{value = true}> : () -> i1
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> {bufferization.manual_deallocation} : () -> memref<5xf32>
    "linalg.fill"(%arg1, %1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg5: f32, %arg6: f32):
      "linalg.yield"(%arg5) : (f32) -> ()
    }) : (f32, memref<5xf32>) -> ()
    %2 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<5xf32>
    "linalg.fill"(%arg1, %2) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg3: f32, %arg4: f32):
      "linalg.yield"(%arg3) : (f32) -> ()
    }) : (f32, memref<5xf32>) -> ()
    %3 = "arith.select"(%arg0, %1, %2) : (i1, memref<5xf32>, memref<5xf32>) -> memref<5xf32>
    %4 = "memref.load"(%3, %arg2) : (memref<5xf32>, index) -> f32
    "cf.assert"(%0) <{msg = "expected that the block does not have ownership"}> : (i1) -> ()
    "memref.dealloc"(%1) {bufferization.manual_deallocation} : (memref<5xf32>) -> ()
    "bufferization.dealloc"(%2, %0) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (memref<5xf32>, i1) -> ()
    "func.return"(%4) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

// -----
// UNSUPPORTED: mlir-opt reads it with its test dialect only
