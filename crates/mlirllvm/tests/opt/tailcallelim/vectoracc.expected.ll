
define <4 x i32> @vec(<4 x i32> %x, i32 %n) {
entry:
  br label %tailrecurse

tailrecurse:                                      ; preds = %rec, %entry
  %accumulator.tr = phi <4 x i32> [ zeroinitializer, %entry ], [ %a, %rec ]
  %n.tr = phi i32 [ %n, %entry ], [ %m, %rec ]
  %c = icmp eq i32 %n.tr, 0
  br i1 %c, label %done, label %rec

rec:                                              ; preds = %tailrecurse
  %m = sub i32 %n.tr, 1
  %a = add <4 x i32> %accumulator.tr, %x
  br label %tailrecurse

done:                                             ; preds = %tailrecurse
  %accumulator.ret.tr = add <4 x i32> %accumulator.tr, %x
  ret <4 x i32> %accumulator.ret.tr
}

declare i32 @helper()

define i32 @no_args() {
entry:
  br label %tailrecurse

tailrecurse:                                      ; preds = %rec, %entry
  %accumulator.tr = phi i32 [ 0, %entry ], [ %a, %rec ]
  %base = tail call i32 @helper()
  switch i32 %base, label %rec [
    i32 1, label %done
    i32 5, label %done
  ]

rec:                                              ; preds = %tailrecurse
  %a = add i32 %accumulator.tr, 1
  br label %tailrecurse

done:                                             ; preds = %tailrecurse, %tailrecurse
  %accumulator.ret.tr = add i32 %accumulator.tr, %base
  ret i32 %accumulator.ret.tr
}
