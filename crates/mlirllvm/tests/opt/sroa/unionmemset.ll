; SROA: a union only memset and copied out of: a new alloca of its first member's type (what
; the wrapping struct strips to), a memset of it, not promoted.

%union.rep = type { %struct.long }
%struct.long = type { ptr, i64, i64 }

define void @f(ptr %out) {
  %u = alloca %union.rep, align 8
  call void @llvm.memset.p0.i64(ptr align 8 %u, i8 0, i64 24, i1 false)
  call void @llvm.memcpy.p0.p0.i64(ptr align 8 %out, ptr align 8 %u, i64 24, i1 false)
  ret void
}

declare void @llvm.memset.p0.i64(ptr writeonly captures(none), i8, i64, i1 immarg)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias writeonly captures(none), ptr noalias readonly captures(none), i64, i1 immarg)
