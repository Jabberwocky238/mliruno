define i32 @fold(i32 %x) {
entry:
  %a = add i32 2, 3
  %b = mul i32 %a, 4
  %c = icmp eq i32 %b, 20
  br i1 %c, label %yes, label %no

yes:
  %r = add i32 %b, %x
  ret i32 %r

no:
  ret i32 0
}

define i32 @phis(i1 %p) {
entry:
  br i1 %p, label %a, label %b

a:
  br label %join

b:
  br label %join

join:
  %v = phi i32 [ 7, %a ], [ 7, %b ]
  %w = add i32 %v, 1
  ret i32 %w
}

define i32 @loop() {
entry:
  br label %head

head:
  %i = phi i32 [ 0, %entry ], [ %i, %body ]
  %c = icmp slt i32 %i, 10
  br i1 %c, label %body, label %exit

body:
  br label %head

exit:
  ret i32 %i
}

define i32 @switched(i32 %x) {
entry:
  %k = add i32 1, 1
  switch i32 %k, label %d [
    i32 1, label %one
    i32 2, label %two
  ]

one:
  ret i32 10

two:
  ret i32 20

d:
  ret i32 30
}

define double @floats(double %x) {
entry:
  %a = fadd double 1.0, 2.0
  %b = fmul double %a, %x
  ret double %b
}
