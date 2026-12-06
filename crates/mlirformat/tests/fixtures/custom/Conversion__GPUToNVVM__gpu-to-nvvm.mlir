module {
  gpu.module @test_module_cluster_size {
    gpu.func @kernel_with_cluster_size() kernel attributes {known_cluster_size = array<i32: 8, 2, 4>} {
      gpu.return
    }
  }
}

// -----
module {
  gpu.module @test_module_cluster_block_ops {
    gpu.func @kernel_with_cluster_size(%arg0: !llvm.ptr) kernel attributes {known_cluster_size = array<i32: 8, 4, 2>} {
      %cluster_block_id_x = gpu.cluster_block_id x
      %cluster_block_id_y = gpu.cluster_block_id y
      %cluster_block_id_z = gpu.cluster_block_id z
      %cluster_dim_blocks_x = gpu.cluster_dim_blocks x
      %cluster_dim_blocks_y = gpu.cluster_dim_blocks y
      %cluster_dim_blocks_z = gpu.cluster_dim_blocks z
      %0 = arith.addi %cluster_block_id_x, %cluster_block_id_y : index
      %1 = arith.addi %0, %cluster_block_id_z : index
      %2 = arith.addi %1, %cluster_dim_blocks_x : index
      %3 = arith.addi %2, %cluster_dim_blocks_y : index
      %4 = arith.addi %3, %cluster_dim_blocks_z : index
      %5 = arith.index_cast %4 : index to i64
      llvm.store %5, %arg0 : i64, !llvm.ptr
      gpu.return
    }
  }
}

// -----
module attributes {gpu.container_module} {
  gpu.module @kernels {
    gpu.func @gpu_ballot(%arg0: i1) -> (i32, i64) {
      %0 = gpu.ballot %arg0 : i32
      %1 = gpu.ballot %arg0 : i64
      gpu.return %0, %1 : i32, i64
    }
  }
}

