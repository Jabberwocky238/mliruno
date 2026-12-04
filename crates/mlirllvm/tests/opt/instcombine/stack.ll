; An alloca of a constant count is one of an array; llvm.stackrestore with nothing to undo
; goes, and its unused llvm.stacksave with it. A llvm.stacksave used only in the next block
; stays where it is: it writes memory.

declare ptr @llvm.stacksave.p0()
declare void @llvm.stackrestore.p0(ptr)
declare void @use(ptr)
declare double @llvm.sqrt.f64(double)

define double @array(i32 %i) {
  %s = call ptr @llvm.stacksave.p0()
  %a = alloca double, i64 37, align 8
  %b = alloca i32, i32 1, align 4
  %k = sext i32 %i to i64
  %p = getelementptr inbounds double, ptr %a, i64 %k
  store double 1.0, ptr %p, align 8
  call void @use(ptr %b)
  %v = load double, ptr %a, align 8
  call void @llvm.stackrestore.p0(ptr %s)
  ret double %v
}

define void @adjacent(double %x) {
  %s = call ptr @llvm.stacksave.p0()
  %r = call double @llvm.sqrt.f64(double %x)
  call void @llvm.stackrestore.p0(ptr %s)
  call void @use(ptr null)
  ret void
}

define void @call_between(i64 %n) {
  %s = call ptr @llvm.stacksave.p0()
  %a = alloca i8, i64 %n, align 1
  call void @use(ptr %a)
  call void @llvm.stackrestore.p0(ptr %s)
  call void @use(ptr null)
  ret void
}

define void @twice(i64 %n) {
  %s = call ptr @llvm.stacksave.p0()
  %a = alloca i8, i64 %n, align 1
  call void @use(ptr %a)
  call void @llvm.stackrestore.p0(ptr %s)
  call void @llvm.stackrestore.p0(ptr %s)
  call void @use(ptr null)
  ret void
}

define void @save_not_sunk(i64 %n, i1 %c) {
  %s = call ptr @llvm.stacksave.p0()
  br i1 %c, label %t, label %e

t:
  %a = alloca i8, i64 %n, align 1
  call void @use(ptr %a)
  call void @llvm.stackrestore.p0(ptr %s)
  call void @use(ptr null)
  ret void

e:
  ret void
}
