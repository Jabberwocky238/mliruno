#map = affine_map<(d0, d1) -> (0)>
module {
  func.func @hoist_vector_transfer_pairs_in_affine_loops(%arg0: memref<64x64xi32>, %arg1: memref<64x64xi32>, %arg2: memref<64x64xi32>) {
    %c0_i32 = arith.constant 0 : i32
    affine.for %arg3 = 0 to 64 {
      affine.for %arg4 = 0 to 64 step 16 {
        affine.for %arg5 = 0 to 64 {
          %0 = vector.transfer_read %arg0[%arg3, %arg5], %c0_i32 {permutation_map = #map} : memref<64x64xi32>, vector<16xi32>
          %1 = vector.transfer_read %arg1[%arg5, %arg4], %c0_i32 : memref<64x64xi32>, vector<16xi32>
          %2 = vector.transfer_read %arg2[%arg3, %arg4], %c0_i32 : memref<64x64xi32>, vector<16xi32>
          %3 = arith.muli %0, %1 : vector<16xi32>
          %4 = arith.addi %2, %3 : vector<16xi32>
          vector.transfer_write %4, %arg2[%arg3, %arg4] : vector<16xi32>, memref<64x64xi32>
        }
      }
    }
    return
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %1 = transform.structured.hoist_redundant_vector_transfers %0 : (!transform.any_op) -> !transform.any_op
      transform.yield 
    }
  }
}

// -----
#map = affine_map<(d0, d1, d2, d3) -> (d0, d2, d3)>
module {
  func.func @non_matching_transfers(%arg0: memref<6x1x7x32xf32>) {
    %c0 = arith.constant 0 : index
    %c1024 = arith.constant 1024 : index
    %c128 = arith.constant 128 : index
    %cst = arith.constant dense<5.500000e+00> : vector<6x7x32xf32>
    %cst_0 = arith.constant 0.000000e+00 : f32
    scf.for %arg1 = %c0 to %c1024 step %c128 {
      %0 = vector.transfer_read %arg0[%c0, %c0, %c0, %c0], %cst_0 {in_bounds = [true, true, true], permutation_map = #map} : memref<6x1x7x32xf32>, vector<6x7x32xf32>
      %1 = arith.addf %0, %cst : vector<6x7x32xf32>
      %2 = vector.broadcast %1 : vector<6x7x32xf32> to vector<1x6x7x32xf32>
      %3 = vector.transpose %2, [1, 0, 2, 3] : vector<1x6x7x32xf32> to vector<6x1x7x32xf32>
      vector.transfer_write %3, %arg0[%c0, %c0, %c0, %c0] {in_bounds = [true, true, true, true]} : vector<6x1x7x32xf32>, memref<6x1x7x32xf32>
    }
    return
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %1 = transform.structured.hoist_redundant_vector_transfers %0 : (!transform.any_op) -> !transform.any_op
      transform.yield 
    }
  }
}

// -----
module {
  func.func @no_hoisting_collapse_shape(%arg0: memref<1x20x1xi32>, %arg1: memref<9x1xi32>, %arg2: vector<4xi32>) {
    %c0_i32 = arith.constant 0 : i32
    %c0 = arith.constant 0 : index
    %c4 = arith.constant 4 : index
    %c20 = arith.constant 20 : index
    %alloca = memref.alloca() {alignment = 64 : i64} : memref<1x4x1xi32>
    scf.for %arg3 = %c0 to %c20 step %c4 {
      %subview = memref.subview %arg0[0, %arg3, 0] [1, 4, 1] [1, 1, 1] : memref<1x20x1xi32> to memref<1x4x1xi32, strided<[20, 1, 1], offset: ?>>
      %collapse_shape = memref.collapse_shape %alloca [[0, 1, 2]] : memref<1x4x1xi32> into memref<4xi32>
      vector.transfer_write %arg2, %collapse_shape[%c0] {in_bounds = [true]} : vector<4xi32>, memref<4xi32>
      %0 = vector.transfer_read %alloca[%c0, %c0, %c0], %c0_i32 {in_bounds = [true, true, true]} : memref<1x4x1xi32>, vector<1x4x1xi32>
      vector.transfer_write %0, %subview[%c0, %c0, %c0] {in_bounds = [true, true, true]} : vector<1x4x1xi32>, memref<1x4x1xi32, strided<[20, 1, 1], offset: ?>>
    }
    return
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %1 = transform.structured.hoist_redundant_vector_transfers %0 : (!transform.any_op) -> !transform.any_op
      transform.yield 
    }
  }
}

// -----
module {
  func.func @no_hoisting_write_to_buffer(%arg0: i32, %arg1: vector<1xi32>) {
    %c0_i32 = arith.constant 0 : i32
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c4 = arith.constant 4 : index
    %c20 = arith.constant 20 : index
    %alloca = memref.alloca() {alignment = 64 : i64} : memref<1x1x2xi32>
    %cast = memref.cast %alloca : memref<1x1x2xi32> to memref<1x1x2xi32>
    %collapse_shape = memref.collapse_shape %alloca [[0, 1, 2]] : memref<1x1x2xi32> into memref<2xi32>
    scf.for %arg2 = %c0 to %c20 step %c4 {
      %collapse_shape_0 = memref.collapse_shape %alloca [[0, 1, 2]] : memref<1x1x2xi32> into memref<2xi32>
      %0 = vector.transfer_read %collapse_shape[%c0], %c0_i32 {in_bounds = [true]} : memref<2xi32>, vector<1xi32>
      %1 = vector.transfer_read %collapse_shape_0[%c0], %c0_i32 {in_bounds = [true]} : memref<2xi32>, vector<1xi32>
      %2 = vector.outerproduct %0, %arg0, %1 {kind = #vector.kind<add>} : vector<1xi32>, i32
      vector.transfer_write %2, %collapse_shape[%c0] {in_bounds = [true]} : vector<1xi32>, memref<2xi32>
    }
    return
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %1 = transform.structured.hoist_redundant_vector_transfers %0 : (!transform.any_op) -> !transform.any_op
      transform.yield 
    }
  }
}

