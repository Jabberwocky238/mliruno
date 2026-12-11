// ---
// description: region 缺右花括号时报错，不崩溃
// features: [builtin, func, arith]
// negative:
//   phase: parse
//   message: unterminated region
// ---

func.func @f() {
  %0 = arith.constant 1 : i32
