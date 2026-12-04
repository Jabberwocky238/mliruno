
define i32 @diamond(i1 %c, i32 %a, i32 %b) {
entry:
  %x = add i32 %a, 1
  %y = mul i32 %b, 3
  %r = select i1 %c, i32 %x, i32 %y
  ret i32 %r
}

define i32 @triangle(i32 %a, i32 %b) {
entry:
  %c = icmp slt i32 %a, %b
  %x = sub i32 %b, %a
  %spec.select = select i1 %c, i32 %x, i32 0
  ret i32 %spec.select
}

define i32 @two_phis(i32 %a, i32 %b) {
entry:
  %c = icmp ugt i32 %a, %b
  %spec.select = select i1 %c, i32 %a, i32 %b
  %spec.select1 = select i1 %c, i32 %b, i32 %a
  %s = sub i32 %spec.select, %spec.select1
  ret i32 %s
}

define i32 @too_costly(i1 %c, i32 %a) {
entry:
  br i1 %c, label %then, label %join

then:                                             ; preds = %entry
  %x1 = mul i32 %a, %a
  %x2 = mul i32 %x1, %a
  %x3 = mul i32 %x2, %a
  %x4 = mul i32 %x3, %a
  %x5 = mul i32 %x4, %a
  br label %join

join:                                             ; preds = %then, %entry
  %r = phi i32 [ %x5, %then ], [ %a, %entry ]
  ret i32 %r
}

define i32 @divides(i1 %c, i32 %a, i32 %b) {
entry:
  br i1 %c, label %then, label %join

then:                                             ; preds = %entry
  %x = udiv i32 %a, %b
  %y = sdiv i32 %a, 7
  %z = add i32 %x, %y
  br label %join

join:                                             ; preds = %then, %entry
  %r = phi i32 [ %z, %then ], [ 0, %entry ]
  ret i32 %r
}

define i32 @safe_divide(i1 %c, i32 %a) {
entry:
  %y = sdiv i32 %a, 7
  %r = select i1 %c, i32 %y, i32 0
  ret i32 %r
}

define i32 @loads(i1 %c, ptr %p) {
entry:
  br i1 %c, label %then, label %join

then:                                             ; preds = %entry
  %v = load i32, ptr %p, align 4
  br label %join

join:                                             ; preds = %then, %entry
  %r = phi i32 [ %v, %then ], [ 0, %entry ]
  ret i32 %r
}

define i1 @eq_and(i32 %a, i32 %b, i1 %d) {
entry:
  br i1 %d, label %then, label %join

then:                                             ; preds = %entry
  %e = icmp eq i32 %a, %b
  %x = and i1 %e, %d
  br label %join

join:                                             ; preds = %then, %entry
  %r = phi i1 [ %x, %then ], [ false, %entry ]
  ret i1 %r
}

define float @fp(i1 %c, float %a, float %b) {
entry:
  %x = fadd float %a, %b
  %y = fmul float %a, %b
  %r = select nnan i1 %c, float %x, float %y
  ret float %r
}
