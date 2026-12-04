target datalayout = "e-m:o-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "arm64-apple-macosx14.0.0"

@tv = thread_local global i32 0, align 4
@tw = thread_local global i32 0, align 4

; escapes only after the calls: they cannot write it
define i32 @later(ptr %s) {
  %a = alloca i32, align 4
  store i32 5, ptr %a, align 4
  %n = call i64 @strlen(ptr %s)
  %v = load i32, ptr %a, align 4
  call void @take(ptr %a)
  ret i32 %v
}

; escaped before: any call may write it
define i32 @before(ptr %s) {
  %a = alloca i32, align 4
  call void @take(ptr %a)
  store i32 5, ptr %a, align 4
  %n = call i64 @strlen(ptr %s)
  %v = load i32, ptr %a, align 4
  ret i32 %v
}

; never escapes, but is an argument of the call
define i32 @argument() {
  %a = alloca i32, align 4
  store i32 5, ptr %a, align 4
  %n = call i64 @strlen(ptr %a)
  %v = load i32, ptr %a, align 4
  ret i32 %v
}

; an argument it only reads, a parameter that does not capture
define i32 @readonly() {
  %a = alloca i32, align 4
  store i32 5, ptr %a, align 4
  call void @look(ptr readonly %a)
  %v = load i32, ptr %a, align 4
  call void @keep(ptr captures(none) %a)
  %w = load i32, ptr %a, align 4
  %r = add i32 %v, %w
  ret i32 %r
}

; a tail call cannot see the frame
define i32 @tail(ptr %s) {
  %a = alloca i32, align 4
  call void @take(ptr %a)
  store i32 5, ptr %a, align 4
  %n = tail call i64 @strlen(ptr %s)
  %v = load i32, ptr %a, align 4
  ret i32 %v
}

; escapes in the loop: before the call the next time round
define i32 @cycle(ptr %s, i32 %k) {
entry:
  %a = alloca i32, align 4
  br label %loop

loop:
  %i = phi i32 [ 0, %entry ], [ %j, %loop ]
  store i32 %i, ptr %a, align 4
  %n = call i64 @strlen(ptr %s)
  %v = load i32, ptr %a, align 4
  call void @take(ptr %a)
  %j = add i32 %v, 1
  %c = icmp slt i32 %j, %k
  br i1 %c, label %loop, label %exit

exit:
  ret i32 %j
}

; thread-local variables apart
define i32 @tls() {
  %p = call ptr @llvm.threadlocal.address.p0(ptr @tv)
  %q = call ptr @llvm.threadlocal.address.p0(ptr @tw)
  store i32 1, ptr %p, align 4
  store i32 2, ptr %q, align 4
  %v = load i32, ptr %p, align 4
  ret i32 %v
}

declare i64 @strlen(ptr)

declare void @take(ptr)

declare void @look(ptr)

declare void @keep(ptr)

declare nonnull ptr @llvm.threadlocal.address.p0(ptr nonnull)
