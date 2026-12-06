module {
  func.func @f(%arg0: f32) {
    %0 = arith.addf %arg0, %arg0 : f32
    return
  }
}

// -----
module {
  func.func @f(%arg0: f32) {
    cf.br ^bb1(%arg0 : f32)
  ^bb1(%0: f32):  // 2 preds: ^bb0, ^bb1
    cf.br ^bb1(%0 : f32)
  }
}

// -----
module {
  func.func @f(%arg0: f32) {
    cf.br ^bb1(%arg0 : f32)
  ^bb1(%0: f32):  // 2 preds: ^bb0, ^bb1
    %1 = math.exp %0 : f32
    cf.br ^bb1(%1 : f32)
  }
}

// -----
module {
  func.func @f(%arg0: f32, %arg1: i1) {
    %0 = math.exp %arg0 : f32
    cf.cond_br %arg1, ^bb1(%0 : f32), ^bb2(%0 : f32)
  ^bb1(%1: f32):  // pred: ^bb0
    return
  ^bb2(%2: f32):  // pred: ^bb0
    return
  }
}

// -----
module {
  func.func @f(%arg0: f32) -> f32 {
    %0 = arith.addf %arg0, %arg0 : f32
    return %0 : f32
  }
}

