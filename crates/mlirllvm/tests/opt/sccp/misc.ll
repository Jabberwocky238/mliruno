define i32 @recur(i32 %n) {
entry:
  %c = icmp eq i32 %n, 0
  br i1 %c, label %base, label %rec

rec:
  %m = sub i32 %n, 1
  %r = call i32 @recur(i32 %m)
  ret i32 %r

base:
  ret i32 3
}

define internal i32 @inner(i32 %n) {
entry:
  %a = and i32 %n, 15
  ret i32 %a
}

define ptr @local() {
entry:
  %a = alloca i32, align 4
  %b = getelementptr inbounds i32, ptr %a, i64 1
  %c = icmp eq ptr %b, null
  br i1 %c, label %null, label %ok

null:
  ret ptr null

ok:
  ret ptr %b
}

define i32 @sw(i32 %x) {
entry:
  %a = and i32 %x, 3
  switch i32 %a, label %d [
    i32 0, label %zero
    i32 1, label %one
    i32 2, label %two
    i32 3, label %three
    i32 7, label %seven
  ]

zero:
  ret i32 10

one:
  ret i32 11

two:
  ret i32 12

three:
  ret i32 13

seven:
  ret i32 17

d:
  ret i32 0
}

define i1 @rangecheck(i32 %x) {
entry:
  %a = and i32 %x, 7
  %b = add i32 %a, -2
  %c = icmp ult i32 %b, 3
  ret i1 %c
}

define i32 @undefs(i1 %p) {
entry:
  br i1 %p, label %a, label %b

a:
  br label %j

b:
  br label %j

j:
  %v = phi i32 [ undef, %a ], [ 4, %b ]
  %w = add i32 %v, 1
  ret i32 %w
}

define i8 @truncs(i32 %x) {
entry:
  %a = lshr i32 %x, 28
  %b = trunc i32 %a to i8
  %c = ashr i32 %x, 28
  %d = trunc i32 %c to i8
  %e = add i8 %b, %d
  ret i8 %e
}

define i32 @loads() {
entry:
  %v = load i32, ptr @k, align 4
  %w = add i32 %v, 1
  ret i32 %w
}

@k = internal constant i32 41
