
declare void @f(i64)

define void @loop(i32 %n) {
entry:
  br label %cond

cond:                                             ; preds = %body, %entry
  %i = phi i32 [ 0, %entry ], [ %inc, %body ]
  %cmp = icmp samesign ult i32 %i, 1000
  br i1 %cmp, label %body, label %end

body:                                             ; preds = %cond
  %x = xor i32 %i, 5
  %idx = zext nneg i32 %x to i64
  call void @f(i64 %idx)
  %inc = add nuw nsw i32 %i, 7
  br label %cond

end:                                              ; preds = %cond
  ret void
}

define i32 @disjoint(i32 %x) {
entry:
  %a = shl i32 %x, 4
  %b = or disjoint i32 %a, 3
  ret i32 %b
}

define i64 @nneg(i32 %x) {
entry:
  %a = lshr i32 %x, 1
  call void @f(i64 0)
  %c = zext nneg i32 %a to i64
  call void @f(i64 %c)
  ret i64 %c
}

define i32 @nuw(i8 %x, i8 %y) {
entry:
  %a = zext i8 %x to i32
  %b = zext i8 %y to i32
  %s = add nuw nsw i32 %a, %b
  ret i32 %s
}

define i1 @known_cmp(i32 %x) {
entry:
  ret i1 true
}

define i1 @samesign(i32 %x, i32 %y) {
entry:
  %a = lshr i32 %x, 1
  %b = lshr i32 %y, 2
  %c = icmp samesign ugt i32 %a, %b
  ret i1 %c
}

define void @even(i32 %x) {
entry:
  %0 = and i32 %x, 1
  %c = icmp eq i32 %0, 0
  br i1 %c, label %a, label %b

a:                                                ; preds = %entry
  call void @f(i64 1)
  ret void

b:                                                ; preds = %entry
  call void @f(i64 2)
  ret void
}

define void @numbered(i32 %0) {
  %.not = icmp eq i32 %0, 1
  br i1 %.not, label %3, label %2

2:                                                ; preds = %1
  call void @f(i64 1)
  ret void

3:                                                ; preds = %1
  ret void
}
