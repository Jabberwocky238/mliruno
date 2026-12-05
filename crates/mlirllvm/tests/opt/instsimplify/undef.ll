; Casts of undef: zero where the result is bounded (an extension, an integer made a float), else
; undef; of poison, poison. A freeze goes where its operand is never undef nor poison (a branch
; on it dominates), stays where only poison is ruled out (a compare of it is branched on, or a
; loop's phi made of it).

define i64 @bitcast(i64 %x) {
  %1 = bitcast double undef to i64
  %2 = and i64 %1, -4294967296
  %3 = or i64 %2, %x
  ret i64 %3
}

define i64 @zext() {
  %1 = zext i32 undef to i64
  ret i64 %1
}

define float @sitofp() {
  %1 = sitofp i32 undef to float
  ret float %1
}

define <2 x i64> @sext() {
  %1 = sext <2 x i32> undef to <2 x i64>
  ret <2 x i64> %1
}

define i8 @trunc() {
  %1 = trunc i32 undef to i8
  ret i8 %1
}

define double @poison() {
  %1 = bitcast i64 poison to double
  ret double %1
}

define i32 @freeze_branch(i1 %c, i32 %x) {
entry:
  %b = icmp ult i32 %x, 10
  br i1 %b, label %a, label %e

a:
  %f = freeze i1 %b
  %r = zext i1 %f to i32
  ret i32 %r

e:
  ret i32 0
}

define i128 @freeze_loop(i128 %n) {
entry:
  br label %l

l:
  %v = phi i128 [ 12345, %entry ], [ %q, %l ]
  %f = freeze i128 %v
  %d = udiv i128 %f, 10
  %c = icmp ult i128 %v, 10
  %q = udiv i128 %v, 100
  br i1 %c, label %x, label %l

x:
  ret i128 %d
}
