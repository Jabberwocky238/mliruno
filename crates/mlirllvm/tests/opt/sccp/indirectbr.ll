; indirectbr: to the block of a known address only; a dead block whose address is taken stays
@table = internal constant [2 x ptr] [ptr blockaddress(@known, %a), ptr blockaddress(@known, %b)]

declare void @use(i32)

define void @known() {
entry:
  %x = ptrtoint ptr blockaddress(@known, %b) to i64
  %y = inttoptr i64 %x to ptr
  indirectbr ptr %y, [label %a, label %b]

a:
  call void @use(i32 1)
  ret void

b:
  call void @use(i32 2)
  ret void
}

define void @unknown(ptr %p) {
entry:
  indirectbr ptr %p, [label %a, label %b]

a:
  call void @use(i32 1)
  ret void

b:
  call void @use(i32 2)
  ret void
}

define void @dead(ptr %p) {
entry:
  call void @use(i32 0)
  ret void

taken:
  call void @use(i32 3)
  ret void
}

define ptr @addr() {
  ret ptr blockaddress(@dead, %taken)
}
