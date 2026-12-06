"builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>) -> memref<f32>, sym_name = "f", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = (memref<f32>) -> memref<f32>, sym_name = "g"}> ({
  ^bb0(%arg0: memref<f32>):
    %0 = "func.call"(%arg0) <{callee = @f}> : (memref<f32>) -> memref<f32>
    "func.return"(%0) : (memref<f32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>, (memref<?xf32>) -> memref<?xf32>) -> (), sym_name = "func_call_indirect"}> ({
  ^bb0(%arg0: memref<?xf32>, %arg1: (memref<?xf32>) -> memref<?xf32>):
    %0 = "func.call_indirect"(%arg1, %arg0) : ((memref<?xf32>) -> memref<?xf32>, memref<?xf32>) -> memref<?xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
