; 链接器 TLS 验证（scripts/link-tls.sh）：四种访问模型各一个变量，tdata / tbss 都有，tbss 按 64 对齐。
; 用 -relocation-model=pic 编出 GD / LD / IE / LE 四种序列（-enable-tlsdesc 时 GD / LD 走 TLSDESC），static 时都成 LE。
; 打印 "hi"，以 42 退出。
@gd = thread_local global i32 5, align 4
@ld = internal thread_local global [4 x i64] zeroinitializer, align 64
@ie = thread_local(initialexec) global i64 7, align 8
@le = thread_local(localexec) global i32 0, align 4
@ld2 = internal thread_local global i32 3, align 4
@msg = private constant [3 x i8] c"hi\00"

declare i32 @puts(ptr)

define i32 @main() {
  %a = load i32, ptr @gd
  %p = getelementptr [4 x i64], ptr @ld, i64 0, i64 3
  store i64 10, ptr %p
  %b = load i64, ptr %p
  %c = load i64, ptr @ie
  store i32 20, ptr @le
  %d = load i32, ptr @le
  %e = load i32, ptr @ld2
  %b32 = trunc i64 %b to i32
  %c32 = trunc i64 %c to i32
  %s1 = add i32 %a, %b32
  %s2 = add i32 %s1, %c32
  %s3 = add i32 %s2, %d
  %s4 = add i32 %s3, %e
  ; 5+10+7+20+3 = 45 → 42
  %r = sub i32 %s4, 3
  call i32 @puts(ptr @msg)
  ret i32 %r
}
