
; Function Attrs: nocallback nofree nosync nounwind willreturn
declare ptr @llvm.stacksave.p0() #0

; Function Attrs: nocallback nofree nosync nounwind willreturn
declare void @llvm.stackrestore.p0(ptr) #0

declare void @use(ptr)

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare double @llvm.sqrt.f64(double) #1

define double @array(i32 %i) {
  %a1 = alloca [37 x double], align 8
  %b = alloca i32, align 4
  %k = sext i32 %i to i64
  %p = getelementptr inbounds [8 x i8], ptr %a1, i64 %k
  store double 1.000000e+00, ptr %p, align 8
  call void @use(ptr nonnull %b)
  %v = load double, ptr %a1, align 8
  ret double %v
}

define void @adjacent(double %x) {
  call void @use(ptr null)
  ret void
}

define void @call_between(i64 %n) {
  %s = call ptr @llvm.stacksave.p0()
  %a = alloca i8, i64 %n, align 1
  call void @use(ptr nonnull %a)
  call void @llvm.stackrestore.p0(ptr %s)
  call void @use(ptr null)
  ret void
}

define void @twice(i64 %n) {
  %s = call ptr @llvm.stacksave.p0()
  %a = alloca i8, i64 %n, align 1
  call void @use(ptr nonnull %a)
  call void @llvm.stackrestore.p0(ptr %s)
  call void @use(ptr null)
  ret void
}

define void @save_not_sunk(i64 %n, i1 %c) {
  %s = call ptr @llvm.stacksave.p0()
  br i1 %c, label %t, label %e

t:                                                ; preds = %0
  %a = alloca i8, i64 %n, align 1
  call void @use(ptr nonnull %a)
  call void @llvm.stackrestore.p0(ptr %s)
  call void @use(ptr null)
  ret void

e:                                                ; preds = %0
  ret void
}

attributes #0 = { nocallback nofree nosync nounwind willreturn }
attributes #1 = { nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none) }
