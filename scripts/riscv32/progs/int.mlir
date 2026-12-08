module {
  // 各位宽的二元运算、比较、选择、扩展截断
  func.func @ops(%a: i32, %b: i32) -> i32 {
    %c0 = arith.constant 0 : i32
    %0 = arith.addi %a, %b : i32
    %1 = arith.subi %0, %b : i32
    %2 = arith.muli %1, %b : i32
    %3 = arith.xori %2, %a : i32
    %c7 = arith.constant 7 : i32
    %4 = arith.shli %3, %c7 : i32
    %5 = arith.shrui %4, %c7 : i32
    %6 = arith.shrsi %4, %c7 : i32
    %7 = arith.addi %5, %6 : i32
    %ab0 = arith.ori %b, %c7 : i32
    %cmax = arith.constant 2147483647 : i32
    %ab = arith.andi %ab0, %cmax : i32
    %8 = arith.divsi %7, %ab : i32
    %9 = arith.remui %7, %ab : i32
    %10 = arith.ceildivsi %a, %ab : i32
    %11 = arith.floordivsi %a, %ab : i32
    %12 = arith.ceildivui %a, %ab : i32
    %13 = arith.maxsi %8, %9 : i32
    %14 = arith.minui %10, %11 : i32
    %t8 = arith.trunci %a : i32 to i8
    %u8 = arith.trunci %ab : i32 to i8
    %s8 = arith.addi %t8, %u8 : i8
    %d8 = arith.divui %s8, %u8 : i8
    %e8 = arith.extui %d8 : i8 to i32
    %f8 = arith.extsi %s8 : i8 to i32
    %t16 = arith.trunci %a : i32 to i16
    %m16 = arith.muli %t16, %t16 : i16
    %c15 = arith.constant 15 : i16
    %sh16 = arith.andi %t16, %c15 : i16
    %r16 = arith.shrui %m16, %sh16 : i16
    %e16 = arith.extsi %r16 : i16 to i32
    %lt = arith.cmpi ult, %a, %b : i32
    %sel = arith.select %lt, %12, %13 : i32
    %lo, %hi = arith.mului_extended %a, %b : i32
    %slo, %shi = arith.mulsi_extended %a, %b : i32
    %s, %c = arith.addui_extended %a, %b : i32, i1
    %ci = arith.extui %c : i1 to i32
    %r0 = arith.addi %sel, %14 : i32
    %r1 = arith.xori %r0, %e8 : i32
    %r2 = arith.addi %r1, %f8 : i32
    %r3 = arith.xori %r2, %e16 : i32
    %r4 = arith.addi %r3, %hi : i32
    %r5 = arith.xori %r4, %shi : i32
    %r6 = arith.addi %r5, %ci : i32
    %r7 = arith.addi %r6, %lo : i32
    %r8 = arith.addi %r7, %slo : i32
    %r9 = arith.addi %r8, %s : i32
    return %r9 : i32
  }

  // scf 循环 + 调用 + index
  func.func @loop(%n: i32) -> i32 {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %z = arith.constant 0 : i32
    %ni = arith.index_cast %n : i32 to index
    %r = scf.for %i = %c0 to %ni step %c1 iter_args(%acc = %z) -> (i32) {
      %ii = arith.index_cast %i : index to i32
      %v = func.call @ops(%ii, %n) : (i32, i32) -> i32
      %two = arith.constant 2 : index
      %rem = arith.remui %i, %two : index
      %even = arith.cmpi eq, %rem, %c0 : index
      %nx = scf.if %even -> (i32) {
        %x = arith.addi %acc, %v : i32
        scf.yield %x : i32
      } else {
        %x = arith.xori %acc, %v : i32
        scf.yield %x : i32
      }
      scf.yield %nx : i32
    }
    return %r : i32
  }

  // 多路跳转、很多参数（栈上传参）
  func.func @many(%a: i32, %b: i32, %c: i32, %d: i32, %e: i32, %f: i32, %g: i32, %h: i32, %i: i32, %j: i32) -> i32 {
    %0 = arith.addi %a, %b : i32
    %1 = arith.muli %0, %c : i32
    %2 = arith.subi %1, %d : i32
    %3 = arith.xori %2, %e : i32
    %4 = arith.addi %3, %f : i32
    %5 = arith.muli %4, %g : i32
    %6 = arith.addi %5, %h : i32
    %7 = arith.subi %6, %i : i32
    %8 = arith.muli %7, %j : i32
    cf.switch %a : i32, [
      default: ^d,
      1: ^one,
      5: ^five
    ]
  ^one:
    %c100 = arith.constant 100000 : i32
    %o = arith.addi %8, %c100 : i32
    return %o : i32
  ^five:
    %k = arith.constant -77777 : i32
    %p = arith.muli %8, %k : i32
    return %p : i32
  ^d:
    return %8 : i32
  }
}
