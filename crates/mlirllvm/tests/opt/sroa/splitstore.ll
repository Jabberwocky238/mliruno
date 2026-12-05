; SROA: a partition only part of a store covers, of no type it is promoted as: a new alloca the
; stores store their parts into, split again (LLVM's AllocaSliceRewriter, neither integer nor vector).

target datalayout = "e-m:m-p:32:32-i8:8:32-i16:16:32-i64:64-n32-S64"
%struct.mixed = type { i8, i32, float, i16 }

define i32 @mixed(i32 %0, i32 %1, i32 %2, i32 %3) {
  %5 = alloca %struct.mixed, align 4
  %7 = getelementptr inbounds { i32, i32, i32, i32 }, ptr %5, i32 0, i32 0
  store i32 %0, ptr %7, align 4
  %8 = getelementptr inbounds { i32, i32, i32, i32 }, ptr %5, i32 0, i32 1
  store i32 %1, ptr %8, align 4
  %9 = getelementptr inbounds { i32, i32, i32, i32 }, ptr %5, i32 0, i32 2
  store i32 %2, ptr %9, align 4
  %10 = getelementptr inbounds { i32, i32, i32, i32 }, ptr %5, i32 0, i32 3
  store i32 %3, ptr %10, align 4
  %11 = getelementptr inbounds %struct.mixed, ptr %5, i32 0, i32 0
  %12 = load i8, ptr %11, align 4
  %13 = sext i8 %12 to i32
  %14 = getelementptr inbounds %struct.mixed, ptr %5, i32 0, i32 1
  %15 = load i32, ptr %14, align 4
  %16 = add nsw i32 %13, %15
  %17 = getelementptr inbounds %struct.mixed, ptr %5, i32 0, i32 2
  %18 = load float, ptr %17, align 4
  %19 = fptosi float %18 to i32
  %20 = add nsw i32 %16, %19
  %21 = getelementptr inbounds %struct.mixed, ptr %5, i32 0, i32 3
  %22 = load i16, ptr %21, align 4
  %23 = sext i16 %22 to i32
  %24 = add nsw i32 %20, %23
  ret i32 %24
}

define i8 @tail(i32 %0, i32 %1) {
  %5 = alloca %struct.mixed, align 4
  store i32 %0, ptr %5, align 4
  %8 = getelementptr inbounds { i32, i32, i32, i32 }, ptr %5, i32 0, i32 1
  store i32 %1, ptr %8, align 4
  %12 = load i8, ptr %5, align 4
  ret i8 %12
}

define i32 @load(i8 %a, i8 %b, i16 %c) {
  %p = alloca i32, align 4
  store i8 %a, ptr %p, align 4
  %q = getelementptr inbounds i8, ptr %p, i32 1
  store i8 %b, ptr %q, align 1
  %r = getelementptr inbounds i8, ptr %p, i32 2
  store i16 %c, ptr %r, align 2
  %v = load i32, ptr %p, align 4
  ret i32 %v
}
