"builtin.module"() ({
  "func.func"() <{function_type = (memref<f64, 1>, memref<4xi32, 3>) -> (memref<f64, 1>, memref<4xi32, 3>), sym_name = "function_io"}> ({
  ^bb0(%arg0: memref<f64, 1>, %arg1: memref<4xi32, 3>):
    "func.return"(%arg0, %arg1) : (memref<f64, 1>, memref<4xi32, 3>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "gpu.module"() <{sym_name = "kernel"}> ({
    "gpu.func"() <{function_type = (memref<8xi32>) -> (), kernel}> ({
    ^bb0(%arg0: memref<8xi32>):
      "gpu.return"() : () -> ()
    }) {sym_name = "function_io"} : () -> ()
  }) : () -> ()
}) : () -> ()
