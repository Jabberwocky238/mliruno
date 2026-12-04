define i32 @and_cond(double %x) {
entry:
  %c1 = fcmp ogt double %x, -1.0
  br i1 %c1, label %b17, label %join
b17:
  %c2 = fcmp olt double %x, 2.0e9
  br i1 %c2, label %b19, label %join
b19:
  %t = fptrunc double %x to float
  %i = fptosi float %t to i32
  br label %join
join:
  %p = phi i32 [ %i, %b19 ], [ -1, %b17 ], [ -1, %entry ]
  ret i32 %p
}

define i32 @or_cond(i32 %a, i32 %b) {
entry:
  %c1 = icmp eq i32 %a, 0
  br i1 %c1, label %yes, label %next
next:
  %c2 = icmp slt i32 %b, 10
  br i1 %c2, label %yes, label %no
yes:
  ret i32 1
no:
  ret i32 0
}

define i32 @inverted(i32 %a, i32 %b) {
entry:
  %c1 = icmp ult i32 %a, 7
  br i1 %c1, label %next, label %yes
next:
  %c2 = icmp sgt i32 %b, 3
  br i1 %c2, label %yes, label %no
yes:
  ret i32 1
no:
  ret i32 0
}

define i32 @not_cmp(i1 %c1, i32 %b) {
entry:
  br i1 %c1, label %next, label %yes
next:
  %c2 = icmp sgt i32 %b, 3
  br i1 %c2, label %yes, label %no
yes:
  ret i32 1
no:
  ret i32 0
}

define i32 @bonus(i32 %a, i32 %b) {
entry:
  %c1 = icmp ne i32 %a, 0
  br i1 %c1, label %next, label %no
next:
  %s = add i32 %b, %a
  %c2 = icmp ugt i32 %s, 100
  br i1 %c2, label %yes, label %no
yes:
  ret i32 %s
no:
  ret i32 0
}

define i32 @two_bonus(i32 %a, i32 %b) {
entry:
  %c1 = icmp ne i32 %a, 0
  br i1 %c1, label %next, label %no
next:
  %s = add i32 %b, %a
  %m = mul i32 %s, %b
  %c2 = icmp ugt i32 %m, 100
  br i1 %c2, label %yes, label %no
yes:
  ret i32 1
no:
  ret i32 0
}
