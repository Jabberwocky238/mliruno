module {
  func.func @warp(%arg0: index, %arg1: memref<1024xf32>, %arg2: memref<1024xf32>, %arg3: memref<1024xf32>, %arg4: index) {
    gpu.warp_execute_on_lane_0(%arg0)[32] {
      %subview = memref.subview %arg1[%arg4] [128] [1] : memref<1024xf32> to memref<128xf32, strided<[1], offset: ?>>
      %subview_0 = memref.subview %arg2[%arg4] [128] [1] : memref<1024xf32> to memref<128xf32, strided<[1], offset: ?>>
      %subview_1 = memref.subview %arg3[%arg4] [128] [1] : memref<1024xf32> to memref<128xf32, strided<[1], offset: ?>>
      %c0 = arith.constant 0 : index
      %c32 = arith.constant 32 : index
      %cst = arith.constant 0.000000e+00 : f32
      %0 = vector.transfer_read %subview[%c0], %cst : memref<128xf32, strided<[1], offset: ?>>, vector<32xf32>
      %1 = vector.transfer_read %subview[%c32], %cst : memref<128xf32, strided<[1], offset: ?>>, vector<32xf32>
      %2 = vector.transfer_read %subview_0[%c0], %cst : memref<128xf32, strided<[1], offset: ?>>, vector<64xf32>
      %3 = vector.transfer_read %subview_0[%c32], %cst : memref<128xf32, strided<[1], offset: ?>>, vector<64xf32>
      %4 = arith.addf %0, %1 : vector<32xf32>
      %5 = arith.addf %2, %3 : vector<64xf32>
      vector.transfer_write %4, %subview_1[%c0] : vector<32xf32>, memref<128xf32, strided<[1], offset: ?>>
      vector.transfer_write %5, %subview_1[%c32] : vector<64xf32>, memref<128xf32, strided<[1], offset: ?>>
    }
    return
  }
}

// -----
module {
  func.func @warp_propagate_operand(%arg0: index, %arg1: vector<4xf32>) -> vector<4xf32> {
    %0 = gpu.warp_execute_on_lane_0(%arg0)[32] args(%arg1 : vector<4xf32>) -> (vector<4xf32>) {
    ^bb0(%arg2: vector<128xf32>):
      gpu.yield %arg2 : vector<128xf32>
    }
    return %0 : vector<4xf32>
  }
}

// -----
module {
  func.func @warp_propagate_cast(%arg0: index, %arg1: i32) -> f32 {
    %0 = gpu.warp_execute_on_lane_0(%arg0)[32] -> (f32) {
      %1 = arith.sitofp %arg1 : i32 to f32
      gpu.yield %1 : f32
    }
    return %0 : f32
  }
}

// -----
#map = affine_map<()[s0] -> (s0 * 2)>
module {
  func.func @warp_propagate_read(%arg0: index, %arg1: memref<1024xf32>, %arg2: memref<1024xf32>) {
    %c0 = arith.constant 0 : index
    %c0_0 = arith.constant 0 : index
    %cst = arith.constant 0.000000e+00 : f32
    %0:2 = gpu.warp_execute_on_lane_0(%arg0)[32] -> (vector<1xf32>, vector<2xf32>) {
      %2 = vector.transfer_read %arg1[%c0], %cst : memref<1024xf32>, vector<32xf32>
      %3 = vector.transfer_read %arg1[%c0_0], %cst : memref<1024xf32>, vector<64xf32>
      gpu.yield %2, %3 : vector<32xf32>, vector<64xf32>
    }
    %1 = affine.apply #map()[%arg0]
    vector.transfer_write %0#0, %arg2[%arg0] : vector<1xf32>, memref<1024xf32>
    vector.transfer_write %0#1, %arg2[%1] : vector<2xf32>, memref<1024xf32>
    return
  }
}

// -----
module {
  func.func @vector_reduction(%arg0: index, %arg1: memref<4x2x32xf32>, %arg2: memref<f32>) {
    %c0 = arith.constant 0 : index
    %cst = arith.constant 0.000000e+00 : f32
    gpu.warp_execute_on_lane_0(%arg0)[32] {
      %0 = vector.transfer_read %arg1[%c0, %c0, %c0], %cst {in_bounds = [true]} : memref<4x2x32xf32>, vector<32xf32>
      %1 = vector.transfer_read %arg2[], %cst : memref<f32>, vector<f32>
      %2 = vector.extract %1[] : f32 from vector<f32>
      %3 = vector.reduction <add>, %0 : vector<32xf32> into f32
      %4 = arith.addf %3, %2 : f32
      %5 = vector.broadcast %4 : f32 to vector<f32>
      vector.transfer_write %5, %arg2[] : vector<f32>, memref<f32>
    }
    return
  }
}

