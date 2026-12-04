define i32 @fact(i32 %n) {
entry:
  %c = icmp sle i32 %n, 1
  br i1 %c, label %base, label %rec

rec:
  %m = sub nsw i32 %n, 1
  %f = call i32 @fact(i32 %m)
  %r = mul nsw i32 %n, %f
  ret i32 %r

base:
  ret i32 1
}

define i64 @sum(ptr %p, i64 %n) {
entry:
  %c = icmp eq i64 %n, 0
  br i1 %c, label %base, label %rec

rec:
  %m = add i64 %n, -1
  %q = getelementptr i64, ptr %p, i64 %m
  %v = load i64, ptr %q, align 4
  %s = call i64 @sum(ptr %p, i64 %m)
  %r = add i64 %s, %v
  ret i64 %r

base:
  ret i64 0
}

define double @fsum(double %x, i32 %n) {
entry:
  %c = icmp eq i32 %n, 0
  br i1 %c, label %base, label %rec

rec:
  %m = sub i32 %n, 1
  %s = call double @fsum(double %x, i32 %m)
  %r = fadd reassoc nsz double %x, %s
  ret double %r

base:
  ret double 0.0
}

define i32 @mixed(i32 %n) {
entry:
  %c = icmp ult i32 %n, 3
  br i1 %c, label %base, label %more

more:
  %d = icmp ult i32 %n, 100
  br i1 %d, label %acc, label %plain

acc:
  %m = sub i32 %n, 1
  %f = call i32 @mixed(i32 %m)
  %r = add i32 %f, %n
  ret i32 %r

plain:
  %h = lshr i32 %n, 1
  %g = call i32 @mixed(i32 %h)
  ret i32 7

base:
  ret i32 %n
}
