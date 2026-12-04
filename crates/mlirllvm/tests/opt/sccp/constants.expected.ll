
define i32 @fold(i32 %x) {
entry:
  br label %yes

yes:                                              ; preds = %entry
  %r = add i32 20, %x
  ret i32 %r
}

define i32 @phis(i1 %p) {
entry:
  br i1 %p, label %a, label %b

a:                                                ; preds = %entry
  br label %join

b:                                                ; preds = %entry
  br label %join

join:                                             ; preds = %b, %a
  ret i32 8
}

define i32 @loop() {
entry:
  br label %head

head:                                             ; preds = %body, %entry
  br label %body

body:                                             ; preds = %head
  br label %head
}

define i32 @switched(i32 %x) {
entry:
  br label %two

two:                                              ; preds = %entry
  ret i32 20
}

define double @floats(double %x) {
entry:
  %b = fmul double 3.000000e+00, %x
  ret double %b
}
