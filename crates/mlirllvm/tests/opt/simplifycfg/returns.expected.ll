
declare void @g(i32)

define i32 @rets(i32 %x) {
entry:
  %c = icmp slt i32 %x, 0
  br i1 %c, label %neg, label %pos

common.ret:                                       ; preds = %pos, %more, %neg
  %common.ret.op = phi i32 [ -1, %neg ], [ %x, %more ], [ 0, %pos ]
  ret i32 %common.ret.op

neg:                                              ; preds = %entry
  call void @g(i32 1)
  br label %common.ret

pos:                                              ; preds = %entry
  %d = icmp eq i32 %x, 0
  br i1 %d, label %common.ret, label %more

more:                                             ; preds = %pos
  call void @g(i32 %x)
  br label %common.ret
}

define void @void_rets(i1 %c) {
entry:
  br i1 %c, label %a, label %common.ret

common.ret:                                       ; preds = %entry, %a
  ret void

a:                                                ; preds = %entry
  call void @g(i32 1)
  br label %common.ret
}
