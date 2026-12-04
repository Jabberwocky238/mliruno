
define i32 @chain(i32 %x) {
entry:
  %a = add i32 %x, 1
  %b = mul i32 %a, 2
  %c = sub i32 %b, 3
  ret i32 %c
}

define i32 @unreachable(i32 %x) {
entry:
  ret i32 %x
}

define void @self_loop() {
entry:
  ret void
}

define i32 @forward(i1 %c, i32 %x, i32 %y) {
entry:
  br i1 %c, label %a, label %b

a:                                                ; preds = %entry
  %s = add i32 %x, %y
  call void @g(i32 %s)
  br label %join

b:                                                ; preds = %entry
  call void @g(i32 %y)
  br label %join

join:                                             ; preds = %b, %a
  %p = phi i32 [ %s, %a ], [ %y, %b ]
  ret i32 %p
}

declare void @g(i32)

define i32 @numbered(i32 %0) {
  %2 = add i32 %0, 1
  ret i32 %2
}

define i32 @dup_phis(i1 %c, i32 %x, i32 %y) {
entry:
  br i1 %c, label %a, label %j

a:                                                ; preds = %entry
  call void @g(i32 %x)
  br label %j

j:                                                ; preds = %a, %entry
  %p = phi i32 [ %x, %a ], [ %y, %entry ]
  %r = add i32 %p, %p
  ret i32 %r
}
