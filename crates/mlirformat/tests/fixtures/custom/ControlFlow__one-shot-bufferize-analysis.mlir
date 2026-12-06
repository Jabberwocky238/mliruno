module {
  func.func @single_branch(%arg0: tensor<5xf32>) -> tensor<5xf32> {
    cf.br ^bb1(%arg0 : tensor<5xf32>)
  ^bb1(%0: tensor<5xf32>):  // pred: ^bb0
    return %0 : tensor<5xf32>
  }
}

// -----
module {
  func.func @diamond_branch(%arg0: i1, %arg1: tensor<5xf32>, %arg2: tensor<5xf32>) -> tensor<5xf32> {
    cf.cond_br %arg0, ^bb2(%arg1 : tensor<5xf32>), ^bb3(%arg2 : tensor<5xf32>)
  ^bb1(%0: tensor<5xf32>):  // 2 preds: ^bb2, ^bb3
    return %0 : tensor<5xf32>
  ^bb2(%1: tensor<5xf32>):  // pred: ^bb0
    cf.br ^bb1(%1 : tensor<5xf32>)
  ^bb3(%2: tensor<5xf32>):  // pred: ^bb0
    cf.br ^bb1(%2 : tensor<5xf32>)
  }
}

