target datalayout = "e-m:o-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "arm64-apple-macosx14.0.0"

@.str = private unnamed_addr constant [6 x i8] c"hello\00", align 1
@.str.1 = private unnamed_addr constant [4 x i8] c"%d\0A\00", align 1
@.str.2 = private unnamed_addr constant [1 x i8] zeroinitializer, align 1
@.str.3 = private unnamed_addr constant [4 x i8] c"abc\00", align 1
@buf = global [8 x i8] zeroinitializer, align 1

define i64 @lengths(ptr %p) {
  %c = call i64 @strlen(ptr noundef nonnull dereferenceable(1) %p)
  %d = call i64 @strlen(ptr noundef nonnull dereferenceable(1) @buf)
  %t = add i64 %c, 8
  %u = add i64 %t, %d
  ret i64 %u
}

define i32 @compares(ptr %p, ptr %q, i64 %n, ptr %r, ptr %t) {
  %strcmpload = load i8, ptr %p, align 1
  %d = zext i8 %strcmpload to i32
  %strcmpload1 = load i8, ptr %q, align 1
  %1 = zext i8 %strcmpload1 to i32
  %f = call i32 @strcmp(ptr noundef nonnull dereferenceable(1) %p, ptr noundef nonnull dereferenceable(1) %q)
  %lhsc = load i8, ptr %p, align 1
  %lhsv = zext i8 %lhsc to i32
  %rhsc = load i8, ptr %q, align 1
  %rhsv = zext i8 %rhsc to i32
  %chardiff = sub nsw i32 %lhsv, %rhsv
  %i = call i32 @memcmp(ptr noundef nonnull dereferenceable(16) %p, ptr noundef nonnull dereferenceable(16) %q, i64 16)
  %j = call i32 @memcmp(ptr %r, ptr %t, i64 %n)
  %s4 = sub nsw i32 %d, %1
  %s5 = add i32 %s4, %f
  %s6 = add i32 %s5, %chardiff
  %s8 = add i32 %s6, %i
  %s9 = add i32 %s8, %j
  ret i32 %s9
}

define void @prints(ptr %p, i32 %x) {
  %a = call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @.str.1, i32 %x)
  %b = call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) %p)
  %c = call i32 @puts(ptr noundef nonnull dereferenceable(1) %p)
  %e = call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(8) %p)
  %f = call i32 @puts(ptr noundef nonnull dereferenceable(4) %p)
  ret void
}

define ptr @allocs(i64 %n) {
  %a = call dereferenceable_or_null(16) ptr @malloc(i64 16)
  %b = call ptr @malloc(i64 %n)
  %c = call dereferenceable_or_null(32) ptr @calloc(i64 4, i64 8)
  %d = call align 64 dereferenceable_or_null(128) ptr @aligned_alloc(i64 64, i64 128)
  %e = call dereferenceable_or_null(32) ptr @realloc(ptr %a, i64 32)
  %f = call ptr @malloc(i64 0)
  %h = call nonnull dereferenceable(24) ptr @malloc(i64 24)
  %k = call dereferenceable_or_null(96) ptr @aligned_alloc(i64 48, i64 96)
  call void @use(ptr %b, ptr %c, ptr %d, ptr %f)
  call void @use(ptr nonnull %h, ptr %k, ptr null, ptr null)
  ret ptr %e
}

declare i64 @strlen(ptr)

declare i32 @strcmp(ptr, ptr)

declare i32 @memcmp(ptr, ptr, i64)

declare i32 @printf(ptr, ...)

declare i32 @puts(ptr)

; Function Attrs: allocsize(0)
declare ptr @malloc(i64) #0

; Function Attrs: allocsize(0,1)
declare ptr @calloc(i64, i64) #1

; Function Attrs: allocsize(1)
declare ptr @aligned_alloc(i64 allocalign, i64) #2

; Function Attrs: allocsize(1)
declare ptr @realloc(ptr, i64) #2

declare void @use(ptr, ptr, ptr, ptr)

attributes #0 = { allocsize(0) }
attributes #1 = { allocsize(0,1) }
attributes #2 = { allocsize(1) }
