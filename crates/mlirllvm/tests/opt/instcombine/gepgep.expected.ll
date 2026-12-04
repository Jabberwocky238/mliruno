target datalayout = "e-m:e-i64:64-n32:64"

declare void @use(ptr)

define ptr @constants(ptr %p) {
  %a = getelementptr inbounds nuw i8, ptr %p, i64 32
  %b = getelementptr inbounds nuw i8, ptr %p, i64 48
  call void @use(ptr nonnull %a)
  ret ptr %b
}

define ptr @constants_flags(ptr %p) {
  %b = getelementptr nuw i8, ptr %p, i64 16
  ret ptr %b
}

define ptr @const_then_add(ptr %p, i64 %x) {
  %1 = getelementptr inbounds nuw i8, ptr %p, i64 16
  %b = getelementptr inbounds nuw [4 x i8], ptr %1, i64 %x
  ret ptr %b
}

define ptr @const_then_add_cancels(ptr %p, i64 %x) {
  %a = getelementptr i8, ptr %p, i64 -8
  %b = getelementptr [4 x i8], ptr %p, i64 %x
  call void @use(ptr %a)
  ret ptr %b
}

define ptr @offsets_around_variable(ptr %p, i64 %x) {
  %b = getelementptr inbounds nuw i8, ptr %p, i64 %x
  %c = getelementptr inbounds nuw i8, ptr %b, i64 12
  ret ptr %c
}

define ptr @select_offsets(ptr %p, i1 %c) {
  %1 = select i1 %c, i64 11, i64 15
  %b = getelementptr inbounds nuw i8, ptr %p, i64 %1
  ret ptr %b
}

define ptr @indices_added(ptr %p, i64 %x) {
  %a = getelementptr inbounds [40 x i8], ptr %p, i64 %x
  %b = getelementptr inbounds nuw i8, ptr %a, i64 12
  ret ptr %b
}

define ptr @into_struct(ptr %p, i64 %x) {
  %a.split = getelementptr inbounds [24 x i8], ptr %p, i64 %x
  %b = getelementptr inbounds nuw i8, ptr %a.split, i64 8
  ret ptr %b
}

define ptr @zero_on_shared(ptr %p, i64 %x) {
  %a = getelementptr inbounds [4 x i8], ptr %p, i64 %x
  call void @use(ptr %a)
  ret ptr %a
}

define ptr @variable_twice(ptr %p, i64 %x, i64 %y) {
  %a = getelementptr inbounds [4 x i8], ptr %p, i64 %x
  %b = getelementptr inbounds [4 x i8], ptr %a, i64 %y
  ret ptr %b
}

define void @nonnull_offsets(ptr %p, i64 %x, i64 %y) {
  %f.split = getelementptr inbounds [24 x i8], ptr %p, i64 %x
  %f = getelementptr inbounds nuw i8, ptr %f.split, i64 16
  call void @use(ptr nonnull %f)
  %g = getelementptr inbounds [24 x i8], ptr %p, i64 %x
  call void @use(ptr %g)
  %o = or i64 %y, 1
  %h = getelementptr inbounds [4 x i8], ptr %p, i64 %o
  call void @use(ptr nonnull %h)
  %k = getelementptr [4 x i8], ptr %p, i64 %o
  call void @use(ptr %k)
  call void @use(ptr %p)
  ret void
}
