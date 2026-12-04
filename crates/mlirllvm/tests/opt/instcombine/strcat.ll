@.t = private constant [6 x i8] c"hello\00"
@.s = private constant [8 x i8] c"abcdefg\00"
@.e = private constant [1 x i8] zeroinitializer

define i64 @cat() {
  %p = alloca [100 x i8], align 1
  %c = call ptr @strcpy(ptr %p, ptr @.t)
  %r = call ptr @strcat(ptr %p, ptr @.s)
  %l = call i64 @strlen(ptr %p) #0
  ret i64 %l
}

define ptr @empty(ptr %p) {
  %r = call ptr @strcat(ptr %p, ptr @.e)
  ret ptr %r
}

define ptr @unknown(ptr %p, ptr %q) {
  %r = call ptr @strcat(ptr %p, ptr %q)
  ret ptr %r
}

declare ptr @strcpy(ptr, ptr)
declare ptr @strcat(ptr, ptr)
declare i64 @strlen(ptr) #1

attributes #0 = { nounwind }
attributes #1 = { nounwind willreturn memory(read) "frame-pointer"="non-leaf" }
