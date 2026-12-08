module {
  // i64 的算术、移位（常量 / 变量）、扩展截断、选择
  func.func @w(%a: i64, %b: i64, %s: i32) -> i64 {
    %0 = arith.addi %a, %b : i64
    %1 = arith.subi %0, %a : i64
    %2 = arith.muli %1, %a : i64
    %3 = arith.xori %2, %b : i64
    %c63 = arith.constant 63 : i64
    %se = arith.extui %s : i32 to i64
    %sh = arith.andi %se, %c63 : i64
    %4 = arith.shli %3, %sh : i64
    %5 = arith.shrui %3, %sh : i64
    %6 = arith.shrsi %3, %sh : i64
    %c5 = arith.constant 5 : i64
    %c40 = arith.constant 40 : i64
    %c32 = arith.constant 32 : i64
    %7 = arith.shli %a, %c5 : i64
    %8 = arith.shrsi %b, %c40 : i64
    %9 = arith.shrui %b, %c32 : i64
    %10 = arith.addi %4, %5 : i64
    %11 = arith.xori %10, %6 : i64
    %12 = arith.addi %11, %7 : i64
    %13 = arith.subi %12, %8 : i64
    %14 = arith.ori %13, %9 : i64
    %t = arith.trunci %14 : i64 to i32
    %ts = arith.extsi %t : i32 to i64
    %15 = arith.addi %14, %ts : i64
    %lt = arith.cmpi slt, %a, %b : i64
    %16 = arith.select %lt, %15, %2 : i64
    %k = arith.constant 81985529216486895 : i64
    %17 = arith.andi %16, %k : i64
    %18 = arith.addi %17, %16 : i64
    return %18 : i64
  }

  // 十种比较打包成位
  func.func @wcmp(%a: i64, %b: i64) -> i32 {
    %c0 = arith.cmpi eq, %a, %b : i64
    %c1 = arith.cmpi ne, %a, %b : i64
    %c2 = arith.cmpi slt, %a, %b : i64
    %c3 = arith.cmpi sle, %a, %b : i64
    %c4 = arith.cmpi sgt, %a, %b : i64
    %c5 = arith.cmpi sge, %a, %b : i64
    %c6 = arith.cmpi ult, %a, %b : i64
    %c7 = arith.cmpi ule, %a, %b : i64
    %c8 = arith.cmpi ugt, %a, %b : i64
    %c9 = arith.cmpi uge, %a, %b : i64
    %z0 = arith.extui %c0 : i1 to i32
    %z1 = arith.extui %c1 : i1 to i32
    %z2 = arith.extui %c2 : i1 to i32
    %z3 = arith.extui %c3 : i1 to i32
    %z4 = arith.extui %c4 : i1 to i32
    %z5 = arith.extui %c5 : i1 to i32
    %z6 = arith.extui %c6 : i1 to i32
    %z7 = arith.extui %c7 : i1 to i32
    %z8 = arith.extui %c8 : i1 to i32
    %z9 = arith.extui %c9 : i1 to i32
    %k1 = arith.constant 1 : i32
    %k2 = arith.constant 2 : i32
    %k3 = arith.constant 3 : i32
    %k4 = arith.constant 4 : i32
    %k5 = arith.constant 5 : i32
    %k6 = arith.constant 6 : i32
    %k7 = arith.constant 7 : i32
    %k8 = arith.constant 8 : i32
    %k9 = arith.constant 9 : i32
    %s1 = arith.shli %z1, %k1 : i32
    %s2 = arith.shli %z2, %k2 : i32
    %s3 = arith.shli %z3, %k3 : i32
    %s4 = arith.shli %z4, %k4 : i32
    %s5 = arith.shli %z5, %k5 : i32
    %s6 = arith.shli %z6, %k6 : i32
    %s7 = arith.shli %z7, %k7 : i32
    %s8 = arith.shli %z8, %k8 : i32
    %s9 = arith.shli %z9, %k9 : i32
    %r1 = arith.ori %z0, %s1 : i32
    %r2 = arith.ori %r1, %s2 : i32
    %r3 = arith.ori %r2, %s3 : i32
    %r4 = arith.ori %r3, %s4 : i32
    %r5 = arith.ori %r4, %s5 : i32
    %r6 = arith.ori %r5, %s6 : i32
    %r7 = arith.ori %r6, %s7 : i32
    %r8 = arith.ori %r7, %s8 : i32
    %r9 = arith.ori %r8, %s9 : i32
    return %r9 : i32
  }

  // 除法、取余（运行库）、与浮点互转、i64 在循环里当块参数
  func.func @wdiv(%a: i64, %b: i64, %x: f64) -> i64 {
    %one = arith.constant 1 : i64
    %mask = arith.constant 9223372036854775807 : i64
    %b1 = arith.ori %b, %one : i64
    %d = arith.andi %b1, %mask : i64
    %q = arith.divsi %a, %d : i64
    %r = arith.remsi %a, %d : i64
    %uq = arith.divui %a, %d : i64
    %ur = arith.remui %a, %d : i64
    %f = arith.sitofp %a : i64 to f64
    %g = arith.uitofp %b : i64 to f32
    %gf = arith.extf %g : f32 to f64
    %h = arith.addf %f, %gf : f64
    %hx = arith.addf %h, %x : f64
    %c1e15 = arith.constant 1.0e15 : f64
    %hm = arith.divf %hx, %c1e15 : f64
    %i = arith.fptosi %x : f64 to i64
    %j = arith.fptosi %hm : f64 to i64
    %s0 = arith.addi %q, %r : i64
    %s1 = arith.xori %s0, %uq : i64
    %s2 = arith.addi %s1, %ur : i64
    %s3 = arith.addi %s2, %i : i64
    %s4 = arith.xori %s3, %j : i64
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c5 = arith.constant 5 : index
    %acc = scf.for %k = %c0 to %c5 step %c1 iter_args(%v = %s4) -> (i64) {
      %m = arith.muli %v, %b1 : i64
      %n = arith.addi %m, %a : i64
      scf.yield %n : i64
    }
    return %acc : i64
  }

  memref.global "private" @wbuf : memref<4xi64> = dense<[1, -2, 81985529216486895, -81985529216486895]>

  // i64 的访存（全局、帧里）与 i64 ↔ f64 的位转换
  func.func @wmem(%a: i64, %x: f64, %i: i32) -> i64 {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c3 = arith.constant 3 : index
    %g = memref.get_global @wbuf : memref<4xi64>
    %ii = arith.index_cast %i : i32 to index
    %old = memref.load %g[%ii] : memref<4xi64>
    memref.store %a, %g[%ii] : memref<4xi64>
    %xb = arith.bitcast %x : f64 to i64
    %l = memref.alloca() : memref<2xi64>
    memref.store %xb, %l[%c1] : memref<2xi64>
    memref.store %old, %l[%c0] : memref<2xi64>
    %p = memref.load %l[%c1] : memref<2xi64>
    %q = memref.load %l[%c0] : memref<2xi64>
    %af = arith.bitcast %a : i64 to f64
    %s = arith.addf %af, %x : f64
    %sb = arith.bitcast %s : f64 to i64
    %r0 = arith.xori %p, %q : i64
    %r1 = arith.addi %r0, %sb : i64
    %e = memref.load %g[%c3] : memref<4xi64>
    %r2 = arith.subi %r1, %e : i64
    return %r2 : i64
  }
}
