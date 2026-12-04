
declare void @use(i32)

define i32 @consts(i1 %c) {
entry:
  br i1 %c, label %a, label %b

a:                                                ; preds = %entry
  br label %j

b:                                                ; preds = %entry
  br label %j

j:                                                ; preds = %b, %a
  %p = phi i32 [ 8, %a ], [ 17, %b ]
  ret i32 %p
}

define i32 @one_moved(i1 %c, i32 %x) {
entry:
  br i1 %c, label %a, label %b

a:                                                ; preds = %entry
  br label %j

b:                                                ; preds = %entry
  %0 = xor i32 %x, 5
  br label %j

j:                                                ; preds = %b, %a
  %p = phi i32 [ 6, %a ], [ %0, %b ]
  ret i32 %p
}

define i32 @two_unsimplified(i1 %c, i32 %x, i32 %y) {
entry:
  br i1 %c, label %a, label %b

a:                                                ; preds = %entry
  br label %j

b:                                                ; preds = %entry
  br label %j

j:                                                ; preds = %b, %a
  %p = phi i32 [ %y, %a ], [ %x, %b ]
  %r = or i32 %p, 5
  ret i32 %r
}

define i32 @identical_users(i1 %c) {
entry:
  br i1 %c, label %a, label %b

a:                                                ; preds = %entry
  br label %j

b:                                                ; preds = %entry
  br label %j

j:                                                ; preds = %b, %a
  %p = phi i32 [ 2, %a ], [ 4, %b ]
  call void @use(i32 %p)
  ret i32 %p
}

define i32 @loop_flag(ptr %p, i32 %n) {
entry:
  br label %l

l:                                                ; preds = %l, %entry
  %i = phi i32 [ 0, %entry ], [ %i1, %l ]
  %f = phi i32 [ 1, %entry ], [ %g, %l ]
  %v = load i32, ptr %p, align 4
  %c.not = icmp sgt i32 %v, %n
  %g = select i1 %c.not, i32 0, i32 %f
  %i1 = add i32 %i, 1
  %e = icmp eq i32 %i1, 100
  br i1 %e, label %x, label %l

x:                                                ; preds = %l
  ret i32 %g
}

define void @select_phi_known(ptr %p, i32 %n) {
entry:
  br label %l

l:                                                ; preds = %l, %entry
  %a = phi i32 [ 1, %entry ], [ %sa, %l ]
  %v = load i32, ptr %p, align 4
  %c = icmp sgt i32 %v, %n
  %sa = select i1 %c, i32 0, i32 %a
  %e = icmp eq i32 %v, 0
  br i1 %e, label %x, label %l

x:                                                ; preds = %l
  store i32 0, ptr %p, align 4
  ret void
}
