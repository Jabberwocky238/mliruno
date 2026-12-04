; A value known on an edge into a block of more than one predecessor: known in the phi of that
; block, of that edge.

define i32 @phi_of_edge(i32 %x, i1 %c) {
entry:
  br i1 %c, label %b, label %o

b:
  %e = icmp eq i32 %x, 5
  br i1 %e, label %j, label %o

o:
  br label %j

j:
  %p = phi i32 [ %x, %b ], [ 5, %o ]
  ret i32 %p
}

define i32 @phi_of_other_edge(i32 %x, i1 %c) {
entry:
  br i1 %c, label %b, label %o

b:
  %e = icmp ne i32 %x, 7
  br i1 %e, label %o, label %j

o:
  br label %j

j:
  %p = phi i32 [ %x, %b ], [ 7, %o ]
  %q = phi i32 [ 1, %b ], [ %x, %o ]
  %r = add i32 %p, %q
  ret i32 %r
}
