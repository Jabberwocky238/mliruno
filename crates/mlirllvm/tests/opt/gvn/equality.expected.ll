
declare void @use(i32)

define i32 @constant(i32 %a) {
entry:
  %c = icmp eq i32 %a, 7
  br i1 %c, label %t, label %f

t:                                                ; preds = %entry
  ret i32 8

f:                                                ; preds = %entry
  %y = add i32 %a, 1
  ret i32 %y
}

define i32 @arguments(i32 %a, i32 %b) {
entry:
  %c = icmp ne i32 %a, %b
  br i1 %c, label %f, label %t

t:                                                ; preds = %entry
  %y = add i32 %a, 3
  ret i32 %y

f:                                                ; preds = %entry
  %s = sub i32 %b, %a
  ret i32 %s
}

define i32 @instructions(i32 %a, i32 %b) {
entry:
  %x = add i32 %a, 1
  %y = mul i32 %b, 3
  %c = icmp eq i32 %y, %x
  br i1 %c, label %t, label %f

t:                                                ; preds = %entry
  %v = xor i32 %x, 9
  call void @use(i32 %v)
  ret i32 0

f:                                                ; preds = %entry
  %w = add i32 %x, %y
  ret i32 %w
}

define i32 @logical(i32 %a, i32 %b) {
entry:
  %c1 = icmp ult i32 %a, %b
  %c2 = icmp ne i32 %a, 0
  %and = and i1 %c1, %c2
  br i1 %and, label %t, label %f

t:                                                ; preds = %entry
  ret i32 1

f:                                                ; preds = %entry
  %or = or i1 %c1, %c2
  %oz = zext i1 %or to i32
  ret i32 %oz
}

define i32 @either(i32 %a, i32 %b) {
entry:
  %c1 = icmp eq i32 %a, 0
  %c2 = icmp eq i32 %b, 0
  %or = select i1 %c1, i1 true, i1 %c2
  br i1 %or, label %t, label %f

t:                                                ; preds = %entry
  ret i32 0

f:                                                ; preds = %entry
  %x = add i32 %a, %b
  ret i32 %x
}

define i32 @switch(i32 %x) {
entry:
  switch i32 %x, label %d [
    i32 1, label %one
    i32 2, label %two
    i32 3, label %two
  ]

one:                                              ; preds = %entry
  ret i32 10

two:                                              ; preds = %entry, %entry
  %b = add i32 %x, %x
  ret i32 %b

d:                                                ; preds = %entry
  %c = add i32 %x, 5
  ret i32 %c
}

define i32 @negated(i32 %a, i1 %p) {
entry:
  %np = xor i1 %p, true
  br i1 %np, label %t, label %f

t:                                                ; preds = %entry
  ret i32 1

f:                                                ; preds = %entry
  ret i32 2
}

define i32 @truncated(i32 %a) {
entry:
  %t = trunc nuw i32 %a to i1
  br i1 %t, label %one, label %zero

one:                                              ; preds = %entry
  ret i32 5

zero:                                             ; preds = %entry
  ret i32 6
}