// -----
module {
  func.func @warp_constant(%arg0: index) -> vector<1xf32> {
    %0 = gpu.warp_execute_on_lane_0(%arg0)[32] -> (vector<1xf32>) {
      %cst = arith.constant dense<2.000000e+00> : vector<32xf32>
      gpu.yield %cst : vector<32xf32>
    }
    return %0 : vector<1xf32>
  }
}

// -----
module {
  func.func @lane_dependent_warp_propagate_read(%arg0: index, %arg1: memref<1x1024xf32>, %arg2: memref<1x1024xf32>) {
    %c0 = arith.constant 0 : index
    %cst = arith.constant 0.000000e+00 : f32
    %0 = gpu.warp_execute_on_lane_0(%arg0)[32] -> (vector<1x1xf32>) {
      %1 = vector.transfer_read %arg1[%c0, %c0], %cst : memref<1x1024xf32>, vector<1x32xf32>
      gpu.yield %1 : vector<1x32xf32>
    }
    vector.transfer_write %0, %arg2[%c0, %arg0] : vector<1x1xf32>, memref<1x1024xf32>
    return
  }
}

// -----
module {
  func.func @warp_propagate_read_3d(%arg0: index, %arg1: memref<32x4x32xf32>) -> vector<1x1x4xf32> {
    %c0 = arith.constant 0 : index
    %cst = arith.constant 0.000000e+00 : f32
    %0 = gpu.warp_execute_on_lane_0(%arg0)[1024] -> (vector<1x1x4xf32>) {
      %1 = vector.transfer_read %arg1[%c0, %c0, %c0], %cst : memref<32x4x32xf32>, vector<32x4x32xf32>
      gpu.yield %1 : vector<32x4x32xf32>
    }
    return %0 : vector<1x1x4xf32>
  }
}

