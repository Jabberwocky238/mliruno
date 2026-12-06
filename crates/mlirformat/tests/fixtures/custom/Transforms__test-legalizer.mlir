module {
  func.func private @remap_input_1_to_0(i16)
}

// -----
module {
  func.func private @callee_multi_result(i64) -> (i64, i32, i32, f32)
}

