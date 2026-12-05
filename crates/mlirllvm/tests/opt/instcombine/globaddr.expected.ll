target datalayout = "e-p:32:32"

@g = global i32 0
@w = extern_weak global i32

define i1 @eq() {
  ret i1 false
}

define i1 @ne() {
  ret i1 true
}

define i1 @weak() {
  %c = icmp eq i32 ptrtoint (ptr @w to i32), 0
  ret i1 %c
}
