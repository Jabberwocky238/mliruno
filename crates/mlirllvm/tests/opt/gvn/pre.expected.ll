
declare void @g()

; Function Attrs: nounwind willreturn
declare void @h() #0

define i32 @diamond(i1 %c, i32 %a, i32 %b) {
entry:
  br i1 %c, label %then, label %else

then:                                             ; preds = %entry
  %x = add i32 %a, %b
  call void @g()
  br label %join

else:                                             ; preds = %entry
  call void @g()
  %.pre = add i32 %a, %b
  br label %join

join:                                             ; preds = %else, %then
  %y.pre-phi = phi i32 [ %.pre, %else ], [ %x, %then ]
  ret i32 %y.pre-phi
}

define i32 @through_phi(i1 %c, i32 %a, i32 %b, i32 %d) {
entry:
  br i1 %c, label %then, label %else

then:                                             ; preds = %entry
  %x = mul i32 %a, 7
  br label %join

else:                                             ; preds = %entry
  br label %join

join:                                             ; preds = %else, %then
  %p = phi i32 [ %a, %then ], [ %b, %else ]
  %y = mul i32 %p, 7
  ret i32 %y
}

define i32 @everywhere(i1 %c, i32 %a, i32 %b) {
entry:
  br i1 %c, label %then, label %else

then:                                             ; preds = %entry
  %x = xor i32 %a, 5
  br label %join

else:                                             ; preds = %entry
  %z = xor i32 %b, 5
  br label %join

join:                                             ; preds = %else, %then
  %y.pre-phi = phi i32 [ %z, %else ], [ %x, %then ]
  %p = phi i32 [ %a, %then ], [ %b, %else ]
  ret i32 %y.pre-phi
}

define i32 @trapping(i1 %c, i32 %a, i32 %b) {
entry:
  br i1 %c, label %then, label %else

then:                                             ; preds = %entry
  %x = sdiv i32 %a, %b
  br label %join

else:                                             ; preds = %entry
  br label %join

join:                                             ; preds = %else, %then
  call void @g()
  %y = sdiv i32 %a, %b
  ret i32 %y
}

define i32 @trapping_after_transfer(i1 %c, i32 %a, i32 %b) {
entry:
  br i1 %c, label %then, label %else

then:                                             ; preds = %entry
  %x = udiv i32 %a, %b
  br label %join

else:                                             ; preds = %entry
  %.pre = udiv i32 %a, %b
  br label %join

join:                                             ; preds = %else, %then
  %y.pre-phi = phi i32 [ %.pre, %else ], [ %x, %then ]
  call void @h()
  ret i32 %y.pre-phi
}

define i32 @loop(i32 %a, i32 %n) {
entry:
  %x = add i32 %a, 1
  br label %body

body:                                             ; preds = %body, %entry
  %i = phi i32 [ 0, %entry ], [ %i.next, %body ]
  %i.next = add i32 %i, %x
  %d = icmp slt i32 %i.next, %n
  br i1 %d, label %body, label %exit

exit:                                             ; preds = %body
  ret i32 %i.next
}

define { ptr, i32 } @aggregate(i1 %c, { ptr, i32 } %a, { ptr, i32 } %b) {
entry:
  br i1 %c, label %then, label %else

then:                                             ; preds = %entry
  %x = extractvalue { ptr, i32 } %a, 1
  br label %join

else:                                             ; preds = %entry
  br label %join

join:                                             ; preds = %else, %then
  %p = phi { ptr, i32 } [ %a, %then ], [ %b, %else ]
  %y = extractvalue { ptr, i32 } %p, 1
  ret { ptr, i32 } %p
}

define i32 @named(i1 %c, i32 %a) {
entry:
  br i1 %c, label %then, label %else

then:                                             ; preds = %entry
  %x = shl i32 %a, 2
  br label %join

else:                                             ; preds = %entry
  %.pre1 = shl nsw i32 %a, 2
  br label %join

join:                                             ; preds = %else, %then
  %named.pre-phi = phi i32 [ %.pre1, %else ], [ %x, %then ]
  %.pre = add i32 %named.pre-phi, 1
  ret i32 %.pre
}

attributes #0 = { nounwind willreturn }
