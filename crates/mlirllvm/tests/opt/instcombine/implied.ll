; icmp of a udiv or an add with constants, nuw of a sub from the dominating condition, nonnull
; from dominating conditions and of a select, the sign of an add nsw's known bits.

define i1 @udiv_eq0(i128 %x) {
  %d = udiv i128 %x, 10
  %c = icmp eq i128 %d, 0
  ret i1 %c
}

define i1 @udiv_ne3(i32 %x) {
  %d = udiv i32 %x, 10
  %c = icmp ne i32 %d, 3
  ret i1 %c
}

define i1 @udiv_ult(i32 %x) {
  %d = udiv i32 %x, 7
  %c = icmp ult i32 %d, 4
  ret i1 %c
}

define i1 @udiv_ugt(i32 %x) {
  %d = udiv i32 %x, 7
  %c = icmp ugt i32 %d, 4
  ret i1 %c
}

define i1 @add_nsw_slt(i32 %x) {
  %a = add nsw i32 %x, 3
  %c = icmp slt i32 %a, 100
  ret i1 %c
}

define i1 @add_nuw_ult(i32 %x) {
  %a = add nuw i32 %x, 3
  %c = icmp ult i32 %a, 100
  ret i1 %c
}

define i32 @sub_nuw_dom(i32 %x) {
entry:
  %c = icmp ult i32 %x, 24
  br i1 %c, label %then, label %else

then:
  %s = sub i32 23, %x
  ret i32 %s

else:
  ret i32 0
}

declare void @use(ptr)

define void @nonnull_dom(ptr %p) {
entry:
  %c = icmp eq ptr %p, null
  br i1 %c, label %done, label %then

then:
  call void @use(ptr %p)
  br label %done

done:
  ret void
}

define void @nonnull_load(ptr %p) {
  %v = load i32, ptr %p, align 4
  call void @use(ptr %p)
  ret void
}

@a = global i32 0
@b = global i32 0

define void @nonnull_select(i1 %c) {
  %s = select i1 %c, ptr @a, ptr @b
  call void @use(ptr %s)
  ret void
}

define i64 @add_nsw_sign(i32 %n) {
entry:
  br label %loop

loop:
  %i = phi i32 [ 0, %entry ], [ %j, %loop ]
  %j = add nsw i32 %i, 1
  %e = sext i32 %j to i64
  %c = icmp slt i32 %j, %n
  br i1 %c, label %loop, label %exit

exit:
  ret i64 %e
}
