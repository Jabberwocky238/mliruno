; scalar PRE where the predecessor lacking the value reaches the block by a critical edge: the
; edge split (`.._crit_edge`), the value computed there
define i32 @f(i1 %c, i1 %d, i32 %a, i32 %b) {
entry:
  br i1 %c, label %left, label %right

left:
  %x = add i32 %a, %b
  br label %join

right:
  br i1 %d, label %join, label %exit

join:
  %y = add i32 %a, %b
  ret i32 %y

exit:
  ret i32 0
}
