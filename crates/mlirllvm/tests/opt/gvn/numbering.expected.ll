
declare void @use(ptr)

define i32 @local(i32 %a, i32 %b) {
entry:
  %x = add i32 %a, %b
  %s = mul i32 %x, %x
  %c1 = icmp slt i32 %a, %b
  %z = select i1 %c1, i32 %s, i32 0
  ret i32 %s
}

define i32 @dominated(i32 %a, i32 %b, i1 %c) {
entry:
  %x = mul i32 %a, %b
  br i1 %c, label %then, label %else

then:                                             ; preds = %entry
  br label %join

else:                                             ; preds = %entry
  %z2 = xor i32 %x, 5
  br label %join

join:                                             ; preds = %else, %then
  %p = phi i32 [ %x, %then ], [ %z2, %else ]
  %t = shl i32 %a, 3
  %r = add i32 %p, %p
  %u = add i32 %r, %t
  ret i32 %u
}

define void @geps(ptr %p, i64 %i) {
entry:
  %a = getelementptr i8, ptr %p, i64 8
  %c = getelementptr i32, ptr %p, i64 %i
  %e = getelementptr [4 x i32], ptr %p, i64 1, i64 1
  call void @use(ptr %a)
  call void @use(ptr %a)
  call void @use(ptr %c)
  call void @use(ptr %c)
  call void @use(ptr %e)
  call void @use(ptr %e)
  ret void
}

define i32 @casts(i32 %a, float %f) {
entry:
  %x = zext i32 %a to i64
  %s = add i64 %x, %x
  %t = trunc i64 %s to i32
  %g = fadd float %f, 1.000000e+00
  %k = fptosi float %g to i32
  %m = add i32 %k, %k
  %n = add i32 %m, %t
  ret i32 %n
}

define i32 @loop(i32 %n, i32 %a) {
entry:
  br label %header

header:                                           ; preds = %body, %entry
  %i = phi i32 [ 0, %entry ], [ %i.next, %body ]
  %acc = phi i32 [ 0, %entry ], [ %acc.next, %body ]
  %done = icmp sge i32 %i, %n
  br i1 %done, label %exit, label %body

body:                                             ; preds = %header
  %x = mul i32 %a, %a
  %xy = add i32 %x, %x
  %acc.next = add i32 %acc, %xy
  %i.next = add i32 %i, 1
  br label %header

exit:                                             ; preds = %header
  ret i32 %acc
}
