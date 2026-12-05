
@table = internal constant [2 x ptr] [ptr blockaddress(@known, %a), ptr blockaddress(@known, %b)]

declare void @use(i32)

define void @known() {
entry:
  br label %b

a:                                                ; No predecessors!
  unreachable

b:                                                ; preds = %entry
  call void @use(i32 2)
  ret void
}

define void @unknown(ptr %p) {
entry:
  indirectbr ptr %p, [label %a, label %b]

a:                                                ; preds = %entry
  call void @use(i32 1)
  ret void

b:                                                ; preds = %entry
  call void @use(i32 2)
  ret void
}

define void @dead(ptr %p) {
entry:
  call void @use(i32 0)
  ret void

taken:                                            ; No predecessors!
  unreachable
}

define ptr @addr() {
  ret ptr blockaddress(@dead, %taken)
}
