target datalayout = "e-m:o-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "arm64-apple-macosx14.0.0"

@.str = private unnamed_addr constant [6 x i8] c"hello\00", align 1
@.str.1 = private unnamed_addr constant [6 x i8] c"%s=%d\00", align 1
@.str.2 = private unnamed_addr constant [2 x i8] c"k\00", align 1
@long = private unnamed_addr constant [12 x i8] c"hello world\00", align 1

; Function Attrs: noinline nounwind ssp uwtable(sync)
define i32 @copies(ptr noundef %p) #0 {
  %1 = alloca [64 x i8], align 1
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 1 dereferenceable(6) %1, ptr noundef nonnull align 1 dereferenceable(6) @.str, i64 6, i1 false)
  %memcmp = call i32 @memcmp(ptr noundef nonnull dereferenceable(6) %1, ptr noundef nonnull dereferenceable(6) @.str, i64 6)
  %2 = icmp sgt i32 %memcmp, 0
  %3 = zext i1 %2 to i32
  %memcmp1 = call i32 @memcmp(ptr noundef nonnull dereferenceable(6) %1, ptr noundef nonnull dereferenceable(6) @.str, i64 6)
  %memcmp1.lobit = ashr i32 %memcmp1, 31
  %4 = add nsw i32 %memcmp1.lobit, %3
  %5 = call i32 @strcmp(ptr noundef nonnull dereferenceable(6) @.str, ptr noundef nonnull dereferenceable(1) %1) #1
  %6 = add i32 %4, %5
  %7 = call i32 @strcmp(ptr noundef nonnull dereferenceable(1) %p, ptr noundef nonnull dereferenceable(6) @.str) #1
  %8 = icmp eq i32 %7, 0
  %9 = zext i1 %8 to i32
  %10 = add i32 %6, %9
  ret i32 %10
}

; Function Attrs: noinline nounwind ssp uwtable(sync)
define ptr @checked(ptr noundef %d, ptr noundef %s) #0 {
  %strcpy = call ptr @strcpy(ptr noundef nonnull dereferenceable(1) %d, ptr noundef nonnull dereferenceable(1) %s)
  %1 = call ptr @__memcpy_chk(ptr nonnull %d, ptr nonnull @long, i64 12, i64 8)
  %2 = call ptr @__strcpy_chk(ptr noundef %1, ptr noundef nonnull %s, i64 noundef 16) #1
  ret ptr %2
}

; Function Attrs: noinline nounwind ssp uwtable(sync)
define i32 @prints(ptr noundef %d, i64 noundef %n, i32 noundef %v) #0 {
  %1 = alloca [64 x i8], align 1
  %snprintf = call i32 (ptr, i64, ptr, ...) @snprintf(ptr nonnull dereferenceable(1) %1, i64 64, ptr nonnull @.str.1, ptr nonnull @.str.2, i32 %v)
  %snprintf1 = call i32 (ptr, i64, ptr, ...) @snprintf(ptr %d, i64 %n, ptr nonnull @.str.1, ptr nonnull @.str.2, i32 %snprintf)
  %2 = call i32 (ptr, i64, i32, i64, ptr, ...) @__snprintf_chk(ptr noundef %d, i64 noundef 8, i32 noundef 1, i64 noundef 64, ptr noundef nonnull @.str.1, ptr noundef nonnull @.str.2, i32 noundef %snprintf1) #1
  %3 = call i32 (ptr, i64, i32, i64, ptr, ...) @__snprintf_chk(ptr noundef %d, i64 noundef 128, i32 noundef 0, i64 noundef 64, ptr noundef nonnull @.str.1, ptr noundef nonnull @.str.2, i32 noundef %2) #1
  %4 = call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @.str.1, ptr noundef nonnull %1, i32 noundef %3) #1
  ret i32 %4
}

; Function Attrs: nounwind
declare ptr @__strcpy_chk(ptr noundef, ptr noundef, i64 noundef) #1

; Function Attrs: nounwind
declare i32 @strcmp(ptr noundef, ptr noundef) #1

declare i32 @__snprintf_chk(ptr noundef, i64 noundef, i32 noundef, i64 noundef, ptr noundef, ...) #2

declare i32 @printf(ptr noundef, ...) #2

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare ptr @strcpy(ptr noalias returned writeonly, ptr noalias readonly captures(none)) #3

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias writeonly captures(none), ptr noalias readonly captures(none), i64, i1 immarg) #3

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: read)
declare i32 @memcmp(ptr captures(none), ptr captures(none), i64) #4

; Function Attrs: nounwind
declare ptr @__memcpy_chk(ptr, ptr, i64, i64) #1

; Function Attrs: nofree nounwind
declare noundef i32 @snprintf(ptr noalias noundef writeonly captures(none), i64 noundef, ptr noundef readonly captures(none), ...) #5

attributes #0 = { noinline nounwind ssp uwtable(sync) "frame-pointer"="non-leaf" }
attributes #1 = { nounwind }
attributes #2 = { "frame-pointer"="non-leaf" }
attributes #3 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
attributes #4 = { nocallback nofree nosync nounwind willreturn memory(argmem: read) }
attributes #5 = { nofree nounwind }
