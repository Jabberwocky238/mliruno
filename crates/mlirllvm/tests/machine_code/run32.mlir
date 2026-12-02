module {
  // a * a + b * 3, xor (a - b)
  llvm.func @poly(%a: i32, %b: i32) -> i32 {
    %c3 = llvm.mlir.constant(3 : i32) : i32
    %0 = llvm.mul %a, %a : i32
    %1 = llvm.mul %b, %c3 : i32
    %2 = llvm.add %0, %1 : i32
    %3 = llvm.sub %a, %b : i32
    %4 = llvm.xor %2, %3 : i32
    llvm.return %4 : i32
  }
  // 0 + 1 + ... + (n - 1), a loop with block arguments
  llvm.func @sum(%n: i32) -> i32 {
    %zero = llvm.mlir.constant(0 : i32) : i32
    %one = llvm.mlir.constant(1 : i32) : i32
    llvm.br ^head(%zero, %zero : i32, i32)
  ^head(%i: i32, %acc: i32):
    %more = llvm.icmp "slt" %i, %n : i32
    llvm.cond_br %more, ^body, ^done(%acc : i32)
  ^body:
    %acc2 = llvm.add %acc, %i : i32
    %i2 = llvm.add %i, %one : i32
    llvm.br ^head(%i2, %acc2 : i32, i32)
  ^done(%r: i32):
    llvm.return %r : i32
  }
  // the n-th Fibonacci number: block arguments that swap
  llvm.func @fib(%n: i32) -> i32 {
    %zero = llvm.mlir.constant(0 : i32) : i32
    %one = llvm.mlir.constant(1 : i32) : i32
    llvm.br ^head(%zero, %one, %zero : i32, i32, i32)
  ^head(%a: i32, %b: i32, %i: i32):
    %more = llvm.icmp "ult" %i, %n : i32
    llvm.cond_br %more, ^body, ^done
  ^body:
    %s = llvm.add %a, %b : i32
    %i2 = llvm.add %i, %one : i32
    llvm.br ^head(%b, %s, %i2 : i32, i32, i32)
  ^done:
    llvm.return %a : i32
  }
  // x and y swapped n times, then x - y: block arguments that are each other's (a cycle)
  llvm.func @swap(%n: i32, %x: i32, %y: i32) -> i32 {
    %zero = llvm.mlir.constant(0 : i32) : i32
    %one = llvm.mlir.constant(1 : i32) : i32
    llvm.br ^head(%x, %y, %zero : i32, i32, i32)
  ^head(%a: i32, %b: i32, %i: i32):
    %more = llvm.icmp "slt" %i, %n : i32
    llvm.cond_br %more, ^body, ^done
  ^body:
    %i2 = llvm.add %i, %one : i32
    llvm.br ^head(%b, %a, %i2 : i32, i32, i32)
  ^done:
    %r = llvm.sub %a, %b : i32
    llvm.return %r : i32
  }
  // (a / b) * 1000 + a % b, signed
  llvm.func @divs(%a: i32, %b: i32) -> i32 {
    %k = llvm.mlir.constant(1000 : i32) : i32
    %q = llvm.sdiv %a, %b : i32
    %r = llvm.srem %a, %b : i32
    %m = llvm.mul %q, %k : i32
    %s = llvm.add %m, %r : i32
    llvm.return %s : i32
  }
  // (a / b) unsigned, then (a % b) unsigned, as a * 65536 + b of two 16-bit halves
  llvm.func @divu(%a: i32, %b: i32) -> i32 {
    %k = llvm.mlir.constant(16 : i32) : i32
    %q = llvm.udiv %a, %b : i32
    %r = llvm.urem %a, %b : i32
    %h = llvm.shl %q, %k : i32
    %s = llvm.or %h, %r : i32
    llvm.return %s : i32
  }
  // (a < b) + ((a + b) >> 1) arithmetic, with a zext of the i1
  llvm.func @narrow(%a: i32, %b: i32) -> i32 {
    %c1 = llvm.mlir.constant(1 : i32) : i32
    %lt = llvm.icmp "slt" %a, %b : i32
    %z = llvm.zext %lt : i1 to i32
    %s = llvm.add %a, %b : i32
    %h = llvm.ashr %s, %c1 : i32
    %r = llvm.add %z, %h : i32
    llvm.return %r : i32
  }
  // i8: sext(a / b) - zext(a >> 1 arithmetic), and a select on a <= b unsigned
  llvm.func @bytediv(%a: i8, %b: i8) -> i32 {
    %c1 = llvm.mlir.constant(1 : i8) : i8
    %q = llvm.sdiv %a, %b : i8
    %w = llvm.sext %q : i8 to i32
    %h = llvm.ashr %a, %c1 : i8
    %z = llvm.zext %h : i8 to i32
    %d = llvm.sub %w, %z : i32
    %le = llvm.icmp "ule" %a, %b : i8
    %k = llvm.mlir.constant(100000 : i32) : i32
    %e = llvm.add %d, %k : i32
    %r = llvm.select %le, %e, %d : i1, i32
    llvm.return %r : i32
  }
  llvm.func @twice(i32) -> i32
  // twice(twice(n) + 1) + n, n live across calls
  llvm.func @calls(%n: i32) -> i32 {
    %one = llvm.mlir.constant(1 : i32) : i32
    %t = llvm.call @twice(%n) : (i32) -> i32
    %u = llvm.add %t, %one : i32
    %v = llvm.call @twice(%u) : (i32) -> i32
    %r = llvm.add %v, %n : i32
    llvm.return %r : i32
  }
  // doubles each of n cells in place, returns the old sum
  llvm.func @memory(%p: !llvm.ptr, %n: i32) -> i32 {
    %zero = llvm.mlir.constant(0 : i32) : i32
    %one = llvm.mlir.constant(1 : i32) : i32
    llvm.br ^head(%zero, %zero : i32, i32)
  ^head(%i: i32, %acc: i32):
    %more = llvm.icmp "slt" %i, %n : i32
    llvm.cond_br %more, ^body, ^done
  ^body:
    %q = llvm.getelementptr %p[%i] : (!llvm.ptr, i32) -> !llvm.ptr, i32
    %v = llvm.load %q : !llvm.ptr -> i32
    %acc2 = llvm.add %acc, %v : i32
    %d = llvm.add %v, %v : i32
    llvm.store %d, %q : i32, !llvm.ptr
    %i2 = llvm.add %i, %one : i32
    llvm.br ^head(%i2, %acc2 : i32, i32)
  ^done:
    llvm.return %acc : i32
  }
  // p[0] + p[1] as unsigned bytes; p[2] = p[0] + p[1] truncated to i8; halves at p + 4
  llvm.func @bytes(%p: !llvm.ptr) -> i32 {
    %q = llvm.getelementptr %p[1] : (!llvm.ptr) -> !llvm.ptr, i8
    %r = llvm.getelementptr %p[2] : (!llvm.ptr) -> !llvm.ptr, i8
    %a = llvm.load %p : !llvm.ptr -> i8
    %b = llvm.load %q : !llvm.ptr -> i8
    %wa = llvm.zext %a : i8 to i32
    %wb = llvm.zext %b : i8 to i32
    %s = llvm.add %wa, %wb : i32
    %t = llvm.trunc %s : i32 to i8
    llvm.store %t, %r : i8, !llvm.ptr
    %hp = llvm.getelementptr %p[2] : (!llvm.ptr) -> !llvm.ptr, i16
    %h = llvm.load %hp : !llvm.ptr -> i16
    %wh = llvm.sext %h : i16 to i32
    %u = llvm.add %s, %wh : i32
    llvm.return %u : i32
  }
  // sums 0..n through two stack cells
  llvm.func @locals(%n: i32) -> i32 {
    %zero = llvm.mlir.constant(0 : i32) : i32
    %one = llvm.mlir.constant(1 : i32) : i32
    %acc = llvm.alloca %one x i32 : (i32) -> !llvm.ptr
    %i = llvm.alloca %one x i32 : (i32) -> !llvm.ptr
    llvm.store %zero, %acc : i32, !llvm.ptr
    llvm.store %zero, %i : i32, !llvm.ptr
    llvm.br ^head
  ^head:
    %iv = llvm.load %i : !llvm.ptr -> i32
    %c = llvm.icmp "slt" %iv, %n : i32
    llvm.cond_br %c, ^body, ^done
  ^body:
    %a = llvm.load %acc : !llvm.ptr -> i32
    %a2 = llvm.add %a, %iv : i32
    llvm.store %a2, %acc : i32, !llvm.ptr
    %i2 = llvm.add %iv, %one : i32
    llvm.store %i2, %i : i32, !llvm.ptr
    llvm.br ^head
  ^done:
    %r = llvm.load %acc : !llvm.ptr -> i32
    llvm.return %r : i32
  }
  // constants past an immediate, compares of each kind
  llvm.func @consts(%a: i32) -> i32 {
    %big = llvm.mlir.constant(305419896 : i32) : i32
    %neg = llvm.mlir.constant(-2049 : i32) : i32
    %x = llvm.xor %a, %big : i32
    %y = llvm.add %x, %neg : i32
    %c1 = llvm.icmp "sge" %a, %neg : i32
    %c2 = llvm.icmp "ugt" %a, %big : i32
    %c3 = llvm.icmp "ne" %a, %big : i32
    %c4 = llvm.icmp "eq" %a, %a : i32
    %c5 = llvm.icmp "sle" %a, %big : i32
    %c6 = llvm.icmp "uge" %a, %neg : i32
    %z1 = llvm.zext %c1 : i1 to i32
    %z2 = llvm.zext %c2 : i1 to i32
    %z3 = llvm.zext %c3 : i1 to i32
    %z4 = llvm.zext %c4 : i1 to i32
    %z5 = llvm.zext %c5 : i1 to i32
    %z6 = llvm.zext %c6 : i1 to i32
    %s1 = llvm.mlir.constant(1 : i32) : i32
    %s2 = llvm.mlir.constant(2 : i32) : i32
    %s3 = llvm.mlir.constant(3 : i32) : i32
    %s4 = llvm.mlir.constant(4 : i32) : i32
    %s5 = llvm.mlir.constant(5 : i32) : i32
    %b2 = llvm.shl %z2, %s1 : i32
    %b3 = llvm.shl %z3, %s2 : i32
    %b4 = llvm.shl %z4, %s3 : i32
    %b5 = llvm.shl %z5, %s4 : i32
    %b6 = llvm.shl %z6, %s5 : i32
    %o1 = llvm.or %z1, %b2 : i32
    %o2 = llvm.or %o1, %b3 : i32
    %o3 = llvm.or %o2, %b4 : i32
    %o4 = llvm.or %o3, %b5 : i32
    %o5 = llvm.or %o4, %b6 : i32
    %k = llvm.mlir.constant(8 : i32) : i32
    %hi = llvm.shl %y, %k : i32
    %r = llvm.xor %hi, %o5 : i32
    llvm.return %r : i32
  }
}
