define i32 @masked(i32 %x) {
entry:
  %a = and i32 %x, 255
  %b = add i32 %a, 1
  %c = zext i32 %a to i64
  %d = trunc i32 %a to i8
  %e = sext i32 %a to i64
  %f = ashr i32 %a, 2
  %g = sdiv i32 %a, 3
  %h = and i32 %a, 1023
  %s = add i64 %c, %e
  %t = trunc i64 %s to i32
  %u = add i32 %t, %f
  %v = add i32 %u, %g
  %w = add i32 %v, %h
  %z = zext i8 %d to i32
  %r = add i32 %w, %z
  ret i32 %r
}

define i8 @small(i1 %p) {
entry:
  br i1 %p, label %a, label %b

a:
  br label %join

b:
  br label %join

join:
  %v = phi i8 [ 3, %a ], [ 9, %b ]
  %w = mul i8 %v, 2
  ret i8 %w
}

define i32 @minmax(i32 %x) {
entry:
  %a = call i32 @llvm.umin.i32(i32 %x, i32 100)
  %b = icmp ult i32 %a, 101
  %c = zext i1 %b to i32
  %d = add i32 %a, %c
  ret i32 %d
}

declare i32 @llvm.umin.i32(i32, i32)
