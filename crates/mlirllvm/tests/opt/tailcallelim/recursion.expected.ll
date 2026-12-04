
@g = global i32 0

define i32 @gcd(i32 %a, i32 %b) {
entry:
  br label %tailrecurse

tailrecurse:                                      ; preds = %rec, %entry
  %a.tr = phi i32 [ %a, %entry ], [ %b.tr, %rec ]
  %b.tr = phi i32 [ %b, %entry ], [ %r, %rec ]
  %z = icmp eq i32 %b.tr, 0
  br i1 %z, label %done, label %rec

rec:                                              ; preds = %tailrecurse
  %r = urem i32 %a.tr, %b.tr
  br label %tailrecurse

done:                                             ; preds = %tailrecurse
  ret i32 %a.tr
}

define void @count(i32 %n) {
entry:
  br label %tailrecurse

tailrecurse:                                      ; preds = %rec, %entry
  %n.tr = phi i32 [ %n, %entry ], [ %m, %rec ]
  %z = icmp eq i32 %n.tr, 0
  br i1 %z, label %out, label %rec

rec:                                              ; preds = %tailrecurse
  tail call void @use(i32 %n.tr)
  %m = sub i32 %n.tr, 1
  br label %tailrecurse

out:                                              ; preds = %tailrecurse
  ret void
}

define i32 @through_phi(i32 %n, i32 %k) {
entry:
  br label %tailrecurse

tailrecurse:                                      ; preds = %rec, %entry
  %n.tr = phi i32 [ %n, %entry ], [ %m, %rec ]
  %c = icmp slt i32 %n.tr, 10
  br i1 %c, label %rec, label %exit

rec:                                              ; preds = %tailrecurse
  %m = add i32 %n.tr, 1
  br label %tailrecurse

exit:                                             ; preds = %tailrecurse
  ret i32 %k
}

define i32 @not_last(i32 %n) {
entry:
  %c = icmp eq i32 %n, 0
  br i1 %c, label %base, label %rec

rec:                                              ; preds = %entry
  %m = sub i32 %n, 1
  %v = tail call i32 @not_last(i32 %m)
  store i32 %v, ptr @g, align 4
  ret i32 %v

base:                                             ; preds = %entry
  ret i32 0
}

define i32 @two(i32 %n) {
entry:
  br label %tailrecurse

tailrecurse:                                      ; preds = %odd.rec, %even, %entry
  %n.tr = phi i32 [ %n, %entry ], [ %h, %even ], [ %u, %odd.rec ]
  %c = icmp ult i32 %n.tr, 2
  br i1 %c, label %base, label %more

more:                                             ; preds = %tailrecurse
  %odd = and i32 %n.tr, 1
  %b = icmp eq i32 %odd, 0
  br i1 %b, label %even, label %odd.rec

even:                                             ; preds = %more
  %h = lshr i32 %n.tr, 1
  br label %tailrecurse

odd.rec:                                          ; preds = %more
  %t = mul i32 %n.tr, 3
  %u = add i32 %t, 1
  br label %tailrecurse

base:                                             ; preds = %tailrecurse
  ret i32 %n.tr
}

declare void @use(i32)
