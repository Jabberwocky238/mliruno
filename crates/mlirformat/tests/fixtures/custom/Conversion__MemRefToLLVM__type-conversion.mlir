module {
  func.func @simple_func_conversion(%arg0: i64) -> i64 {
    return %arg0 : i64
  }
}

// -----
module {
  func.func @one_to_n_return_conversion(%arg0: i17) -> i17 {
    return %arg0 : i17
  }
  func.func @caller(%arg0: i17) -> i17 {
    %0 = call @one_to_n_return_conversion(%arg0) : (i17) -> i17
    return %0 : i17
  }
}

// -----
module {
  func.func @multi_return(%arg0: i17, %arg1: i1) -> (i17, i1) {
    return %arg0, %arg1 : i17, i1
  }
  func.func @caller(%arg0: i1, %arg1: i17) -> (i17, i1, i17) {
    %0:2 = call @multi_return(%arg1, %arg0) : (i17, i1) -> (i17, i1)
    return %0#0, %0#1, %0#0 : i17, i1, i17
  }
}

// -----
module {
  func.func @branch(%arg0: i1, %arg1: i17) {
    cf.br ^bb1(%arg1, %arg0 : i17, i1)
  ^bb1(%0: i17, %1: i1):  // 2 preds: ^bb0, ^bb1
    cf.cond_br %1, ^bb1(%arg1, %1 : i17, i1), ^bb2(%0 : i17)
  ^bb2(%2: i17):  // pred: ^bb1
    return
  }
}

