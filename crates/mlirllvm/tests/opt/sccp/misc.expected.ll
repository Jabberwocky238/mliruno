
@k = internal constant i32 41

define i32 @recur(i32 %n) {
entry:
  %c = icmp eq i32 %n, 0
  br i1 %c, label %base, label %rec

rec:                                              ; preds = %entry
  %m = sub nuw i32 %n, 1
  %r = call i32 @recur(i32 %m)
  ret i32 3

base:                                             ; preds = %entry
  ret i32 3
}

define internal range(i32 0, 16) i32 @inner(i32 %n) {
entry:
  %a = and i32 %n, 15
  ret i32 %a
}

define nonnull ptr @local() {
entry:
  %a = alloca i32, align 4
  %b = getelementptr inbounds nuw i32, ptr %a, i64 1
  br label %ok

ok:                                               ; preds = %entry
  ret ptr %b
}

define range(i32 10, 14) i32 @sw(i32 %x) {
entry:
  %a = and i32 %x, 3
  switch i32 %a, label %default.unreachable [
    i32 0, label %zero
    i32 1, label %one
    i32 2, label %two
    i32 3, label %three
  ]

zero:                                             ; preds = %entry
  ret i32 10

one:                                              ; preds = %entry
  ret i32 11

two:                                              ; preds = %entry
  ret i32 12

three:                                            ; preds = %entry
  ret i32 13

default.unreachable:                              ; preds = %entry
  unreachable
}

define i1 @rangecheck(i32 %x) {
entry:
  %a = and i32 %x, 7
  %b = add nsw i32 %a, -2
  %c = icmp ult i32 %b, 3
  ret i1 %c
}

define i32 @undefs(i1 %p) {
entry:
  br i1 %p, label %a, label %b

a:                                                ; preds = %entry
  br label %j

b:                                                ; preds = %entry
  br label %j

j:                                                ; preds = %b, %a
  ret i32 5
}

define range(i8 -8, 23) i8 @truncs(i32 %x) {
entry:
  %a = lshr i32 %x, 28
  %b = trunc nuw nsw i32 %a to i8
  %c = ashr i32 %x, 28
  %d = trunc nsw i32 %c to i8
  %e = add nsw i8 %b, %d
  ret i8 %e
}

define i32 @loads() {
entry:
  ret i32 42
}
