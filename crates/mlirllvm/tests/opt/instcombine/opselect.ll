; an operation of a select of one use and a constant in each arm, where one at least simplifies;
; not of a select of booleans, nor of one of more uses
define i32 @both(i1 %c) {
  %v = select i1 %c, i32 8, i32 4096
  %r = add i32 %v, -1
  ret i32 %r
}

define i32 @one(i1 %c, i32 %x) {
  %v = select i1 %c, i32 %x, i32 7
  %r = mul i32 %v, 3
  ret i32 %r
}

define i32 @uses(i1 %c) {
  %v = select i1 %c, i32 8, i32 4096
  call void @use(i32 %v)
  %r = add i32 %v, -1
  ret i32 %r
}

declare void @use(i32)