// -----
#map = affine_map<(d0, d1) -> (d0, 0)>
module {
  func.func @warp_propagate_read_broadcast(%arg0: index, %arg1: memref<32x1xf32>) -> vector<1x4xf32> {
    %c0 = arith.constant 0 : index
    %cst = arith.constant 0.000000e+00 : f32
    %0 = gpu.warp_execute_on_lane_0(%arg0)[512] -> (vector<1x4xf32>) {
      %1 = vector.transfer_read %arg1[%c0, %c0], %cst {in_bounds = [true, true], permutation_map = #map} : memref<32x1xf32>, vector<32x64xf32>
      gpu.yield %1 : vector<32x64xf32>
    }
    return %0 : vector<1x4xf32>
  }
}

// -----
module {
  func.func @transfer_read_prop_operands(%arg0: vector<1x2xindex>, %arg1: memref<1x4x2xi32>, %arg2: memref<1x4x1024xf32>) -> vector<2xf32> {
    %thread_id_x = gpu.thread_id x
    %c0 = arith.constant 0 : index
    %c0_0 = arith.constant 0 : index
    %cst = arith.constant dense<0> : vector<1x64xi32>
    %cst_1 = arith.constant dense<true> : vector<1x64xi1>
    %cst_2 = arith.constant dense<3> : vector<64xindex>
    %cst_3 = arith.constant dense<0> : vector<64xindex>
    %cst_4 = arith.constant 0.000000e+00 : f32
    %0 = gpu.warp_execute_on_lane_0(%thread_id_x)[32] args(%arg0 : vector<1x2xindex>) -> (vector<2xf32>) {
    ^bb0(%arg3: vector<1x64xindex>):
      %1 = vector.gather %arg1[%c0_0, %c0_0, %c0_0] [%arg3], %cst_1, %cst : memref<1x4x2xi32>, vector<1x64xindex>, vector<1x64xi1>, vector<1x64xi32> into vector<1x64xi32>
      %2 = vector.extract %1[0] : vector<64xi32> from vector<1x64xi32>
      %3 = arith.index_cast %2 : vector<64xi32> to vector<64xindex>
      %4 = vector.extract %3[%c0] : index from vector<64xindex>
      %5 = vector.transfer_read %arg2[%c0_0, %4, %c0_0], %cst_4 {in_bounds = [true]} : memref<1x4x1024xf32>, vector<64xf32>
      gpu.yield %5 : vector<64xf32>
    }
    return %0 : vector<2xf32>
  }
}

// -----
module {
  func.func @warp_propagate_shape_cast(%arg0: index, %arg1: memref<32x4x32xf32>) -> vector<4xf32> {
    %c0 = arith.constant 0 : index
    %cst = arith.constant 0.000000e+00 : f32
    %0 = gpu.warp_execute_on_lane_0(%arg0)[1024] -> (vector<4xf32>) {
      %1 = vector.transfer_read %arg1[%c0, %c0, %c0], %cst : memref<32x4x32xf32>, vector<32x4x32xf32>
      %2 = vector.shape_cast %1 : vector<32x4x32xf32> to vector<4096xf32>
      gpu.yield %2 : vector<4096xf32>
    }
    return %0 : vector<4xf32>
  }
}

// -----
module {
  func.func @warp_propagate_shape_cast_rank_extending(%arg0: index, %arg1: memref<4096xf32>) -> vector<1x1x4xf32> {
    %c0 = arith.constant 0 : index
    %cst = arith.constant 0.000000e+00 : f32
    %0 = gpu.warp_execute_on_lane_0(%arg0)[1024] -> (vector<1x1x4xf32>) {
      %1 = vector.transfer_read %arg1[%c0], %cst : memref<4096xf32>, vector<4096xf32>
      %2 = vector.shape_cast %1 : vector<4096xf32> to vector<32x4x32xf32>
      gpu.yield %2 : vector<32x4x32xf32>
    }
    return %0 : vector<1x1x4xf32>
  }
}

// -----
module {
  func.func @warp_propagate_shape_cast_rank_extending_flat(%arg0: index, %arg1: memref<128xf32>) -> vector<1x2x4xf32> {
    %c0 = arith.constant 0 : index
    %cst = arith.constant 0.000000e+00 : f32
    %0 = gpu.warp_execute_on_lane_0(%arg0)[16] -> (vector<1x2x4xf32>) {
      %1 = vector.transfer_read %arg1[%c0], %cst : memref<128xf32>, vector<128xf32>
      %2 = vector.shape_cast %1 : vector<128xf32> to vector<4x4x8xf32>
      gpu.yield %2 : vector<4x4x8xf32>
    }
    return %0 : vector<1x2x4xf32>
  }
}

// -----
module {
  func.func @warp_do_not_propagate_shape_cast_rank_extending_ambiguous(%arg0: index, %arg1: memref<32x4xf32>) -> vector<2x4x8xf32> {
    %c0 = arith.constant 0 : index
    %cst = arith.constant 0.000000e+00 : f32
    %0 = gpu.warp_execute_on_lane_0(%arg0)[2] -> (vector<2x4x8xf32>) {
      %1 = vector.transfer_read %arg1[%c0, %c0], %cst : memref<32x4xf32>, vector<32x4xf32>
      %2 = vector.shape_cast %1 : vector<32x4xf32> to vector<4x4x8xf32>
      gpu.yield %2 : vector<4x4x8xf32>
    }
    return %0 : vector<2x4x8xf32>
  }
}

// -----
module {
  func.func @warp_propagate_uniform_transfer_read(%arg0: index, %arg1: memref<4096xf32>, %arg2: index) -> vector<1xf32> {
    %cst = arith.constant 0.000000e+00 : f32
    %0 = gpu.warp_execute_on_lane_0(%arg0)[64] -> (vector<1xf32>) {
      %1 = vector.transfer_read %arg1[%arg2], %cst {in_bounds = [true]} : memref<4096xf32>, vector<1xf32>
      gpu.yield %1 : vector<1xf32>
    }
    return %0 : vector<1xf32>
  }
}

// -----
module {
  func.func @warp_propagate_dead_user_multi_read(%arg0: index, %arg1: memref<4096xf32>, %arg2: index, %arg3: index) -> vector<1xf32> {
    %cst = arith.constant 0.000000e+00 : f32
    %0 = gpu.warp_execute_on_lane_0(%arg0)[64] -> (vector<1xf32>) {
      %1 = vector.transfer_read %arg1[%arg2], %cst {in_bounds = [true]} : memref<4096xf32>, vector<64xf32>
      %2 = vector.transfer_read %arg1[%arg3], %cst {in_bounds = [true]} : memref<4096xf32>, vector<64xf32>
      %3 = arith.maximumf %1, %2 : vector<64xf32>
      gpu.yield %3 : vector<64xf32>
    }
    return %0 : vector<1xf32>
  }
}

// -----
module {
  func.func @warp_propagate_masked_transfer_read_shared_mask(%arg0: index, %arg1: memref<4096x4096xf32>, %arg2: index, %arg3: index, %arg4: index) -> (vector<2xf32>, vector<2xf32>) {
    %cst = arith.constant 0.000000e+00 : f32
    %c0 = arith.constant 0 : index
    %0:2 = gpu.warp_execute_on_lane_0(%arg0)[64] -> (vector<2xf32>, vector<2xf32>) {
      %1 = vector.create_mask %arg4 : vector<128xi1>
      %2 = vector.transfer_read %arg1[%c0, %arg2], %cst, %1 {in_bounds = [true]} : memref<4096x4096xf32>, vector<128xf32>
      %3 = vector.transfer_read %arg1[%c0, %arg3], %cst, %1 {in_bounds = [true]} : memref<4096x4096xf32>, vector<128xf32>
      gpu.yield %2, %3 : vector<128xf32>, vector<128xf32>
    }
    return %0#0, %0#1 : vector<2xf32>, vector<2xf32>
  }
}

// -----
module {
  func.func @warp_propagate_unconnected_read_write(%arg0: index, %arg1: memref<128xf32>, %arg2: f32) -> (vector<2xf32>, vector<4xf32>) {
    %cst = arith.constant 0.000000e+00 : f32
    %c0 = arith.constant 0 : index
    %0:2 = gpu.warp_execute_on_lane_0(%arg0)[32] -> (vector<2xf32>, vector<4xf32>) {
      %cst_0 = arith.constant dense<2.000000e+00> : vector<128xf32>
      %1 = vector.transfer_read %arg1[%c0], %cst {in_bounds = [true]} : memref<128xf32>, vector<128xf32>
      vector.transfer_write %cst_0, %arg1[%c0] : vector<128xf32>, memref<128xf32>
      %2 = vector.broadcast %arg2 : f32 to vector<64xf32>
      gpu.yield %2, %1 : vector<64xf32>, vector<128xf32>
    }
    return %0#0, %0#1 : vector<2xf32>, vector<4xf32>
  }
}

// -----
module {
  func.func @warp_propagate_constant_mask(%arg0: index) -> vector<1xi1> {
    %0 = gpu.warp_execute_on_lane_0(%arg0)[32] -> (vector<1xi1>) {
      %1 = vector.constant_mask [1] : vector<32xi1>
      gpu.yield %1 : vector<32xi1>
    }
    return %0 : vector<1xi1>
  }
}

// -----
module {
  func.func @warp_propagate_create_mask(%arg0: index, %arg1: index) -> vector<1xi1> {
    %0 = gpu.warp_execute_on_lane_0(%arg0)[32] -> (vector<1xi1>) {
      %1 = vector.create_mask %arg1 : vector<32xi1>
      gpu.yield %1 : vector<32xi1>
    }
    return %0 : vector<1xi1>
  }
}

// -----
module {
  func.func @warp_propagate_multi_dim_create_mask(%arg0: index, %arg1: index, %arg2: index, %arg3: index) -> vector<1x2x4xi1> {
    %0 = gpu.warp_execute_on_lane_0(%arg0)[32] -> (vector<1x2x4xi1>) {
      %1 = vector.create_mask %arg1, %arg2, %arg3 : vector<16x4x4xi1>
      gpu.yield %1 : vector<16x4x4xi1>
    }
    return %0 : vector<1x2x4xi1>
  }
}

// -----
module {
  func.func @warp_propagate_multi_dim_constant_mask(%arg0: index) -> vector<1x2x4xi1> {
    %0 = gpu.warp_execute_on_lane_0(%arg0)[32] -> (vector<1x2x4xi1>) {
      %1 = vector.constant_mask [1, 1, 2] : vector<16x4x4xi1>
      gpu.yield %1 : vector<16x4x4xi1>
    }
    return %0 : vector<1x2x4xi1>
  }
}

// -----
module {
  func.func @warp_step_distribute(%arg0: memref<128xindex>) {
    %0 = gpu.lane_id
    %1 = gpu.warp_execute_on_lane_0(%0)[32] -> (vector<1xindex>) {
      %2 = vector.step : vector<32xindex>
      gpu.yield %2 : vector<32xindex>
    }
    vector.transfer_write %1, %arg0[%0] : vector<1xindex>, memref<128xindex>
    return
  }
}

// -----
module {
  func.func @negative_warp_step_more_than_warp_size(%arg0: index, %arg1: memref<128xindex>) {
    %0 = gpu.warp_execute_on_lane_0(%arg0)[32] -> (vector<2xindex>) {
      %1 = vector.step : vector<64xindex>
      gpu.yield %1 : vector<64xindex>
    }
    vector.transfer_write %0, %arg1[%arg0] : vector<2xindex>, memref<128xindex>
    return
  }
}

// -----
module {
  func.func @warp_scf_if_no_yield_distribute(%arg0: memref<128xindex>, %arg1: i1) {
    %0 = gpu.lane_id
    %c0 = arith.constant 0 : index
    gpu.warp_execute_on_lane_0(%0)[32] {
      %1 = vector.step : vector<32xindex>
      scf.if %arg1 {
        vector.store %1, %arg0[%c0] : memref<128xindex>, vector<32xindex>
      }
    }
    return
  }
}

