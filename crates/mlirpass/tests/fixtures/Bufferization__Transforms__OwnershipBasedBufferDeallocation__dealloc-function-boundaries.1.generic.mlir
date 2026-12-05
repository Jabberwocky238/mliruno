// -----
// -----
// -----
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>) -> (memref<f32>, i1), sym_name = "private_callee", sym_visibility = "private"}> ({
  ^bb0(%arg0: memref<f32>):
    %5 = "arith.constant"() <{value = true}> : () -> i1
    %6 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<f32>
    "func.return"(%6, %5) : (memref<f32>, i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "caller"}> ({
    %0 = "arith.constant"() <{value = true}> : () -> i1
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<f32>
    %2:2 = "func.call"(%1) <{callee = @private_callee}> : (memref<f32>) -> (memref<f32>, i1)
    %3 = "memref.load"(%2#0) : (memref<f32>) -> f32
    %4:2 = "memref.extract_strided_metadata"(%2#0) : (memref<f32>) -> (memref<f32>, index)
    "bufferization.dealloc"(%1, %4#0, %0, %2#1) <{operandSegmentSizes = array<i32: 2, 2, 0>}> : (memref<f32>, memref<f32>, i1, i1) -> ()
    "func.return"(%3) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

