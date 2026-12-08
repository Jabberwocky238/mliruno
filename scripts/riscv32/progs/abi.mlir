module {
  func.func private @ext_mix(i32, f64, i64, f32, i32, f64, i64, f32, i32, f64, i64, f32, f64, f64, f64, f64, f64, i64) -> f64

  // 很多参数：整数 / 浮点寄存器用完、i64 跨 a7 与栈、栈上的 f64 / i64 对齐；各 ABI 下浮点走不同的地方
  func.func @mix(%a: i32, %x: f64, %p: i64, %s: f32, %b: i32, %y: f64, %q: i64, %t: f32,
                 %c: i32, %z: f64, %r: i64, %u: f32, %w0: f64, %w1: f64, %w2: f64, %w3: f64, %w4: f64, %last: i64) -> f64 {
    %ai = arith.sitofp %a : i32 to f64
    %bi = arith.sitofp %b : i32 to f64
    %ci = arith.sitofp %c : i32 to f64
    %pi = arith.sitofp %p : i64 to f64
    %qi = arith.sitofp %q : i64 to f64
    %ri = arith.sitofp %r : i64 to f64
    %li = arith.sitofp %last : i64 to f64
    %se = arith.extf %s : f32 to f64
    %te = arith.extf %t : f32 to f64
    %ue = arith.extf %u : f32 to f64
    %0 = arith.addf %ai, %x : f64
    %1 = arith.mulf %0, %pi : f64
    %2 = arith.addf %1, %se : f64
    %3 = arith.subf %2, %bi : f64
    %4 = arith.addf %3, %y : f64
    %5 = arith.addf %4, %qi : f64
    %6 = arith.mulf %5, %te : f64
    %7 = arith.addf %6, %ci : f64
    %8 = arith.subf %7, %z : f64
    %9 = arith.addf %8, %ri : f64
    %10 = arith.addf %9, %ue : f64
    %11 = arith.addf %10, %w0 : f64
    %12 = arith.subf %11, %w1 : f64
    %13 = arith.addf %12, %w2 : f64
    %14 = arith.mulf %13, %w3 : f64
    %15 = arith.addf %14, %w4 : f64
    %16 = arith.addf %15, %li : f64
    return %16 : f64
  }

  // 反过来调 C：实参按同样的约定放
  func.func @call_mix(%k: i32, %x: f64) -> f64 {
    %c1 = arith.constant 1 : i32
    %c2 = arith.constant 2 : i32
    %p = arith.constant 4294967301 : i64
    %q = arith.constant -77 : i64
    %r = arith.constant 81985529216486895 : i64
    %s = arith.constant 1.5 : f32
    %t = arith.constant -0.25 : f32
    %u = arith.constant 3.0 : f32
    %y = arith.constant 2.5 : f64
    %k1 = arith.addi %k, %c1 : i32
    %k2 = arith.muli %k, %c2 : i32
    %ke = arith.extsi %k : i32 to i64
    %last = arith.addi %ke, %r : i64
    %v = func.call @ext_mix(%k, %x, %p, %s, %k1, %y, %q, %t, %k2, %x, %r, %u, %y, %x, %y, %x, %y, %last)
        : (i32, f64, i64, f32, i32, f64, i64, f32, i32, f64, i64, f32, f64, f64, f64, f64, f64, i64) -> f64
    %w = arith.addf %v, %x : f64
    return %w : f64
  }

  // 返回 i64 / f32
  func.func @ret64(%a: i64, %b: f32) -> i64 {
    %bi = arith.fptosi %b : f32 to i64
    %r = arith.addi %a, %bi : i64
    return %r : i64
  }
}
