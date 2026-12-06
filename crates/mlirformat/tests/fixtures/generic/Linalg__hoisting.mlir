#map = affine_map<(d0, d1) -> (0)>
#map1 = affine_map<(d0, d1) -> (d1)>
#map2 = affine_map<() -> (0)>
#map3 = affine_map<() -> (64)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<64x64xi32>, memref<64x64xi32>, memref<64x64xi32>) -> (), sym_name = "hoist_vector_transfer_pairs_in_affine_loops"}> ({
  ^bb0(%arg1: memref<64x64xi32>, %arg2: memref<64x64xi32>, %arg3: memref<64x64xi32>):
    %2 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    "affine.for"() <{lowerBoundMap = #map2, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map3}> ({
    ^bb0(%arg4: index):
      "affine.for"() <{lowerBoundMap = #map2, operandSegmentSizes = array<i32: 0, 0, 0>, step = 16 : index, upperBoundMap = #map3}> ({
      ^bb0(%arg5: index):
        "affine.for"() <{lowerBoundMap = #map2, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map3}> ({
        ^bb0(%arg6: index):
          %3 = "vector.transfer_read"(%arg1, %arg4, %arg6, %2) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map}> : (memref<64x64xi32>, index, index, i32) -> vector<16xi32>
          %4 = "vector.transfer_read"(%arg2, %arg6, %arg5, %2) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map1}> : (memref<64x64xi32>, index, index, i32) -> vector<16xi32>
          %5 = "vector.transfer_read"(%arg3, %arg4, %arg5, %2) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map1}> : (memref<64x64xi32>, index, index, i32) -> vector<16xi32>
          %6 = "arith.muli"(%3, %4) <{overflowFlags = #arith.overflow<none>}> : (vector<16xi32>, vector<16xi32>) -> vector<16xi32>
          %7 = "arith.addi"(%5, %6) <{overflowFlags = #arith.overflow<none>}> : (vector<16xi32>, vector<16xi32>) -> vector<16xi32>
          "vector.transfer_write"(%7, %arg3, %arg4, %arg5) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 2, 0>, permutation_map = #map1}> : (vector<16xi32>, memref<64x64xi32>, index, index) -> ()
          "affine.yield"() : () -> ()
        }) : () -> ()
        "affine.yield"() : () -> ()
      }) : () -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      %1 = "transform.structured.hoist_redundant_vector_transfers"(%0) : (!transform.any_op) -> !transform.any_op
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()
// -----
#map = affine_map<(d0, d1, d2, d3) -> (d0, d2, d3)>
#map1 = affine_map<(d0, d1, d2, d3) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<6x1x7x32xf32>) -> (), sym_name = "non_matching_transfers"}> ({
  ^bb0(%arg1: memref<6x1x7x32xf32>):
    %2 = "arith.constant"() <{value = 0 : index}> : () -> index
    %3 = "arith.constant"() <{value = 1024 : index}> : () -> index
    %4 = "arith.constant"() <{value = 128 : index}> : () -> index
    %5 = "arith.constant"() <{value = dense<5.500000e+00> : vector<6x7x32xf32>}> : () -> vector<6x7x32xf32>
    %6 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    "scf.for"(%2, %3, %4) ({
    ^bb0(%arg2: index):
      %7 = "vector.transfer_read"(%arg1, %2, %2, %2, %2, %6) <{in_bounds = [true, true, true], operandSegmentSizes = array<i32: 1, 4, 1, 0>, permutation_map = #map}> : (memref<6x1x7x32xf32>, index, index, index, index, f32) -> vector<6x7x32xf32>
      %8 = "arith.addf"(%7, %5) <{fastmath = #arith.fastmath<none>}> : (vector<6x7x32xf32>, vector<6x7x32xf32>) -> vector<6x7x32xf32>
      %9 = "vector.broadcast"(%8) : (vector<6x7x32xf32>) -> vector<1x6x7x32xf32>
      %10 = "vector.transpose"(%9) <{permutation = array<i64: 1, 0, 2, 3>}> : (vector<1x6x7x32xf32>) -> vector<6x1x7x32xf32>
      "vector.transfer_write"(%10, %arg1, %2, %2, %2, %2) <{in_bounds = [true, true, true, true], operandSegmentSizes = array<i32: 1, 1, 4, 0>, permutation_map = #map1}> : (vector<6x1x7x32xf32>, memref<6x1x7x32xf32>, index, index, index, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      %1 = "transform.structured.hoist_redundant_vector_transfers"(%0) : (!transform.any_op) -> !transform.any_op
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()
// -----
#map = affine_map<(d0) -> (d0)>
#map1 = affine_map<(d0, d1, d2) -> (d0, d1, d2)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<1x20x1xi32>, memref<9x1xi32>, vector<4xi32>) -> (), sym_name = "no_hoisting_collapse_shape"}> ({
  ^bb0(%arg1: memref<1x20x1xi32>, %arg2: memref<9x1xi32>, %arg3: vector<4xi32>):
    %2 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %3 = "arith.constant"() <{value = 0 : index}> : () -> index
    %4 = "arith.constant"() <{value = 4 : index}> : () -> index
    %5 = "arith.constant"() <{value = 20 : index}> : () -> index
    %6 = "memref.alloca"() <{alignment = 64 : i64, operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1x4x1xi32>
    "scf.for"(%3, %5, %4) ({
    ^bb0(%arg4: index):
      %7 = "memref.subview"(%arg1, %arg4) <{operandSegmentSizes = array<i32: 1, 1, 0, 0>, static_offsets = array<i64: 0, -9223372036854775808, 0>, static_sizes = array<i64: 1, 4, 1>, static_strides = array<i64: 1, 1, 1>}> : (memref<1x20x1xi32>, index) -> memref<1x4x1xi32, strided<[20, 1, 1], offset: ?>>
      %8 = "memref.collapse_shape"(%6) <{reassociation = [[0, 1, 2]]}> : (memref<1x4x1xi32>) -> memref<4xi32>
      "vector.transfer_write"(%arg3, %8, %3) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (vector<4xi32>, memref<4xi32>, index) -> ()
      %9 = "vector.transfer_read"(%6, %3, %3, %3, %2) <{in_bounds = [true, true, true], operandSegmentSizes = array<i32: 1, 3, 1, 0>, permutation_map = #map1}> : (memref<1x4x1xi32>, index, index, index, i32) -> vector<1x4x1xi32>
      "vector.transfer_write"(%9, %7, %3, %3, %3) <{in_bounds = [true, true, true], operandSegmentSizes = array<i32: 1, 1, 3, 0>, permutation_map = #map1}> : (vector<1x4x1xi32>, memref<1x4x1xi32, strided<[20, 1, 1], offset: ?>>, index, index, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      %1 = "transform.structured.hoist_redundant_vector_transfers"(%0) : (!transform.any_op) -> !transform.any_op
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()
// -----
#map = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (i32, vector<1xi32>) -> (), sym_name = "no_hoisting_write_to_buffer"}> ({
  ^bb0(%arg1: i32, %arg2: vector<1xi32>):
    %2 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %3 = "arith.constant"() <{value = 0 : index}> : () -> index
    %4 = "arith.constant"() <{value = 1 : index}> : () -> index
    %5 = "arith.constant"() <{value = 4 : index}> : () -> index
    %6 = "arith.constant"() <{value = 20 : index}> : () -> index
    %7 = "memref.alloca"() <{alignment = 64 : i64, operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1x1x2xi32>
    %8 = "memref.cast"(%7) : (memref<1x1x2xi32>) -> memref<1x1x2xi32>
    %9 = "memref.collapse_shape"(%7) <{reassociation = [[0, 1, 2]]}> : (memref<1x1x2xi32>) -> memref<2xi32>
    "scf.for"(%3, %6, %5) ({
    ^bb0(%arg3: index):
      %10 = "memref.collapse_shape"(%7) <{reassociation = [[0, 1, 2]]}> : (memref<1x1x2xi32>) -> memref<2xi32>
      %11 = "vector.transfer_read"(%9, %3, %2) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<2xi32>, index, i32) -> vector<1xi32>
      %12 = "vector.transfer_read"(%10, %3, %2) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<2xi32>, index, i32) -> vector<1xi32>
      %13 = "vector.outerproduct"(%11, %arg1, %12) <{kind = #vector.kind<add>}> : (vector<1xi32>, i32, vector<1xi32>) -> vector<1xi32>
      "vector.transfer_write"(%13, %9, %3) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (vector<1xi32>, memref<2xi32>, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      %1 = "transform.structured.hoist_redundant_vector_transfers"(%0) : (!transform.any_op) -> !transform.any_op
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()
