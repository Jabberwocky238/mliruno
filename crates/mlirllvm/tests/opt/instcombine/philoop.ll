; foldOpIntoPhi does not push an operation into a predecessor by a back edge (to a block the
; reverse post-order has first), though the phi's block does not dominate it: otherwise the
; operation would go round the loop forever.

define void @f(i1 %c) {
entry:
  br i1 %c, label %b, label %a

a:
  br label %h

h:
  %x = phi i32 [ 2, %a ], [ %y, %b ]
  %n = add i32 %x, 1
  br label %b

b:
  %y = phi i32 [ %n, %h ], [ 2, %entry ]
  br label %h
}
