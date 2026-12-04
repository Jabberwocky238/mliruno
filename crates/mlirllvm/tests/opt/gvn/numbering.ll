declare void @use(ptr)

define i32 @local(i32 %a, i32 %b) {
entry:
  %x = add nsw i32 %a, %b
  %y = add i32 %b, %a
  %s = mul i32 %x, %y
  %c1 = icmp slt i32 %a, %b
  %c2 = icmp sgt i32 %b, %a
  %z = select i1 %c1, i32 %s, i32 0
  %w = select i1 %c2, i32 %s, i32 0
  %d = sub i32 %z, %w
  %r = add i32 %d, %s
  ret i32 %r
}

define i32 @dominated(i32 %a, i32 %b, i1 %c) {
entry:
  %x = mul i32 %a, %b
  br i1 %c, label %then, label %else

then:
  %y = mul nuw i32 %b, %a
  br label %join

else:
  %z = mul i32 %a, %b
  %z2 = xor i32 %z, 5
  br label %join

join:
  %p = phi i32 [ %y, %then ], [ %z2, %else ]
  %q = phi i32 [ %y, %then ], [ %z2, %else ]
  %t = shl i32 %a, 3
  %r = add i32 %p, %q
  %u = add i32 %r, %t
  ret i32 %u
}

define void @geps(ptr %p, i64 %i) {
entry:
  %a = getelementptr i8, ptr %p, i64 8
  %b = getelementptr i32, ptr %p, i64 2
  %c = getelementptr inbounds i32, ptr %p, i64 %i
  %d = getelementptr i32, ptr %p, i64 %i
  %e = getelementptr [4 x i32], ptr %p, i64 1, i64 1
  %f = getelementptr i8, ptr %p, i64 20
  call void @use(ptr %a)
  call void @use(ptr %b)
  call void @use(ptr %c)
  call void @use(ptr %d)
  call void @use(ptr %e)
  call void @use(ptr %f)
  ret void
}

define i32 @casts(i32 %a, float %f) {
entry:
  %x = zext i32 %a to i64
  %y = zext nneg i32 %a to i64
  %s = add i64 %x, %y
  %t = trunc i64 %s to i32
  %g = fadd fast float %f, 1.0
  %h = fadd float 1.0, %f
  %k = fptosi float %g to i32
  %l = fptosi float %h to i32
  %m = add i32 %k, %l
  %n = add i32 %m, %t
  ret i32 %n
}

define i32 @loop(i32 %n, i32 %a) {
entry:
  br label %header

header:
  %i = phi i32 [ 0, %entry ], [ %i.next, %body ]
  %acc = phi i32 [ 0, %entry ], [ %acc.next, %body ]
  %done = icmp sge i32 %i, %n
  br i1 %done, label %exit, label %body

body:
  %x = mul i32 %a, %a
  %y = mul i32 %a, %a
  %xy = add i32 %x, %y
  %acc.next = add i32 %acc, %xy
  %i.next = add i32 %i, 1
  br label %header

exit:
  ret i32 %acc
}
