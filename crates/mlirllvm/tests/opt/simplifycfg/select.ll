define i32 @diamond(i1 %c, i32 %a, i32 %b) {
entry:
  br i1 %c, label %then, label %else

then:
  %x = add i32 %a, 1
  br label %join

else:
  %y = mul i32 %b, 3
  br label %join

join:
  %r = phi i32 [ %x, %then ], [ %y, %else ]
  ret i32 %r
}

define i32 @triangle(i32 %a, i32 %b) {
entry:
  %c = icmp slt i32 %a, %b
  br i1 %c, label %then, label %join

then:
  %x = sub i32 %b, %a
  br label %join

join:
  %r = phi i32 [ %x, %then ], [ 0, %entry ]
  ret i32 %r
}

define i32 @two_phis(i32 %a, i32 %b) {
entry:
  %c = icmp ugt i32 %a, %b
  br i1 %c, label %join, label %else

else:
  br label %join

join:
  %p = phi i32 [ %a, %entry ], [ %b, %else ]
  %q = phi i32 [ %b, %entry ], [ %a, %else ]
  %s = sub i32 %p, %q
  ret i32 %s
}

define i32 @too_costly(i1 %c, i32 %a) {
entry:
  br i1 %c, label %then, label %join

then:
  %x1 = mul i32 %a, %a
  %x2 = mul i32 %x1, %a
  %x3 = mul i32 %x2, %a
  %x4 = mul i32 %x3, %a
  %x5 = mul i32 %x4, %a
  br label %join

join:
  %r = phi i32 [ %x5, %then ], [ %a, %entry ]
  ret i32 %r
}

define i32 @divides(i1 %c, i32 %a, i32 %b) {
entry:
  br i1 %c, label %then, label %join

then:
  %x = udiv i32 %a, %b
  %y = sdiv i32 %a, 7
  %z = add i32 %x, %y
  br label %join

join:
  %r = phi i32 [ %z, %then ], [ 0, %entry ]
  ret i32 %r
}

define i32 @safe_divide(i1 %c, i32 %a) {
entry:
  br i1 %c, label %then, label %join

then:
  %y = sdiv i32 %a, 7
  br label %join

join:
  %r = phi i32 [ %y, %then ], [ 0, %entry ]
  ret i32 %r
}

define i32 @loads(i1 %c, ptr %p) {
entry:
  br i1 %c, label %then, label %join

then:
  %v = load i32, ptr %p, align 4
  br label %join

join:
  %r = phi i32 [ %v, %then ], [ 0, %entry ]
  ret i32 %r
}

define i1 @eq_and(i32 %a, i32 %b, i1 %d) {
entry:
  br i1 %d, label %then, label %join

then:
  %e = icmp eq i32 %a, %b
  %x = and i1 %e, %d
  br label %join

join:
  %r = phi i1 [ %x, %then ], [ false, %entry ]
  ret i1 %r
}

define float @fp(i1 %c, float %a, float %b) {
entry:
  br i1 %c, label %then, label %else

then:
  %x = fadd float %a, %b
  br label %join

else:
  %y = fmul float %a, %b
  br label %join

join:
  %r = phi nnan float [ %x, %then ], [ %y, %else ]
  ret float %r
}
