target datalayout = "e-m:m-p:32:32-i8:8:32-i16:16:32-i64:64-n32-S64"

@hello = private constant [7 x i8] c"hello\0A\00"

declare i32 @printf(ptr, ...)

define void @aligned_as_i8_preferred() {
  %1 = call i32 (ptr, ...) @printf(ptr @hello)
  ret void
}
