"builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module_cluster_size"}> ({
    "gpu.func"() <{function_type = () -> (), kernel, known_cluster_size = array<i32: 8, 2, 4>}> ({
      "gpu.return"() : () -> ()
    }) {sym_name = "kernel_with_cluster_size"} : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module_cluster_block_ops"}> ({
    "gpu.func"() <{function_type = (!llvm.ptr) -> (), kernel, known_cluster_size = array<i32: 8, 4, 2>}> ({
    ^bb0(%arg0: !llvm.ptr):
      %0 = "gpu.cluster_block_id"() <{dimension = #gpu<dim x>}> : () -> index
      %1 = "gpu.cluster_block_id"() <{dimension = #gpu<dim y>}> : () -> index
      %2 = "gpu.cluster_block_id"() <{dimension = #gpu<dim z>}> : () -> index
      %3 = "gpu.cluster_dim_blocks"() <{dimension = #gpu<dim x>}> : () -> index
      %4 = "gpu.cluster_dim_blocks"() <{dimension = #gpu<dim y>}> : () -> index
      %5 = "gpu.cluster_dim_blocks"() <{dimension = #gpu<dim z>}> : () -> index
      %6 = "arith.addi"(%0, %1) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %7 = "arith.addi"(%6, %2) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %8 = "arith.addi"(%7, %3) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %9 = "arith.addi"(%8, %4) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %10 = "arith.addi"(%9, %5) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %11 = "arith.index_cast"(%10) : (index) -> i64
      "llvm.store"(%11, %arg0) <{ordering = 0 : i64}> : (i64, !llvm.ptr) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "kernel_with_cluster_size"} : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = (i1) -> (i32, i64)}> ({
    ^bb0(%arg0: i1):
      %0 = "gpu.ballot"(%arg0) : (i1) -> i32
      %1 = "gpu.ballot"(%arg0) : (i1) -> i64
      "gpu.return"(%0, %1) : (i32, i64) -> ()
    }) {sym_name = "gpu_ballot"} : () -> ()
  }) : () -> ()
}) {gpu.container_module} : () -> ()
