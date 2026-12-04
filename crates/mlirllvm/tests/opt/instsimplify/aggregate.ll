define { ptr, i32 } @same_aggregate({ ptr, i32 } %a) {
  %x = extractvalue { ptr, i32 } %a, 1
  %r = insertvalue { ptr, i32 } %a, i32 %x, 1
  ret { ptr, i32 } %r
}

define { ptr, i32 } @into_poison({ ptr, i32 } %a) {
  %x = extractvalue { ptr, i32 } %a, 0
  %r = insertvalue { ptr, i32 } poison, ptr %x, 0
  ret { ptr, i32 } %r
}

define { ptr, i32 } @other_aggregate({ ptr, i32 } %a, { ptr, i32 } %b) {
  %x = extractvalue { ptr, i32 } %a, 1
  %r = insertvalue { ptr, i32 } %b, i32 %x, 1
  ret { ptr, i32 } %r
}

define { i32, i32 } @other_index({ i32, i32 } %a) {
  %x = extractvalue { i32, i32 } %a, 0
  %r = insertvalue { i32, i32 } %a, i32 %x, 1
  ret { i32, i32 } %r
}

define { i32, i32 } @other_type({ i32, i32, i32 } %a, { i32, i32 } %b) {
  %x = extractvalue { i32, i32, i32 } %a, 1
  %r = insertvalue { i32, i32 } poison, i32 %x, 1
  ret { i32, i32 } %r
}
