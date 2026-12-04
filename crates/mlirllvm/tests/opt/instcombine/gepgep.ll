target datalayout = "e-m:e-i64:64-n32:64"

%s = type { i32, [4 x i16], i64 }

declare void @use(ptr)

define ptr @constants(ptr %p) {
  %a = getelementptr inbounds nuw i8, ptr %p, i64 32
  %b = getelementptr inbounds nuw i8, ptr %a, i64 16
  call void @use(ptr %a)
  ret ptr %b
}

define ptr @constants_flags(ptr %p) {
  %a = getelementptr inbounds i8, ptr %p, i64 32
  %b = getelementptr nuw i8, ptr %a, i64 -16
  ret ptr %b
}

define ptr @const_then_add(ptr %p, i64 %x) {
  %a = getelementptr inbounds nuw i8, ptr %p, i64 4
  %i = add nuw i64 %x, 3
  %b = getelementptr inbounds nuw i32, ptr %a, i64 %i
  ret ptr %b
}

define ptr @const_then_add_cancels(ptr %p, i64 %x) {
  %a = getelementptr i8, ptr %p, i64 -8
  %i = add i64 %x, 2
  %b = getelementptr i32, ptr %a, i64 %i
  call void @use(ptr %a)
  ret ptr %b
}

define ptr @offsets_around_variable(ptr %p, i64 %x) {
  %a = getelementptr inbounds nuw i8, ptr %p, i64 8
  %b = getelementptr inbounds nuw i8, ptr %a, i64 %x
  %c = getelementptr inbounds nuw i8, ptr %b, i64 4
  ret ptr %c
}

define ptr @select_offsets(ptr %p, i1 %c) {
  %a = getelementptr inbounds i8, ptr %p, i64 10
  %s = select i1 %c, i64 1, i64 5
  %b = getelementptr inbounds i8, ptr %a, i64 %s
  ret ptr %b
}

define ptr @indices_added(ptr %p, i64 %x) {
  %a = getelementptr inbounds [10 x i32], ptr %p, i64 %x
  %b = getelementptr inbounds [10 x i32], ptr %a, i64 0, i64 3
  ret ptr %b
}

define ptr @into_struct(ptr %p, i64 %x) {
  %a = getelementptr inbounds %s, ptr %p, i64 %x, i32 1
  %b = getelementptr inbounds [4 x i16], ptr %a, i64 0, i64 2
  ret ptr %b
}

define ptr @zero_on_shared(ptr %p, i64 %x) {
  %a = getelementptr inbounds i32, ptr %p, i64 %x
  %b = getelementptr inbounds i32, ptr %a, i64 0
  call void @use(ptr %a)
  ret ptr %b
}

define ptr @variable_twice(ptr %p, i64 %x, i64 %y) {
  %a = getelementptr inbounds i32, ptr %p, i64 %x
  %b = getelementptr inbounds i32, ptr %a, i64 %y
  ret ptr %b
}

define void @nonnull_offsets(ptr %p, i64 %x, i64 %y) {
  %f = getelementptr inbounds %s, ptr %p, i64 %x, i32 2
  call void @use(ptr %f)
  %g = getelementptr inbounds %s, ptr %p, i64 %x, i32 0
  call void @use(ptr %g)
  %o = or i64 %y, 1
  %h = getelementptr inbounds i32, ptr %p, i64 %o
  call void @use(ptr %h)
  %k = getelementptr i32, ptr %p, i64 %o
  call void @use(ptr %k)
  %z = getelementptr inbounds [0 x i32], ptr %p, i64 %o
  call void @use(ptr %z)
  ret void
}
