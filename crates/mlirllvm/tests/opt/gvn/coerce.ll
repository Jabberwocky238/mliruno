target datalayout = "e-m:o-i64:64-i128:128-n32:64-S128"

declare void @use(ptr)

define i8 @byte_of_vector(ptr %p) {
  %a = alloca [64 x i8], align 16
  call void @use(ptr %a)
  %q = getelementptr inbounds i8, ptr %a, i64 16
  store <16 x i8> <i8 0, i8 1, i8 2, i8 3, i8 4, i8 5, i8 6, i8 7, i8 8, i8 9, i8 10, i8 11, i8 12, i8 13, i8 14, i8 15>, ptr %q, align 1
  %r = getelementptr inbounds i8, ptr %a, i64 21
  %v = load i8, ptr %r, align 1
  ret i8 %v
}

define i16 @half_of_int(ptr %p, i32 %x) {
  store i32 %x, ptr %p, align 4
  %q = getelementptr inbounds i8, ptr %p, i64 2
  %v = load i16, ptr %q, align 2
  ret i16 %v
}

define float @float_of_int(ptr %p) {
  store i64 4607182418800017408, ptr %p, align 8
  %q = getelementptr inbounds i8, ptr %p, i64 4
  %v = load float, ptr %q, align 4
  ret float %v
}

define i32 @not_covered(ptr %p, i32 %x) {
  store i32 %x, ptr %p, align 4
  %q = getelementptr inbounds i8, ptr %p, i64 2
  %v = load i32, ptr %q, align 4
  ret i32 %v
}

define i8 @through_a_loop(ptr %p, i1 %c) {
entry:
  %a = alloca [32 x i8], align 16
  call void @use(ptr %a)
  store <4 x i32> <i32 1, i32 2, i32 3, i32 4>, ptr %a, align 16
  br label %loop

loop:
  %i = phi i64 [ 0, %entry ], [ %n, %loop ]
  %g = getelementptr inbounds i8, ptr %a, i64 %i
  %x = load i8, ptr %g, align 1
  %n = add i64 %i, 1
  br i1 %c, label %loop, label %exit

exit:
  %r = getelementptr inbounds i8, ptr %a, i64 8
  %v = load i8, ptr %r, align 1
  ret i8 %v
}
