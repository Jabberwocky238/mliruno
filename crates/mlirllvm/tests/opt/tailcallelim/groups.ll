; Function attributes in attribute groups: a callee `returns_twice` by its group leaves the
; caller's calls unmarked; one `memory(read)` by its group does not let an alloca escape.

@env = global [48 x i64] zeroinitializer

define i32 @calls_setjmp() {
  %r = call i32 @setjmp(ptr @env)
  call void @g()
  ret i32 %r
}

define void @reads(i32 %x) {
  %a = alloca i32, align 4
  store i32 %x, ptr %a, align 4
  call void @peek(ptr %a)
  call void @g()
  ret void
}

declare i32 @setjmp(ptr) #0
declare void @g()
declare void @peek(ptr) #1

attributes #0 = { returns_twice }
attributes #1 = { memory(read) }
