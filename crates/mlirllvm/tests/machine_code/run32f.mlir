module {
  // max(a, b) * 2.0 through fcmp and select
  llvm.func @fmax(%a: f64, %b: f64) -> f64 {
    %two = llvm.mlir.constant(2.000000e+00 : f64) : f64
    %gt = llvm.fcmp "ogt" %a, %b : f64
    %m = llvm.select %gt, %a, %b : i1, f64
    %r = llvm.fmul %m, %two : f64
    llvm.return %r : f64
  }
  // each predicate's bit
  llvm.func @preds(%a: f64, %b: f64) -> i32 {
    %c0 = llvm.fcmp "uno" %a, %b : f64
    %c1 = llvm.fcmp "oeq" %a, %b : f64
    %c2 = llvm.fcmp "une" %a, %b : f64
    %c3 = llvm.fcmp "olt" %a, %b : f64
    %c4 = llvm.fcmp "uge" %a, %b : f64
    %c5 = llvm.fcmp "ole" %a, %b : f64
    %c6 = llvm.fcmp "ugt" %a, %b : f64
    %c7 = llvm.fcmp "one" %a, %b : f64
    %c8 = llvm.fcmp "ord" %a, %b : f64
    %z0 = llvm.zext %c0 : i1 to i32
    %z1 = llvm.zext %c1 : i1 to i32
    %z2 = llvm.zext %c2 : i1 to i32
    %z3 = llvm.zext %c3 : i1 to i32
    %z4 = llvm.zext %c4 : i1 to i32
    %z5 = llvm.zext %c5 : i1 to i32
    %z6 = llvm.zext %c6 : i1 to i32
    %z7 = llvm.zext %c7 : i1 to i32
    %z8 = llvm.zext %c8 : i1 to i32
    %k1 = llvm.mlir.constant(1 : i32) : i32
    %k2 = llvm.mlir.constant(2 : i32) : i32
    %k3 = llvm.mlir.constant(3 : i32) : i32
    %k4 = llvm.mlir.constant(4 : i32) : i32
    %k5 = llvm.mlir.constant(5 : i32) : i32
    %k6 = llvm.mlir.constant(6 : i32) : i32
    %k7 = llvm.mlir.constant(7 : i32) : i32
    %k8 = llvm.mlir.constant(8 : i32) : i32
    %b1 = llvm.shl %z1, %k1 : i32
    %b2 = llvm.shl %z2, %k2 : i32
    %b3 = llvm.shl %z3, %k3 : i32
    %b4 = llvm.shl %z4, %k4 : i32
    %b5 = llvm.shl %z5, %k5 : i32
    %b6 = llvm.shl %z6, %k6 : i32
    %b7 = llvm.shl %z7, %k7 : i32
    %b8 = llvm.shl %z8, %k8 : i32
    %o1 = llvm.or %z0, %b1 : i32
    %o2 = llvm.or %o1, %b2 : i32
    %o3 = llvm.or %o2, %b3 : i32
    %o4 = llvm.or %o3, %b4 : i32
    %o5 = llvm.or %o4, %b5 : i32
    %o6 = llvm.or %o5, %b6 : i32
    %o7 = llvm.or %o6, %b7 : i32
    %o8 = llvm.or %o7, %b8 : i32
    llvm.return %o8 : i32
  }
  llvm.func @twice(i32) -> i32
  llvm.func @hypot(f64, f64) -> f64
  // trunc(hypot(twice(n), y) * 1000)
  llvm.func @calls(%n: i32, %y: f64) -> f64 {
    %k = llvm.mlir.constant(1.000000e+03 : f64) : f64
    %t = llvm.call @twice(%n) : (i32) -> i32
    %x = llvm.sitofp %t : i32 to f64
    %h = llvm.call @hypot(%x, %y) : (f64, f64) -> f64
    %m = llvm.fmul %h, %k : f64
    %i = llvm.fptosi %m : f64 to i32
    %r = llvm.sitofp %i : i32 to f64
    llvm.return %r : f64
  }
  // a float accumulator around a loop
  llvm.func @fsum(%n: i32, %step: f64) -> f64 {
    %zero = llvm.mlir.constant(0 : i32) : i32
    %one = llvm.mlir.constant(1 : i32) : i32
    %fz = llvm.mlir.constant(0.000000e+00 : f64) : f64
    llvm.br ^head(%zero, %fz : i32, f64)
  ^head(%i: i32, %acc: f64):
    %more = llvm.icmp "slt" %i, %n : i32
    llvm.cond_br %more, ^body, ^done
  ^body:
    %fi = llvm.sitofp %i : i32 to f64
    %m = llvm.fmul %fi, %step : f64
    %acc2 = llvm.fadd %acc, %m : f64
    %i2 = llvm.add %i, %one : i32
    llvm.br ^head(%i2, %acc2 : i32, f64)
  ^done:
    llvm.return %acc : f64
  }
  // f32: -(x * 0.5 + float(b)) as a double, b an i8; x through a cell
  llvm.func @single(%x: f32, %b: i8, %p: !llvm.ptr) -> f64 {
    %h = llvm.mlir.constant(5.000000e-01 : f32) : f32
    llvm.store %x, %p : f32, !llvm.ptr
    %y = llvm.load %p : !llvm.ptr -> f32
    %m = llvm.fmul %y, %h : f32
    %f = llvm.sitofp %b : i8 to f32
    %s = llvm.fadd %m, %f : f32
    %n = llvm.fneg %s : f32
    %d = llvm.fpext %n : f32 to f64
    llvm.return %d : f64
  }
  // (float)(a - b) as a single, with an i32 bitcast round trip
  llvm.func @narrowing(%a: f64, %b: f64) -> f32 {
    %d = llvm.fsub %a, %b : f64
    %s = llvm.fptrunc %d : f64 to f32
    %i = llvm.bitcast %s : f32 to i32
    %t = llvm.bitcast %i : i32 to f32
    llvm.return %t : f32
  }
}
