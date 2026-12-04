define i32 @guard(i32 %x) {
entry:
  %c = icmp ult i32 %x, 10
  br i1 %c, label %in, label %out

in:
  %a = add i32 %x, 1
  %b = icmp ult i32 %x, 20
  %r = select i1 %b, i32 %a, i32 0
  ret i32 %r

out:
  %y = sub i32 %x, 10
  ret i32 %y
}

define i32 @eq(i32 %x) {
entry:
  %c = icmp eq i32 %x, 5
  br i1 %c, label %five, label %other

five:
  %a = mul i32 %x, 3
  ret i32 %a

other:
  ret i32 %x
}

define i32 @sw(i32 %x) {
entry:
  switch i32 %x, label %d [
    i32 1, label %one
    i32 2, label %two
  ]

one:
  %a = add i32 %x, 10
  ret i32 %a

two:
  %b = add i32 %x, 20
  ret i32 %b

d:
  ret i32 %x
}

define i32 @dead(i32 %x) {
entry:
  %c = icmp ult i32 %x, 10
  br i1 %c, label %small, label %big

small:
  %d = icmp ugt i32 %x, 20
  br i1 %d, label %never, label %fine

never:
  %n = add i32 %x, 1
  br label %fine

fine:
  %p = phi i32 [ %n, %never ], [ %x, %small ]
  ret i32 %p

big:
  ret i32 0
}
