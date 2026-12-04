
define void @local(i32 %n) {
entry:
  %a = alloca i32, align 4
  store i32 %n, ptr %a, align 4
  call void @take(ptr %a)
  call void @g(i32 %n)
  ret void
}

define void @no_escape(i32 %n) {
entry:
  %a = alloca i32, align 4
  store i32 %n, ptr %a, align 4
  call void @take(ptr captures(none) %a)
  tail call void @g(i32 %n)
  %v = load i32, ptr %a, align 4
  tail call void @g(i32 %v)
  ret void
}

define void @later(i32 %n) {
entry:
  %a = alloca i32, align 4
  %c = icmp eq i32 %n, 0
  br i1 %c, label %x, label %y

x:                                                ; preds = %entry
  tail call void @g(i32 1)
  br label %z

y:                                                ; preds = %entry
  call void @take(ptr %a)
  br label %z

z:                                                ; preds = %y, %x
  call void @g(i32 2)
  ret void
}

define void @kinds(i32 %n) {
entry:
  notail call void @g(i32 %n)
  musttail call void @g(i32 %n)
  ret void
}

declare void @take(ptr)

declare void @g(i32)
