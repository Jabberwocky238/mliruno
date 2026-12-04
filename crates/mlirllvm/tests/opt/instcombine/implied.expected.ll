
@a = global i32 0
@b = global i32 0

define i1 @udiv_eq0(i128 %x) {
  %c = icmp ult i128 %x, 10
  ret i1 %c
}

define i1 @udiv_ne3(i32 %x) {
  %1 = add i32 %x, -40
  %c = icmp ult i32 %1, -10
  ret i1 %c
}

define i1 @udiv_ult(i32 %x) {
  %c = icmp ult i32 %x, 28
  ret i1 %c
}

define i1 @udiv_ugt(i32 %x) {
  %c = icmp ugt i32 %x, 34
  ret i1 %c
}

define i1 @add_nsw_slt(i32 %x) {
  %c = icmp slt i32 %x, 97
  ret i1 %c
}

define i1 @add_nuw_ult(i32 %x) {
  %c = icmp ult i32 %x, 97
  ret i1 %c
}

define i32 @sub_nuw_dom(i32 %x) {
entry:
  %c = icmp ult i32 %x, 24
  br i1 %c, label %then, label %else

then:                                             ; preds = %entry
  %s = sub nuw nsw i32 23, %x
  ret i32 %s

else:                                             ; preds = %entry
  ret i32 0
}

declare void @use(ptr)

define void @nonnull_dom(ptr %p) {
entry:
  %c = icmp eq ptr %p, null
  br i1 %c, label %done, label %then

then:                                             ; preds = %entry
  call void @use(ptr nonnull %p)
  br label %done

done:                                             ; preds = %then, %entry
  ret void
}

define void @nonnull_load(ptr %p) {
  call void @use(ptr %p)
  ret void
}

define void @nonnull_select(i1 %c) {
  %s = select i1 %c, ptr @a, ptr @b
  call void @use(ptr nonnull %s)
  ret void
}

define i64 @add_nsw_sign(i32 %n) {
entry:
  br label %loop

loop:                                             ; preds = %loop, %entry
  %i = phi i32 [ 0, %entry ], [ %j, %loop ]
  %j = add nuw nsw i32 %i, 1
  %c = icmp slt i32 %j, %n
  br i1 %c, label %loop, label %exit

exit:                                             ; preds = %loop
  %e = zext nneg i32 %j to i64
  ret i64 %e
}
