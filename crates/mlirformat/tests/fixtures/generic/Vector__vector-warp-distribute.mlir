#map = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, memref<1024xf32>, memref<1024xf32>, memref<1024xf32>, index) -> (), sym_name = "warp"}> ({
  ^bb0(%arg0: index, %arg1: memref<1024xf32>, %arg2: memref<1024xf32>, %arg3: memref<1024xf32>, %arg4: index):
    "gpu.warp_execute_on_lane_0"(%arg0) <{warp_size = 32 : i64}> ({
      %0 = "memref.subview"(%arg1, %arg4) <{operandSegmentSizes = array<i32: 1, 1, 0, 0>, static_offsets = array<i64: -9223372036854775808>, static_sizes = array<i64: 128>, static_strides = array<i64: 1>}> : (memref<1024xf32>, index) -> memref<128xf32, strided<[1], offset: ?>>
      %1 = "memref.subview"(%arg2, %arg4) <{operandSegmentSizes = array<i32: 1, 1, 0, 0>, static_offsets = array<i64: -9223372036854775808>, static_sizes = array<i64: 128>, static_strides = array<i64: 1>}> : (memref<1024xf32>, index) -> memref<128xf32, strided<[1], offset: ?>>
      %2 = "memref.subview"(%arg3, %arg4) <{operandSegmentSizes = array<i32: 1, 1, 0, 0>, static_offsets = array<i64: -9223372036854775808>, static_sizes = array<i64: 128>, static_strides = array<i64: 1>}> : (memref<1024xf32>, index) -> memref<128xf32, strided<[1], offset: ?>>
      %3 = "arith.constant"() <{value = 0 : index}> : () -> index
      %4 = "arith.constant"() <{value = 32 : index}> : () -> index
      %5 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
      %6 = "vector.transfer_read"(%0, %3, %5) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<128xf32, strided<[1], offset: ?>>, index, f32) -> vector<32xf32>
      %7 = "vector.transfer_read"(%0, %4, %5) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<128xf32, strided<[1], offset: ?>>, index, f32) -> vector<32xf32>
      %8 = "vector.transfer_read"(%1, %3, %5) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<128xf32, strided<[1], offset: ?>>, index, f32) -> vector<64xf32>
      %9 = "vector.transfer_read"(%1, %4, %5) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<128xf32, strided<[1], offset: ?>>, index, f32) -> vector<64xf32>
      %10 = "arith.addf"(%6, %7) <{fastmath = #arith.fastmath<none>}> : (vector<32xf32>, vector<32xf32>) -> vector<32xf32>
      %11 = "arith.addf"(%8, %9) <{fastmath = #arith.fastmath<none>}> : (vector<64xf32>, vector<64xf32>) -> vector<64xf32>
      "vector.transfer_write"(%10, %2, %3) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (vector<32xf32>, memref<128xf32, strided<[1], offset: ?>>, index) -> ()
      "vector.transfer_write"(%11, %2, %4) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (vector<64xf32>, memref<128xf32, strided<[1], offset: ?>>, index) -> ()
      "gpu.yield"() : () -> ()
    }) : (index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index, vector<4xf32>) -> vector<4xf32>, sym_name = "warp_propagate_operand"}> ({
  ^bb0(%arg0: index, %arg1: vector<4xf32>):
    %0 = "gpu.warp_execute_on_lane_0"(%arg0, %arg1) <{warp_size = 32 : i64}> ({
    ^bb0(%arg2: vector<128xf32>):
      "gpu.yield"(%arg2) : (vector<128xf32>) -> ()
    }) : (index, vector<4xf32>) -> vector<4xf32>
    "func.return"(%0) : (vector<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index, i32) -> f32, sym_name = "warp_propagate_cast"}> ({
  ^bb0(%arg0: index, %arg1: i32):
    %0 = "gpu.warp_execute_on_lane_0"(%arg0) <{warp_size = 32 : i64}> ({
      %1 = "arith.sitofp"(%arg1) : (i32) -> f32
      "gpu.yield"(%1) : (f32) -> ()
    }) : (index) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
#map = affine_map<(d0) -> (d0)>
#map1 = affine_map<()[s0] -> (s0 * 2)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, memref<1024xf32>, memref<1024xf32>) -> (), sym_name = "warp_propagate_read"}> ({
  ^bb0(%arg0: index, %arg1: memref<1024xf32>, %arg2: memref<1024xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %3:2 = "gpu.warp_execute_on_lane_0"(%arg0) <{warp_size = 32 : i64}> ({
      %5 = "vector.transfer_read"(%arg1, %0, %2) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<1024xf32>, index, f32) -> vector<32xf32>
      %6 = "vector.transfer_read"(%arg1, %1, %2) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<1024xf32>, index, f32) -> vector<64xf32>
      "gpu.yield"(%5, %6) : (vector<32xf32>, vector<64xf32>) -> ()
    }) : (index) -> (vector<1xf32>, vector<2xf32>)
    %4 = "affine.apply"(%arg0) <{map = #map1}> : (index) -> index
    "vector.transfer_write"(%3#0, %arg2, %arg0) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (vector<1xf32>, memref<1024xf32>, index) -> ()
    "vector.transfer_write"(%3#1, %arg2, %4) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (vector<2xf32>, memref<1024xf32>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
#map = affine_map<(d0, d1, d2) -> (d2)>
#map1 = affine_map<() -> ()>
"builtin.module"() ({
  "func.func"() <{function_type = (index, memref<4x2x32xf32>, memref<f32>) -> (), sym_name = "vector_reduction"}> ({
  ^bb0(%arg0: index, %arg1: memref<4x2x32xf32>, %arg2: memref<f32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    "gpu.warp_execute_on_lane_0"(%arg0) <{warp_size = 32 : i64}> ({
      %2 = "vector.transfer_read"(%arg1, %0, %0, %0, %1) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 3, 1, 0>, permutation_map = #map}> : (memref<4x2x32xf32>, index, index, index, f32) -> vector<32xf32>
      %3 = "vector.transfer_read"(%arg2, %1) <{in_bounds = [], operandSegmentSizes = array<i32: 1, 0, 1, 0>, permutation_map = #map1}> : (memref<f32>, f32) -> vector<f32>
      %4 = "vector.extract"(%3) <{static_position = array<i64>}> : (vector<f32>) -> f32
      %5 = "vector.reduction"(%2) <{fastmath = #arith.fastmath<none>, kind = #vector.kind<add>}> : (vector<32xf32>) -> f32
      %6 = "arith.addf"(%5, %4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %7 = "vector.broadcast"(%6) : (f32) -> vector<f32>
      "vector.transfer_write"(%7, %arg2) <{in_bounds = [], operandSegmentSizes = array<i32: 1, 1, 0, 0>, permutation_map = #map1}> : (vector<f32>, memref<f32>) -> ()
      "gpu.yield"() : () -> ()
    }) : (index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index) -> vector<1xf32>, sym_name = "warp_constant"}> ({
  ^bb0(%arg0: index):
    %0 = "gpu.warp_execute_on_lane_0"(%arg0) <{warp_size = 32 : i64}> ({
      %1 = "arith.constant"() <{value = dense<2.000000e+00> : vector<32xf32>}> : () -> vector<32xf32>
      "gpu.yield"(%1) : (vector<32xf32>) -> ()
    }) : (index) -> vector<1xf32>
    "func.return"(%0) : (vector<1xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
#map = affine_map<(d0, d1) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, memref<1x1024xf32>, memref<1x1024xf32>) -> (), sym_name = "lane_dependent_warp_propagate_read"}> ({
  ^bb0(%arg0: index, %arg1: memref<1x1024xf32>, %arg2: memref<1x1024xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %2 = "gpu.warp_execute_on_lane_0"(%arg0) <{warp_size = 32 : i64}> ({
      %3 = "vector.transfer_read"(%arg1, %0, %0, %1) <{in_bounds = [false, false], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map}> : (memref<1x1024xf32>, index, index, f32) -> vector<1x32xf32>
      "gpu.yield"(%3) : (vector<1x32xf32>) -> ()
    }) : (index) -> vector<1x1xf32>
    "vector.transfer_write"(%2, %arg2, %0, %arg0) <{in_bounds = [false, false], operandSegmentSizes = array<i32: 1, 1, 2, 0>, permutation_map = #map}> : (vector<1x1xf32>, memref<1x1024xf32>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
#map = affine_map<(d0, d1, d2) -> (d0, d1, d2)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, memref<32x4x32xf32>) -> vector<1x1x4xf32>, sym_name = "warp_propagate_read_3d"}> ({
  ^bb0(%arg0: index, %arg1: memref<32x4x32xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %2 = "gpu.warp_execute_on_lane_0"(%arg0) <{warp_size = 1024 : i64}> ({
      %3 = "vector.transfer_read"(%arg1, %0, %0, %0, %1) <{in_bounds = [false, false, false], operandSegmentSizes = array<i32: 1, 3, 1, 0>, permutation_map = #map}> : (memref<32x4x32xf32>, index, index, index, f32) -> vector<32x4x32xf32>
      "gpu.yield"(%3) : (vector<32x4x32xf32>) -> ()
    }) : (index) -> vector<1x1x4xf32>
    "func.return"(%2) : (vector<1x1x4xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
#map = affine_map<(d0, d1) -> (d0, 0)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, memref<32x1xf32>) -> vector<1x4xf32>, sym_name = "warp_propagate_read_broadcast"}> ({
  ^bb0(%arg0: index, %arg1: memref<32x1xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %2 = "gpu.warp_execute_on_lane_0"(%arg0) <{warp_size = 512 : i64}> ({
      %3 = "vector.transfer_read"(%arg1, %0, %0, %1) <{in_bounds = [true, true], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map}> : (memref<32x1xf32>, index, index, f32) -> vector<32x64xf32>
      "gpu.yield"(%3) : (vector<32x64xf32>) -> ()
    }) : (index) -> vector<1x4xf32>
    "func.return"(%2) : (vector<1x4xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
#map = affine_map<(d0, d1, d2) -> (d2)>
"builtin.module"() ({
  "func.func"() <{function_type = (vector<1x2xindex>, memref<1x4x2xi32>, memref<1x4x1024xf32>) -> vector<2xf32>, sym_name = "transfer_read_prop_operands"}> ({
  ^bb0(%arg0: vector<1x2xindex>, %arg1: memref<1x4x2xi32>, %arg2: memref<1x4x1024xf32>):
    %0 = "gpu.thread_id"() <{dimension = #gpu<dim x>}> : () -> index
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 0 : index}> : () -> index
    %3 = "arith.constant"() <{value = dense<0> : vector<1x64xi32>}> : () -> vector<1x64xi32>
    %4 = "arith.constant"() <{value = dense<true> : vector<1x64xi1>}> : () -> vector<1x64xi1>
    %5 = "arith.constant"() <{value = dense<3> : vector<64xindex>}> : () -> vector<64xindex>
    %6 = "arith.constant"() <{value = dense<0> : vector<64xindex>}> : () -> vector<64xindex>
    %7 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %8 = "gpu.warp_execute_on_lane_0"(%0, %arg0) <{warp_size = 32 : i64}> ({
    ^bb0(%arg3: vector<1x64xindex>):
      %9 = "vector.gather"(%arg1, %2, %2, %2, %arg3, %4, %3) : (memref<1x4x2xi32>, index, index, index, vector<1x64xindex>, vector<1x64xi1>, vector<1x64xi32>) -> vector<1x64xi32>
      %10 = "vector.extract"(%9) <{static_position = array<i64: 0>}> : (vector<1x64xi32>) -> vector<64xi32>
      %11 = "arith.index_cast"(%10) : (vector<64xi32>) -> vector<64xindex>
      %12 = "vector.extract"(%11, %1) <{static_position = array<i64: -9223372036854775808>}> : (vector<64xindex>, index) -> index
      %13 = "vector.transfer_read"(%arg2, %2, %12, %2, %7) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 3, 1, 0>, permutation_map = #map}> : (memref<1x4x1024xf32>, index, index, index, f32) -> vector<64xf32>
      "gpu.yield"(%13) : (vector<64xf32>) -> ()
    }) : (index, vector<1x2xindex>) -> vector<2xf32>
    "func.return"(%8) : (vector<2xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
#map = affine_map<(d0, d1, d2) -> (d0, d1, d2)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, memref<32x4x32xf32>) -> vector<4xf32>, sym_name = "warp_propagate_shape_cast"}> ({
  ^bb0(%arg0: index, %arg1: memref<32x4x32xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %2 = "gpu.warp_execute_on_lane_0"(%arg0) <{warp_size = 1024 : i64}> ({
      %3 = "vector.transfer_read"(%arg1, %0, %0, %0, %1) <{in_bounds = [false, false, false], operandSegmentSizes = array<i32: 1, 3, 1, 0>, permutation_map = #map}> : (memref<32x4x32xf32>, index, index, index, f32) -> vector<32x4x32xf32>
      %4 = "vector.shape_cast"(%3) : (vector<32x4x32xf32>) -> vector<4096xf32>
      "gpu.yield"(%4) : (vector<4096xf32>) -> ()
    }) : (index) -> vector<4xf32>
    "func.return"(%2) : (vector<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
#map = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, memref<4096xf32>) -> vector<1x1x4xf32>, sym_name = "warp_propagate_shape_cast_rank_extending"}> ({
  ^bb0(%arg0: index, %arg1: memref<4096xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %2 = "gpu.warp_execute_on_lane_0"(%arg0) <{warp_size = 1024 : i64}> ({
      %3 = "vector.transfer_read"(%arg1, %0, %1) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<4096xf32>, index, f32) -> vector<4096xf32>
      %4 = "vector.shape_cast"(%3) : (vector<4096xf32>) -> vector<32x4x32xf32>
      "gpu.yield"(%4) : (vector<32x4x32xf32>) -> ()
    }) : (index) -> vector<1x1x4xf32>
    "func.return"(%2) : (vector<1x1x4xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
#map = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, memref<128xf32>) -> vector<1x2x4xf32>, sym_name = "warp_propagate_shape_cast_rank_extending_flat"}> ({
  ^bb0(%arg0: index, %arg1: memref<128xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %2 = "gpu.warp_execute_on_lane_0"(%arg0) <{warp_size = 16 : i64}> ({
      %3 = "vector.transfer_read"(%arg1, %0, %1) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<128xf32>, index, f32) -> vector<128xf32>
      %4 = "vector.shape_cast"(%3) : (vector<128xf32>) -> vector<4x4x8xf32>
      "gpu.yield"(%4) : (vector<4x4x8xf32>) -> ()
    }) : (index) -> vector<1x2x4xf32>
    "func.return"(%2) : (vector<1x2x4xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
#map = affine_map<(d0, d1) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, memref<32x4xf32>) -> vector<2x4x8xf32>, sym_name = "warp_do_not_propagate_shape_cast_rank_extending_ambiguous"}> ({
  ^bb0(%arg0: index, %arg1: memref<32x4xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %2 = "gpu.warp_execute_on_lane_0"(%arg0) <{warp_size = 2 : i64}> ({
      %3 = "vector.transfer_read"(%arg1, %0, %0, %1) <{in_bounds = [false, false], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map}> : (memref<32x4xf32>, index, index, f32) -> vector<32x4xf32>
      %4 = "vector.shape_cast"(%3) : (vector<32x4xf32>) -> vector<4x4x8xf32>
      "gpu.yield"(%4) : (vector<4x4x8xf32>) -> ()
    }) : (index) -> vector<2x4x8xf32>
    "func.return"(%2) : (vector<2x4x8xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
#map = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, memref<4096xf32>, index) -> vector<1xf32>, sym_name = "warp_propagate_uniform_transfer_read"}> ({
  ^bb0(%arg0: index, %arg1: memref<4096xf32>, %arg2: index):
    %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %1 = "gpu.warp_execute_on_lane_0"(%arg0) <{warp_size = 64 : i64}> ({
      %2 = "vector.transfer_read"(%arg1, %arg2, %0) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<4096xf32>, index, f32) -> vector<1xf32>
      "gpu.yield"(%2) : (vector<1xf32>) -> ()
    }) : (index) -> vector<1xf32>
    "func.return"(%1) : (vector<1xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
#map = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, memref<4096xf32>, index, index) -> vector<1xf32>, sym_name = "warp_propagate_dead_user_multi_read"}> ({
  ^bb0(%arg0: index, %arg1: memref<4096xf32>, %arg2: index, %arg3: index):
    %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %1 = "gpu.warp_execute_on_lane_0"(%arg0) <{warp_size = 64 : i64}> ({
      %2 = "vector.transfer_read"(%arg1, %arg2, %0) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<4096xf32>, index, f32) -> vector<64xf32>
      %3 = "vector.transfer_read"(%arg1, %arg3, %0) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<4096xf32>, index, f32) -> vector<64xf32>
      %4 = "arith.maximumf"(%2, %3) <{fastmath = #arith.fastmath<none>}> : (vector<64xf32>, vector<64xf32>) -> vector<64xf32>
      "gpu.yield"(%4) : (vector<64xf32>) -> ()
    }) : (index) -> vector<1xf32>
    "func.return"(%1) : (vector<1xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
#map = affine_map<(d0, d1) -> (d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, memref<4096x4096xf32>, index, index, index) -> (vector<2xf32>, vector<2xf32>), sym_name = "warp_propagate_masked_transfer_read_shared_mask"}> ({
  ^bb0(%arg0: index, %arg1: memref<4096x4096xf32>, %arg2: index, %arg3: index, %arg4: index):
    %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2:2 = "gpu.warp_execute_on_lane_0"(%arg0) <{warp_size = 64 : i64}> ({
      %3 = "vector.create_mask"(%arg4) : (index) -> vector<128xi1>
      %4 = "vector.transfer_read"(%arg1, %1, %arg2, %0, %3) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 2, 1, 1>, permutation_map = #map}> : (memref<4096x4096xf32>, index, index, f32, vector<128xi1>) -> vector<128xf32>
      %5 = "vector.transfer_read"(%arg1, %1, %arg3, %0, %3) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 2, 1, 1>, permutation_map = #map}> : (memref<4096x4096xf32>, index, index, f32, vector<128xi1>) -> vector<128xf32>
      "gpu.yield"(%4, %5) : (vector<128xf32>, vector<128xf32>) -> ()
    }) : (index) -> (vector<2xf32>, vector<2xf32>)
    "func.return"(%2#0, %2#1) : (vector<2xf32>, vector<2xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
#map = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, memref<128xf32>, f32) -> (vector<2xf32>, vector<4xf32>), sym_name = "warp_propagate_unconnected_read_write"}> ({
  ^bb0(%arg0: index, %arg1: memref<128xf32>, %arg2: f32):
    %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2:2 = "gpu.warp_execute_on_lane_0"(%arg0) <{warp_size = 32 : i64}> ({
      %3 = "arith.constant"() <{value = dense<2.000000e+00> : vector<128xf32>}> : () -> vector<128xf32>
      %4 = "vector.transfer_read"(%arg1, %1, %0) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<128xf32>, index, f32) -> vector<128xf32>
      "vector.transfer_write"(%3, %arg1, %1) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (vector<128xf32>, memref<128xf32>, index) -> ()
      %5 = "vector.broadcast"(%arg2) : (f32) -> vector<64xf32>
      "gpu.yield"(%5, %4) : (vector<64xf32>, vector<128xf32>) -> ()
    }) : (index) -> (vector<2xf32>, vector<4xf32>)
    "func.return"(%2#0, %2#1) : (vector<2xf32>, vector<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index) -> vector<1xi1>, sym_name = "warp_propagate_constant_mask"}> ({
  ^bb0(%arg0: index):
    %0 = "gpu.warp_execute_on_lane_0"(%arg0) <{warp_size = 32 : i64}> ({
      %1 = "vector.constant_mask"() <{mask_dim_sizes = array<i64: 1>}> : () -> vector<32xi1>
      "gpu.yield"(%1) : (vector<32xi1>) -> ()
    }) : (index) -> vector<1xi1>
    "func.return"(%0) : (vector<1xi1>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> vector<1xi1>, sym_name = "warp_propagate_create_mask"}> ({
  ^bb0(%arg0: index, %arg1: index):
    %0 = "gpu.warp_execute_on_lane_0"(%arg0) <{warp_size = 32 : i64}> ({
      %1 = "vector.create_mask"(%arg1) : (index) -> vector<32xi1>
      "gpu.yield"(%1) : (vector<32xi1>) -> ()
    }) : (index) -> vector<1xi1>
    "func.return"(%0) : (vector<1xi1>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index, index, index, index) -> vector<1x2x4xi1>, sym_name = "warp_propagate_multi_dim_create_mask"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: index):
    %0 = "gpu.warp_execute_on_lane_0"(%arg0) <{warp_size = 32 : i64}> ({
      %1 = "vector.create_mask"(%arg1, %arg2, %arg3) : (index, index, index) -> vector<16x4x4xi1>
      "gpu.yield"(%1) : (vector<16x4x4xi1>) -> ()
    }) : (index) -> vector<1x2x4xi1>
    "func.return"(%0) : (vector<1x2x4xi1>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index) -> vector<1x2x4xi1>, sym_name = "warp_propagate_multi_dim_constant_mask"}> ({
  ^bb0(%arg0: index):
    %0 = "gpu.warp_execute_on_lane_0"(%arg0) <{warp_size = 32 : i64}> ({
      %1 = "vector.constant_mask"() <{mask_dim_sizes = array<i64: 1, 1, 2>}> : () -> vector<16x4x4xi1>
      "gpu.yield"(%1) : (vector<16x4x4xi1>) -> ()
    }) : (index) -> vector<1x2x4xi1>
    "func.return"(%0) : (vector<1x2x4xi1>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
#map = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<128xindex>) -> (), sym_name = "warp_step_distribute"}> ({
  ^bb0(%arg0: memref<128xindex>):
    %0 = "gpu.lane_id"() : () -> index
    %1 = "gpu.warp_execute_on_lane_0"(%0) <{warp_size = 32 : i64}> ({
      %2 = "vector.step"() : () -> vector<32xindex>
      "gpu.yield"(%2) : (vector<32xindex>) -> ()
    }) : (index) -> vector<1xindex>
    "vector.transfer_write"(%1, %arg0, %0) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (vector<1xindex>, memref<128xindex>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
#map = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, memref<128xindex>) -> (), sym_name = "negative_warp_step_more_than_warp_size"}> ({
  ^bb0(%arg0: index, %arg1: memref<128xindex>):
    %0 = "gpu.warp_execute_on_lane_0"(%arg0) <{warp_size = 32 : i64}> ({
      %1 = "vector.step"() : () -> vector<64xindex>
      "gpu.yield"(%1) : (vector<64xindex>) -> ()
    }) : (index) -> vector<2xindex>
    "vector.transfer_write"(%0, %arg1, %arg0) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (vector<2xindex>, memref<128xindex>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (memref<128xindex>, i1) -> (), sym_name = "warp_scf_if_no_yield_distribute"}> ({
  ^bb0(%arg0: memref<128xindex>, %arg1: i1):
    %0 = "gpu.lane_id"() : () -> index
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    "gpu.warp_execute_on_lane_0"(%0) <{warp_size = 32 : i64}> ({
      %2 = "vector.step"() : () -> vector<32xindex>
      "scf.if"(%arg1) ({
        "vector.store"(%2, %arg0, %1) : (vector<32xindex>, memref<128xindex>, index) -> ()
        "scf.yield"() : () -> ()
      }, {
      }) : (i1) -> ()
      "gpu.yield"() : () -> ()
    }) : (index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
