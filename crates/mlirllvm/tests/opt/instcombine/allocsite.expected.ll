target datalayout = "e-m:e-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128"
target triple = "aarch64-unknown-linux-gnu"

define ptr @malloc_without_allocsize() {
  %p = tail call noalias ptr @malloc(i64 noundef 16)
  ret ptr %p
}

define ptr @calloc_without_allocsize() {
  %p = tail call noalias ptr @calloc(i64 noundef 4, i64 noundef 8)
  ret ptr %p
}

define ptr @own_allocator() {
  %p = tail call noalias dereferenceable_or_null(24) ptr @my_alloc(i64 noundef 24)
  ret ptr %p
}

define ptr @own_pair_allocator() {
  %p = tail call noalias nonnull dereferenceable(15) ptr @my_alloc2(i64 noundef 3, i64 noundef 5)
  ret ptr %p
}

; Function Attrs: nounwind
declare noalias ptr @malloc(i64 noundef) #0

; Function Attrs: nounwind
declare noalias ptr @calloc(i64 noundef, i64 noundef) #0

; Function Attrs: allocsize(0)
declare noalias ptr @my_alloc(i64 noundef) #1

; Function Attrs: allocsize(0,1)
declare noalias ptr @my_alloc2(i64 noundef, i64 noundef) #2

attributes #0 = { nounwind }
attributes #1 = { allocsize(0) }
attributes #2 = { allocsize(0,1) "alloc-family"="mine" }
