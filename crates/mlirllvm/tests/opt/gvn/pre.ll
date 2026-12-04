declare void @g()
declare void @h() #0

define i32 @diamond(i1 %c, i32 %a, i32 %b) {
entry:
  br i1 %c, label %then, label %else

then:
  %x = add i32 %a, %b
  call void @g()
  br label %join

else:
  call void @g()
  br label %join

join:
  %y = add i32 %a, %b
  ret i32 %y
}

define i32 @through_phi(i1 %c, i32 %a, i32 %b, i32 %d) {
entry:
  br i1 %c, label %then, label %else

then:
  %x = mul i32 %a, 7
  br label %join

else:
  br label %join

join:
  %p = phi i32 [ %a, %then ], [ %b, %else ]
  %y = mul i32 %p, 7
  ret i32 %y
}

define i32 @everywhere(i1 %c, i32 %a, i32 %b) {
entry:
  br i1 %c, label %then, label %else

then:
  %x = xor i32 %a, 5
  br label %join

else:
  %z = xor i32 %b, 5
  br label %join

join:
  %p = phi i32 [ %a, %then ], [ %b, %else ]
  %y = xor i32 %p, 5
  ret i32 %y
}

define i32 @trapping(i1 %c, i32 %a, i32 %b) {
entry:
  br i1 %c, label %then, label %else

then:
  %x = sdiv i32 %a, %b
  br label %join

else:
  br label %join

join:
  call void @g()
  %y = sdiv i32 %a, %b
  ret i32 %y
}

define i32 @trapping_after_transfer(i1 %c, i32 %a, i32 %b) {
entry:
  br i1 %c, label %then, label %else

then:
  %x = udiv i32 %a, %b
  br label %join

else:
  br label %join

join:
  call void @h()
  %y = udiv i32 %a, %b
  ret i32 %y
}

define i32 @loop(i32 %a, i32 %n) {
entry:
  %x = add i32 %a, 1
  br label %body

body:
  %i = phi i32 [ 0, %entry ], [ %i.next, %body ]
  %y = add i32 %a, 1
  %i.next = add i32 %i, %y
  %d = icmp slt i32 %i.next, %n
  br i1 %d, label %body, label %exit

exit:
  ret i32 %i.next
}

define { ptr, i32 } @aggregate(i1 %c, { ptr, i32 } %a, { ptr, i32 } %b) {
entry:
  br i1 %c, label %then, label %else

then:
  %x = extractvalue { ptr, i32 } %a, 1
  br label %join

else:
  br label %join

join:
  %p = phi { ptr, i32 } [ %a, %then ], [ %b, %else ]
  %y = extractvalue { ptr, i32 } %p, 1
  %r = insertvalue { ptr, i32 } %p, i32 %y, 1
  ret { ptr, i32 } %r
}

define i32 @named(i1 %c, i32 %a) {
entry:
  br i1 %c, label %then, label %else

then:
  %x = shl nuw i32 %a, 2
  br label %join

else:
  br label %join

join:
  %named = shl nsw i32 %a, 2
  %.pre = add i32 %named, 1
  ret i32 %.pre
}

attributes #0 = { nounwind willreturn }
