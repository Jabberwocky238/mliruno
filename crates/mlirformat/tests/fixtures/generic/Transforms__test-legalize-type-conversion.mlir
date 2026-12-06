"builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "unsupported_func_op_interface", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "gpu.module"() <{sym_name = "cuda_events"}> ({
    "gpu.func"() <{function_type = (memref<?xi32>, i32) -> (), kernel, workgroup_attributions = 1 : i64}> ({
    ^bb0(%arg0: memref<?xi32>, %arg1: i32, %arg2: memref<512xi32>):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "memref.load"(%arg0, %0) : (memref<?xi32>, index) -> i32
      "memref.store"(%1, %arg0, %0) : (i32, memref<?xi32>, index) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "func_with_workgroup_args"} : () -> ()
  }) : () -> ()
}) : () -> ()
