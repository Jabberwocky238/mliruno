module {
  func.func @assert_true() {
    %true = arith.constant true
    cf.assert %true, "Computer says no"
    return
  }
}

// -----
module {
  func.func @cf.assert(%arg0: i1) {
    cf.assert %arg0, "Computer says no"
    return
  }
}

