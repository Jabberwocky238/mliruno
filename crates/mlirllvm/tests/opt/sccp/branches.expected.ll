
define range(i32 0, -10) i32 @guard(i32 %x) {
entry:
  %c = icmp ult i32 %x, 10
  br i1 %c, label %in, label %out

in:                                               ; preds = %entry
  %a = add nuw nsw i32 %x, 1
  %r = select i1 true, i32 %a, i32 0
  ret i32 %r

out:                                              ; preds = %entry
  %y = sub nuw i32 %x, 10
  ret i32 %y
}

define range(i32 6, 5) i32 @eq(i32 %x) {
entry:
  %c = icmp eq i32 %x, 5
  br i1 %c, label %five, label %other

five:                                             ; preds = %entry
  ret i32 15

other:                                            ; preds = %entry
  ret i32 %x
}

define i32 @sw(i32 %x) {
entry:
  switch i32 %x, label %d [
    i32 1, label %one
    i32 2, label %two
  ]

one:                                              ; preds = %entry
  ret i32 11

two:                                              ; preds = %entry
  ret i32 22

d:                                                ; preds = %entry
  ret i32 %x
}

define range(i32 0, 10) i32 @dead(i32 %x) {
entry:
  %c = icmp ult i32 %x, 10
  br i1 %c, label %small, label %big

small:                                            ; preds = %entry
  br label %fine

fine:                                             ; preds = %small
  ret i32 %x

big:                                              ; preds = %entry
  ret i32 0
}
