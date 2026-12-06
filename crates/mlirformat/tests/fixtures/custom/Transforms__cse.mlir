module {
  func.func @simple_constant() -> (i32, i32) {
    %c1_i32 = arith.constant 1 : i32
    %c1_i32_0 = arith.constant 1 : i32
    return %c1_i32, %c1_i32_0 : i32, i32
  }
}

// -----
#map = affine_map<(d0) -> (d0 mod 2)>
module {
  func.func @basic() -> (index, index) {
    %c0 = arith.constant 0 : index
    %c0_0 = arith.constant 0 : index
    %0 = affine.apply #map(%c0)
    %1 = affine.apply #map(%c0_0)
    return %0, %1 : index, index
  }
}

// -----
module {
  func.func @many(%arg0: f32, %arg1: f32) -> f32 {
    %0 = arith.addf %arg0, %arg1 : f32
    %1 = arith.addf %arg0, %arg1 : f32
    %2 = arith.addf %arg0, %arg1 : f32
    %3 = arith.addf %arg0, %arg1 : f32
    %4 = arith.addf %0, %1 : f32
    %5 = arith.addf %2, %3 : f32
    %6 = arith.addf %0, %2 : f32
    %7 = arith.addf %4, %5 : f32
    %8 = arith.addf %5, %6 : f32
    %9 = arith.addf %7, %8 : f32
    return %9 : f32
  }
}

// -----
module {
  func.func @different_ops() -> (i32, i32) {
    %c0_i32 = arith.constant 0 : i32
    %c1_i32 = arith.constant 1 : i32
    return %c0_i32, %c1_i32 : i32, i32
  }
}

// -----
module {
  func.func @different_results(%arg0: tensor<*xf32>) -> (tensor<?x?xf32>, tensor<4x?xf32>) {
    %cast = tensor.cast %arg0 : tensor<*xf32> to tensor<?x?xf32>
    %cast_0 = tensor.cast %arg0 : tensor<*xf32> to tensor<4x?xf32>
    return %cast, %cast_0 : tensor<?x?xf32>, tensor<4x?xf32>
  }
}

// -----
module {
  func.func @different_attributes(%arg0: index, %arg1: index) -> (i1, i1, i1) {
    %0 = arith.cmpi slt, %arg0, %arg1 : index
    %1 = arith.cmpi ne, %arg0, %arg1 : index
    %2 = arith.cmpi ne, %arg0, %arg1 : index
    return %0, %1, %2 : i1, i1, i1
  }
}

// -----
module {
  func.func @side_effect() -> (memref<2x1xf32>, memref<2x1xf32>) {
    %alloc = memref.alloc() : memref<2x1xf32>
    %alloc_0 = memref.alloc() : memref<2x1xf32>
    return %alloc, %alloc_0 : memref<2x1xf32>, memref<2x1xf32>
  }
}

// -----
module {
  func.func @down_propagate() -> i32 {
    %c1_i32 = arith.constant 1 : i32
    %true = arith.constant true
    cf.cond_br %true, ^bb1, ^bb2(%c1_i32 : i32)
  ^bb1:  // pred: ^bb0
    %c1_i32_0 = arith.constant 1 : i32
    cf.br ^bb2(%c1_i32_0 : i32)
  ^bb2(%0: i32):  // 2 preds: ^bb0, ^bb1
    return %0 : i32
  }
}

// -----
module {
  func.func @up_propagate() -> i32 {
    %c0_i32 = arith.constant 0 : i32
    %true = arith.constant true
    cf.cond_br %true, ^bb1, ^bb2(%c0_i32 : i32)
  ^bb1:  // pred: ^bb0
    %c1_i32 = arith.constant 1 : i32
    cf.br ^bb2(%c1_i32 : i32)
  ^bb2(%0: i32):  // 2 preds: ^bb0, ^bb1
    %c1_i32_0 = arith.constant 1 : i32
    %1 = arith.addi %0, %c1_i32_0 : i32
    return %1 : i32
  }
}

// -----
module {
  func.func @cse_multiple_regions(%arg0: i1, %arg1: tensor<5xf32>) -> (tensor<5xf32>, tensor<5xf32>) {
    %0 = scf.if %arg0 -> (tensor<5xf32>) {
      %2 = tensor.empty() : tensor<5xf32>
      scf.yield %2 : tensor<5xf32>
    } else {
      scf.yield %arg1 : tensor<5xf32>
    }
    %1 = scf.if %arg0 -> (tensor<5xf32>) {
      %2 = tensor.empty() : tensor<5xf32>
      scf.yield %2 : tensor<5xf32>
    } else {
      scf.yield %arg1 : tensor<5xf32>
    }
    return %0, %1 : tensor<5xf32>, tensor<5xf32>
  }
}

