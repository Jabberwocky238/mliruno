; The reference opt has no x86 backend: on an x86 target an `i32` getelementptr of a variable
; index used in its loop and after it costs something (the default `isLegalAddressingMode`), and
; is not sunk into the exit.

target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

define i32 @f(ptr %a, i32 %n, i32 %k) {
entry:
  br label %loop

loop:
  %i = phi i32 [ 0, %entry ], [ %inc, %loop ]
  %x = sext i32 %i to i64
  %p = getelementptr inbounds i32, ptr %a, i64 %x
  %v = load i32, ptr %p, align 4
  %c = icmp slt i32 %v, %k
  %inc = add nsw i32 %i, 1
  br i1 %c, label %loop, label %exit

exit:
  %w = load i32, ptr %p, align 4
  store i32 %k, ptr %p, align 4
  ret i32 %w
}
