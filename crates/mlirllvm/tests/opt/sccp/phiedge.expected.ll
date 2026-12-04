
define i32 @phi_of_edge(i32 %x, i1 %c) {
entry:
  br i1 %c, label %b, label %o

b:                                                ; preds = %entry
  %e = icmp eq i32 %x, 5
  br i1 %e, label %j, label %o

o:                                                ; preds = %b, %entry
  br label %j

j:                                                ; preds = %o, %b
  ret i32 5
}

define i32 @phi_of_other_edge(i32 %x, i1 %c) {
entry:
  br i1 %c, label %b, label %o

b:                                                ; preds = %entry
  %e = icmp ne i32 %x, 7
  br i1 %e, label %o, label %j

o:                                                ; preds = %b, %entry
  br label %j

j:                                                ; preds = %o, %b
  %q = phi i32 [ 1, %b ], [ %x, %o ]
  %r = add i32 7, %q
  ret i32 %r
}
