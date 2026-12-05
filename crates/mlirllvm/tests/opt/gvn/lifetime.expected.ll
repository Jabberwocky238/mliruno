
define void @f() {
  %alloca = alloca i32, align 4, addrspace(1)
  %cmp = icmp eq ptr addrspace(1) %alloca, null
  br i1 %cmp, label %if, label %else

if:                                               ; preds = %0
  call void @llvm.lifetime.start.p1(ptr addrspace(1) %alloca)
  store volatile i32 0, ptr addrspace(1) null, align 4
  call void @llvm.lifetime.end.p1(ptr addrspace(1) %alloca)
  ret void

else:                                             ; preds = %0
  ret void
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p1(ptr addrspace(1) captures(none)) #0

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p1(ptr addrspace(1) captures(none)) #0

attributes #0 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
