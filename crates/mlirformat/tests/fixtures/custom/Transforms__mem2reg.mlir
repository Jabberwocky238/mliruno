module {
  func.func @merge_point_arg_not_confused(%arg0: i1, %arg1: i32, %arg2: i32) -> i32 {
    %alloca = memref.alloca() : memref<i32>
    memref.store %arg1, %alloca[] : memref<i32>
    cf.cond_br %arg0, ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    memref.store %arg2, %alloca[] : memref<i32>
    cf.br ^bb3(%arg1 : i32)
  ^bb2:  // pred: ^bb0
    cf.br ^bb3(%arg2 : i32)
  ^bb3(%0: i32):  // 2 preds: ^bb1, ^bb2
    cf.cond_br %arg0, ^bb4, ^bb5
  ^bb4:  // pred: ^bb3
    memref.store %0, %alloca[] : memref<i32>
    cf.br ^bb6
  ^bb5:  // pred: ^bb3
    %c0_i32 = arith.constant 0 : i32
    memref.store %c0_i32, %alloca[] : memref<i32>
    cf.br ^bb6
  ^bb6:  // 2 preds: ^bb4, ^bb5
    %1 = memref.load %alloca[] : memref<i32>
    return %1 : i32
  }
}

// -----
module {
  func.func @cyclic_unused_merge_points(%arg0: i1) -> i32 {
    %c0_i32 = arith.constant 0 : i32
    %c1_i32 = arith.constant 1 : i32
    %alloca = memref.alloca() : memref<i32>
    memref.store %c0_i32, %alloca[] : memref<i32>
    cf.br ^bb1
  ^bb1:  // 2 preds: ^bb0, ^bb3
    cf.cond_br %arg0, ^bb3, ^bb2
  ^bb2:  // pred: ^bb1
    memref.store %c1_i32, %alloca[] : memref<i32>
    cf.br ^bb3
  ^bb3:  // 2 preds: ^bb1, ^bb2
    cf.cond_br %arg0, ^bb1, ^bb4
  ^bb4:  // pred: ^bb3
    return %c0_i32 : i32
  }
}

