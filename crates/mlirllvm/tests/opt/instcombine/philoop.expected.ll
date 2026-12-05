
define void @f(i1 %c) {
entry:
  br i1 %c, label %b, label %a

a:                                                ; preds = %entry
  br label %h

h:                                                ; preds = %b, %a
  %x = phi i32 [ 3, %a ], [ %0, %b ]
  br label %b

b:                                                ; preds = %h, %entry
  %y = phi i32 [ %x, %h ], [ 2, %entry ]
  %0 = add i32 %y, 1
  br label %h
}
