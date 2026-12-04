define i1 @cmps(i32 %x, i1 %b) {
entry:
  %a = icmp eq i32 %x, %x
  %c = icmp ult i32 %x, 0
  %d = icmp sgt i32 %x, 2147483647
  %e = icmp uge i32 %x, 0
  %f = icmp ne i1 %b, false
  %g = icmp eq i1 %b, true
  %h = icmp slt i32 %x, %x
  %i = icmp ugt i32 0, %x
  %r1 = and i1 %a, %e
  %r2 = or i1 %c, %d
  %r3 = xor i1 %r1, %r2
  %r4 = and i1 %r3, %f
  %r5 = and i1 %r4, %g
  %r6 = or i1 %r5, %h
  %r7 = or i1 %r6, %i
  ret i1 %r7
}

define i32 @selects(i1 %c, i32 %x, i32 %y) {
entry:
  %a = select i1 true, i32 %x, i32 %y
  %b = select i1 false, i32 %x, i32 %y
  %d = select i1 %c, i32 %x, i32 %x
  %e = select i1 %c, i32 poison, i32 %y
  %s = add i32 %a, %b
  %t = add i32 %s, %d
  %u = add i32 %t, %e
  ret i32 %u
}

define i1 @select_bool(i1 %c) {
entry:
  %a = select i1 %c, i1 true, i1 false
  ret i1 %a
}

define i32 @casts(i32 %x, i8 %y) {
entry:
  %z = zext i32 %x to i64
  %t = trunc i64 %z to i32
  %b = bitcast i32 %t to i32
  %s = sext i8 %y to i32
  %u = trunc i32 %s to i8
  %w = zext i8 %u to i32
  %r = add i32 %b, %w
  ret i32 %r
}

define ptr @geps(ptr %p) {
entry:
  %a = getelementptr i32, ptr %p, i64 0
  %b = getelementptr inbounds { i32, i32 }, ptr %a, i64 0, i32 0
  ret ptr %b
}

define i32 @extract(i32 %x, i32 %y) {
entry:
  %a = insertvalue { i32, i32 } poison, i32 %x, 0
  %b = insertvalue { i32, i32 } %a, i32 %y, 1
  %c = extractvalue { i32, i32 } %b, 0
  %d = extractvalue { i32, i32 } %b, 1
  %e = add i32 %c, %d
  ret i32 %e
}

define i32 @freeze(i32 noundef %x) {
entry:
  %f = freeze i32 %x
  %g = freeze i32 7
  %r = add i32 %f, %g
  ret i32 %r
}
