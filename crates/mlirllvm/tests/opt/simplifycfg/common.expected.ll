
define i32 @and_cond(double %x) {
entry:
  %c1 = fcmp ogt double %x, -1.000000e+00
  %c2 = fcmp olt double %x, 2.000000e+09
  %or.cond = and i1 %c1, %c2
  %t = fptrunc double %x to float
  %i = fptosi float %t to i32
  %p = select i1 %or.cond, i32 %i, i32 -1
  ret i32 %p
}

define i32 @or_cond(i32 %a, i32 %b) {
entry:
  %c1 = icmp eq i32 %a, 0
  %c2 = icmp slt i32 %b, 10
  %or.cond = select i1 %c1, i1 true, i1 %c2
  %common.ret.op = select i1 %or.cond, i32 1, i32 0
  ret i32 %common.ret.op
}

define i32 @inverted(i32 %a, i32 %b) {
entry:
  %c1 = icmp uge i32 %a, 7
  %c2 = icmp sgt i32 %b, 3
  %or.cond = select i1 %c1, i1 true, i1 %c2
  %common.ret.op = select i1 %or.cond, i32 1, i32 0
  ret i32 %common.ret.op
}

define i32 @not_cmp(i1 %c1, i32 %b) {
entry:
  %c1.not = xor i1 %c1, true
  %c2 = icmp sgt i32 %b, 3
  %or.cond = select i1 %c1.not, i1 true, i1 %c2
  %common.ret.op = select i1 %or.cond, i32 1, i32 0
  ret i32 %common.ret.op
}

define i32 @bonus(i32 %a, i32 %b) {
entry:
  %c1 = icmp ne i32 %a, 0
  %s = add i32 %b, %a
  %c2 = icmp ugt i32 %s, 100
  %or.cond = select i1 %c1, i1 %c2, i1 false
  %common.ret.op = select i1 %or.cond, i32 %s, i32 0
  ret i32 %common.ret.op
}

define i32 @two_bonus(i32 %a, i32 %b) {
entry:
  %c1 = icmp ne i32 %a, 0
  br i1 %c1, label %next, label %no

next:                                             ; preds = %entry
  %s = add i32 %b, %a
  %m = mul i32 %s, %b
  %c2 = icmp ugt i32 %m, 100
  br i1 %c2, label %common.ret, label %no

common.ret:                                       ; preds = %next, %no
  %common.ret.op = phi i32 [ 0, %no ], [ 1, %next ]
  ret i32 %common.ret.op

no:                                               ; preds = %next, %entry
  br label %common.ret
}
