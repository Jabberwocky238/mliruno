module {
  func.func private @foo(f32) -> f32
  func.func private @bar(f32)
  func.func @switch_with_fallthrough(%arg0: i32, %arg1: f32, %arg2: f32) {
    cf.switch %arg0 : i32, [
      default: ^bb1(%arg1 : f32),
      0: ^bb2(%arg2 : f32),
      1: ^bb3
    ]
  ^bb1(%0: f32):  // pred: ^bb0
    %1 = call @foo(%0) : (f32) -> f32
    cf.br ^bb2(%1 : f32)
  ^bb2(%2: f32):  // 2 preds: ^bb0, ^bb1
    call @bar(%2) : (f32) -> ()
    cf.br ^bb3
  ^bb3:  // 2 preds: ^bb0, ^bb2
    return
  }
}

// -----
module {
  func.func private @bar(f32) -> (i1, f32)
  func.func @already_structured_loop(%arg0: f32) -> f32 {
    cf.br ^bb1
  ^bb1:  // 2 preds: ^bb0, ^bb1
    %0:2 = call @bar(%arg0) : (f32) -> (i1, f32)
    cf.cond_br %0#0, ^bb2, ^bb1
  ^bb2:  // pred: ^bb1
    return %0#1 : f32
  }
}

// -----
module {
  func.func private @bar(f32) -> (i1, f32)
  func.func @exit_loop_iter_use(%arg0: f32) -> f32 {
    cf.br ^bb1(%arg0 : f32)
  ^bb1(%0: f32):  // 2 preds: ^bb0, ^bb1
    %1:2 = call @bar(%0) : (f32) -> (i1, f32)
    cf.cond_br %1#0, ^bb2, ^bb1(%1#1 : f32)
  ^bb2:  // pred: ^bb1
    return %0 : f32
  }
}

// -----
module {
  func.func private @bar(f32) -> f32
  func.func @infinite_loop(%arg0: f32) -> f32 {
    cf.br ^bb1(%arg0 : f32)
  ^bb1(%0: f32):  // 2 preds: ^bb0, ^bb1
    %1 = call @bar(%0) : (f32) -> f32
    cf.br ^bb1(%1 : f32)
  }
}

// -----
module {
  func.func private @bar(f32) -> f32
  func.func @conditional_infinite_loop(%arg0: f32, %arg1: i1) -> f32 {
    cf.cond_br %arg1, ^bb1(%arg0 : f32), ^bb2
  ^bb1(%0: f32):  // 2 preds: ^bb0, ^bb1
    %1 = call @bar(%0) : (f32) -> f32
    cf.br ^bb1(%1 : f32)
  ^bb2:  // pred: ^bb0
    return %arg0 : f32
  }
}

// -----
module {
  func.func @select_like(%arg0: i1) -> i32 {
    %c0_i32 = arith.constant 0 : i32
    %c1_i32 = arith.constant 1 : i32
    cf.cond_br %arg0, ^bb1(%c0_i32 : i32), ^bb1(%c1_i32 : i32)
  ^bb1(%0: i32):  // 2 preds: ^bb0, ^bb0
    return %0 : i32
  }
}

// -----
module {
  func.func private @comp1(i32) -> i1
  func.func private @comp2(i32) -> i1
  func.func private @foo(i32)
  func.func @multi_entry_loop(%arg0: i1) {
    %c6_i32 = arith.constant 6 : i32
    %c5_i32 = arith.constant 5 : i32
    cf.cond_br %arg0, ^bb1, ^bb2
  ^bb1:  // 2 preds: ^bb0, ^bb2
    %0 = call @comp1(%c6_i32) : (i32) -> i1
    cf.cond_br %0, ^bb3(%c6_i32 : i32), ^bb2
  ^bb2:  // 2 preds: ^bb0, ^bb1
    %1 = call @comp2(%c5_i32) : (i32) -> i1
    cf.cond_br %1, ^bb3(%c5_i32 : i32), ^bb1
  ^bb3(%2: i32):  // 2 preds: ^bb1, ^bb2
    call @foo(%2) : (i32) -> ()
    return
  }
}

