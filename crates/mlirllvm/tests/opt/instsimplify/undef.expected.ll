
define i64 @bitcast(i64 %x) {
  ret i64 %x
}

define i64 @zext() {
  ret i64 0
}

define float @sitofp() {
  ret float 0.000000e+00
}

define <2 x i64> @sext() {
  ret <2 x i64> zeroinitializer
}

define i8 @trunc() {
  ret i8 undef
}

define double @poison() {
  ret double poison
}

define i32 @freeze_branch(i1 %c, i32 %x) {
entry:
  %b = icmp ult i32 %x, 10
  br i1 %b, label %a, label %e

a:                                                ; preds = %entry
  %r = zext i1 %b to i32
  ret i32 %r

e:                                                ; preds = %entry
  ret i32 0
}

define i128 @freeze_loop(i128 %n) {
entry:
  br label %l

l:                                                ; preds = %l, %entry
  %v = phi i128 [ 12345, %entry ], [ %q, %l ]
  %f = freeze i128 %v
  %d = udiv i128 %f, 10
  %c = icmp ult i128 %v, 10
  %q = udiv i128 %v, 100
  br i1 %c, label %x, label %l

x:                                                ; preds = %l
  ret i128 %d
}
