target datalayout = "e-m:o-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "arm64-apple-macosx14.0.0"

@.str = private unnamed_addr constant [6 x i8] c"hello\00", align 1
@.str.1 = private unnamed_addr constant [4 x i8] c"%d\0A\00", align 1
@.str.2 = private unnamed_addr constant [1 x i8] zeroinitializer, align 1
@.str.3 = private unnamed_addr constant [4 x i8] c"abc\00", align 1
@buf = global [8 x i8] zeroinitializer, align 1

define i64 @lengths(ptr %p) {
  %a = call i64 @strlen(ptr @.str)
  %b = call i64 @strlen(ptr getelementptr inbounds (i8, ptr @.str, i64 2))
  %c = call i64 @strlen(ptr %p)
  %d = call i64 @strlen(ptr @buf)
  %s = add i64 %a, %b
  %t = add i64 %s, %c
  %u = add i64 %t, %d
  ret i64 %u
}

define i32 @compares(ptr %p, ptr %q, i64 %n, ptr %r, ptr %t) {
  %a = call i32 @strcmp(ptr @.str, ptr @.str.3)
  %b = call i32 @strcmp(ptr @.str.3, ptr @.str)
  %c = call i32 @strcmp(ptr %p, ptr %p)
  %d = call i32 @strcmp(ptr %p, ptr @.str.2)
  %e = call i32 @strcmp(ptr @.str.2, ptr %q)
  %f = call i32 @strcmp(ptr %p, ptr %q)
  %g = call i32 @memcmp(ptr %p, ptr %q, i64 1)
  %h = call i32 @memcmp(ptr %p, ptr %q, i64 0)
  %i = call i32 @memcmp(ptr %p, ptr %q, i64 16)
  %j = call i32 @memcmp(ptr %r, ptr %t, i64 %n)
  %s1 = add i32 %a, %b
  %s2 = add i32 %s1, %c
  %s3 = add i32 %s2, %d
  %s4 = add i32 %s3, %e
  %s5 = add i32 %s4, %f
  %s6 = add i32 %s5, %g
  %s7 = add i32 %s6, %h
  %s8 = add i32 %s7, %i
  %s9 = add i32 %s8, %j
  ret i32 %s9
}

define void @prints(ptr %p, i32 %x) {
  %a = call i32 (ptr, ...) @printf(ptr @.str.1, i32 %x)
  %b = call i32 (ptr, ...) @printf(ptr %p)
  %c = call i32 @puts(ptr %p)
  %d = call i32 (ptr, ...) @printf(ptr @.str.2)
  %e = call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(8) %p)
  %f = call i32 @puts(ptr dereferenceable_or_null(4) %p)
  ret void
}

define ptr @allocs(i64 %n) {
  %a = call ptr @malloc(i64 16)
  %b = call ptr @malloc(i64 %n)
  %c = call ptr @calloc(i64 4, i64 8)
  %d = call ptr @aligned_alloc(i64 64, i64 128)
  %e = call ptr @realloc(ptr %a, i64 32)
  %f = call ptr @malloc(i64 0)
  %h = call nonnull ptr @malloc(i64 24)
  %k = call ptr @aligned_alloc(i64 48, i64 96)
  call void @use(ptr %b, ptr %c, ptr %d, ptr %f)
  call void @use(ptr %h, ptr %k, ptr null, ptr null)
  ret ptr %e
}

declare i64 @strlen(ptr)

declare i32 @strcmp(ptr, ptr)

declare i32 @memcmp(ptr, ptr, i64)

declare i32 @printf(ptr, ...)

declare i32 @puts(ptr)

declare ptr @malloc(i64) #0

declare ptr @calloc(i64, i64) #1

declare ptr @aligned_alloc(i64 allocalign, i64) #2

declare ptr @realloc(ptr, i64) #2

declare void @use(ptr, ptr, ptr, ptr)

attributes #0 = { allocsize(0) }
attributes #1 = { allocsize(0,1) }
attributes #2 = { allocsize(1) }
