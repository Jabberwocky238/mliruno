target datalayout = "e-m:m-p:32:32-i8:8:32-i16:16:32-i64:64-n32-S64"

@hello = private constant [7 x i8] c"hello\0A\00"
@str = private unnamed_addr constant [6 x i8] c"hello\00", align 4

declare i32 @printf(ptr, ...)

define void @aligned_as_i8_preferred() {
  %puts = call i32 @puts(ptr nonnull dereferenceable(1) @str)
  ret void
}

; Function Attrs: nofree nounwind
declare noundef i32 @puts(ptr noundef readonly captures(none)) #0

attributes #0 = { nofree nounwind }
