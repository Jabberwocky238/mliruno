
declare void @use(ptr)

define i32 @pair(i32 %a, i32 %b, i1 %c) {
entry:
  br i1 %c, label %t, label %j

t:                                                ; preds = %entry
  br label %j

j:                                                ; preds = %t, %entry
  %p.sroa.2.0 = phi i32 [ 7, %t ], [ %b, %entry ]
  %s = add i32 %a, %p.sroa.2.0
  ret i32 %s
}

define i32 @array(i32 %a) {
entry:
  %s = add i32 3, %a
  %r = mul i32 %s, 4
  ret i32 %r
}

define i32 @scalars(i32 %a, i1 %c) {
entry:
  br i1 %c, label %t, label %j

t:                                                ; preds = %entry
  br label %j

j:                                                ; preds = %t, %entry
  %x.0 = phi i32 [ 1, %t ], [ %a, %entry ]
  %y.0 = phi i32 [ %a, %t ], [ 0, %entry ]
  %s = sub i32 %x.0, %y.0
  ret i32 %s
}

define float @named(i32 %n, float %f, ptr %q) {
entry:
  br label %loop

loop:                                             ; preds = %loop, %entry
  %s.sroa.0.0 = phi float [ %f, %entry ], [ %acc2, %loop ]
  %i.0 = phi i32 [ 0, %entry ], [ %iv2, %loop ]
  %acc2 = fadd float %s.sroa.0.0, 1.000000e+00
  %iv2 = add i32 %i.0, 1
  %done = icmp sge i32 %iv2, %n
  br i1 %done, label %exit, label %loop

exit:                                             ; preds = %loop
  store float %acc2, ptr %q, align 4
  ret float %acc2
}

define i32 @escaped(i32 %a) {
entry:
  %x = alloca { i32, i32 }, align 4
  store i32 %a, ptr %x, align 4
  call void @use(ptr %x)
  %l = load i32, ptr %x, align 4
  %s = add i32 %l, %a
  ret i32 %s
}

define i32 @unnamed(i32 %a) {
entry:
  %0 = add i32 %a, undef
  ret i32 %0
}
