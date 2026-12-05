
@anchor = constant [5 x ptr] [ptr blockaddress(@on_select, %a), ptr blockaddress(@on_select, %b), ptr inttoptr (i32 1 to ptr), ptr blockaddress(@same, %a), ptr inttoptr (i32 1 to ptr)]

declare void @use(i32)

define void @on_select(i1 %c) {
entry:
  br i1 %c, label %a, label %b

common.ret:                                       ; preds = %b, %a
  ret void

a:                                                ; preds = %entry
  call void @use(i32 1)
  br label %common.ret

b:                                                ; preds = %entry
  call void @use(i32 2)
  br label %common.ret
}

define void @same(i1 %c) {
entry:
  br label %a

a:                                                ; preds = %entry
  call void @use(i32 1)
  ret void
}

define void @not_taken(ptr %p) {
entry:
  call void @use(i32 0)
  unreachable
}

define void @constant() {
entry:
  call void @use(i32 2)
  ret void
}
