define i32 @gcd(i32 %a, i32 %b) {
entry:
  %z = icmp eq i32 %b, 0
  br i1 %z, label %done, label %rec

rec:
  %r = urem i32 %a, %b
  %g = tail call i32 @gcd(i32 %b, i32 %r)
  ret i32 %g

done:
  ret i32 %a
}

define void @count(i32 %n) {
entry:
  %z = icmp eq i32 %n, 0
  br i1 %z, label %out, label %rec

rec:
  call void @use(i32 %n)
  %m = sub i32 %n, 1
  call void @count(i32 %m)
  br label %out

out:
  ret void
}

define i32 @through_phi(i32 %n, i32 %k) {
entry:
  %c = icmp slt i32 %n, 10
  br i1 %c, label %rec, label %exit

rec:
  %m = add i32 %n, 1
  %v = call i32 @through_phi(i32 %m, i32 %k)
  br label %exit

exit:
  %p = phi i32 [ %v, %rec ], [ %k, %entry ]
  ret i32 %p
}

define i32 @not_last(i32 %n) {
entry:
  %c = icmp eq i32 %n, 0
  br i1 %c, label %base, label %rec

rec:
  %m = sub i32 %n, 1
  %v = call i32 @not_last(i32 %m)
  store i32 %v, ptr @g, align 4
  ret i32 %v

base:
  ret i32 0
}

define i32 @two(i32 %n) {
entry:
  %c = icmp ult i32 %n, 2
  br i1 %c, label %base, label %more

more:
  %odd = and i32 %n, 1
  %b = icmp eq i32 %odd, 0
  br i1 %b, label %even, label %odd.rec

even:
  %h = lshr i32 %n, 1
  %x = call i32 @two(i32 %h)
  ret i32 %x

odd.rec:
  %t = mul i32 %n, 3
  %u = add i32 %t, 1
  %y = call i32 @two(i32 %u)
  ret i32 %y

base:
  ret i32 %n
}

@g = global i32 0

declare void @use(i32)
