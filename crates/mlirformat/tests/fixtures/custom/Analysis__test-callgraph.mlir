module attributes {test.name = "SCC"} {
  func.func @foo(%arg0: () -> ()) {
    call_indirect %arg0() : () -> ()
    return
  }
  func.func @bar(%arg0: () -> ()) {
    call_indirect %arg0() : () -> ()
    return
  }
}

