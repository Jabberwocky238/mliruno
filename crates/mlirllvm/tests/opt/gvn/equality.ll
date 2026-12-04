declare void @use(i32)

define i32 @constant(i32 %a) {
entry:
  %c = icmp eq i32 %a, 7
  br i1 %c, label %t, label %f

t:
  %x = add i32 %a, 1
  ret i32 %x

f:
  %n = icmp ne i32 %a, 7
  %z = zext i1 %n to i32
  %y = add i32 %a, %z
  ret i32 %y
}

define i32 @arguments(i32 %a, i32 %b) {
entry:
  %c = icmp ne i32 %a, %b
  br i1 %c, label %f, label %t

t:
  %x = sub i32 %a, %b
  %y = add i32 %b, 3
  %r = add i32 %x, %y
  ret i32 %r

f:
  %s = sub i32 %b, %a
  ret i32 %s
}

define i32 @instructions(i32 %a, i32 %b) {
entry:
  %x = add i32 %a, 1
  %y = mul i32 %b, 3
  %c = icmp eq i32 %y, %x
  br i1 %c, label %t, label %f

t:
  %u = sub i32 %x, %y
  %v = xor i32 %y, 9
  call void @use(i32 %v)
  ret i32 %u

f:
  %w = add i32 %x, %y
  ret i32 %w
}

define i32 @logical(i32 %a, i32 %b) {
entry:
  %c1 = icmp ult i32 %a, %b
  %c2 = icmp ne i32 %a, 0
  %and = and i1 %c1, %c2
  br i1 %and, label %t, label %f

t:
  %u = icmp uge i32 %a, %b
  %v = icmp ne i32 %a, 0
  %uz = zext i1 %u to i32
  %vz = zext i1 %v to i32
  %r = add i32 %uz, %vz
  ret i32 %r

f:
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

t:
  ret i32 0

f:
  %x = add i32 %a, %b
  %y = icmp eq i32 %a, 0
  %z = zext i1 %y to i32
  %r = add i32 %x, %z
  ret i32 %r
}

define i32 @switch(i32 %x) {
entry:
  switch i32 %x, label %d [
    i32 1, label %one
    i32 2, label %two
    i32 3, label %two
  ]

one:
  %a = mul i32 %x, 10
  ret i32 %a

two:
  %b = add i32 %x, %x
  ret i32 %b

d:
  %c = add i32 %x, 5
  ret i32 %c
}

define i32 @negated(i32 %a, i1 %p) {
entry:
  %np = xor i1 %p, true
  br i1 %np, label %t, label %f

t:
  %s = select i1 %p, i32 %a, i32 1
  ret i32 %s

f:
  %r = select i1 %p, i32 2, i32 %a
  ret i32 %r
}

define i32 @truncated(i32 %a) {
entry:
  %t = trunc nuw i32 %a to i1
  br i1 %t, label %one, label %zero

one:
  %x = add i32 %a, 4
  ret i32 %x

zero:
  %y = add i32 %a, 6
  ret i32 %y
}
