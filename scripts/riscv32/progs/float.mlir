module {
  func.func @fd(%x: f64, %y: f64, %n: i32) -> f64 {
    %c = arith.constant 0.1 : f64
    %k = arith.constant 2.5 : f64
    %big = arith.constant 1.0e300 : f64
    %0 = arith.addf %x, %c : f64
    %1 = arith.mulf %0, %y : f64
    %2 = arith.divf %1, %k : f64
    %3 = arith.subf %2, %x : f64
    %4 = arith.negf %3 : f64
    %5 = arith.maximumf %4, %y : f64
    %6 = arith.minnumf %5, %big : f64
    %nf = arith.sitofp %n : i32 to f64
    %7 = arith.addf %6, %nf : f64
    %lt = arith.cmpf olt, %7, %x : f64
    %8 = arith.select %lt, %7, %x : f64
    %ui = arith.uitofp %n : i32 to f64
    %9 = arith.addf %8, %ui : f64
    return %9 : f64
  }

  func.func @fs(%x: f32, %y: f32) -> f32 {
    %c = arith.constant 0.3 : f32
    %0 = arith.mulf %x, %c : f32
    %1 = arith.addf %0, %y : f32
    %2 = arith.minimumf %1, %x : f32
    %d = arith.extf %2 : f32 to f64
    %e = arith.constant 1.0e-3 : f64
    %s = arith.addf %d, %e : f64
    %t = arith.truncf %s : f64 to f32
    %ge = arith.cmpf uge, %t, %y : f32
    %r = arith.select %ge, %t, %y : f32
    return %r : f32
  }

  func.func @toint(%x: f64, %y: f32) -> i32 {
    %a = arith.fptosi %x : f64 to i32
    %b = arith.fptoui %y : f32 to i32
    %c = arith.fptosi %y : f32 to i16
    %ce = arith.extsi %c : i16 to i32
    %s = arith.addi %a, %b : i32
    %r = arith.xori %s, %ce : i32
    %u = arith.cmpf uno, %x, %x : f64
    %ui = arith.extui %u : i1 to i32
    %r2 = arith.addi %r, %ui : i32
    return %r2 : i32
  }
}
