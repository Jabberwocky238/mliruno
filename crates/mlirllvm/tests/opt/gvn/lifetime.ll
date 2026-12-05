; A pointer known equal to null down an edge is not replaced in a lifetime intrinsic's operand.

define void @f() {
  %alloca = alloca i32, align 4, addrspace(1)
  %cmp = icmp eq ptr addrspace(1) %alloca, null
  br i1 %cmp, label %if, label %else

if:
  call void @llvm.lifetime.start.p1(ptr addrspace(1) %alloca)
  store volatile i32 0, ptr addrspace(1) %alloca, align 4
  call void @llvm.lifetime.end.p1(ptr addrspace(1) %alloca)
  ret void

else:
  ret void
}

declare void @llvm.lifetime.start.p1(ptr addrspace(1) captures(none))
declare void @llvm.lifetime.end.p1(ptr addrspace(1) captures(none))
