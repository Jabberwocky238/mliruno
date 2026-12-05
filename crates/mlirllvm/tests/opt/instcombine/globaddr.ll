; the address of a global or a function (not extern_weak) as a pointer-wide integer is not 0;
; that of an extern_weak one may be
target datalayout = "e-p:32:32"

@g = global i32 0
@w = extern_weak global i32

define i1 @eq() {
  %c = icmp eq i32 0, ptrtoint (ptr @g to i32)
  ret i1 %c
}

define i1 @ne() {
  %c = icmp ne i32 ptrtoint (ptr @eq to i32), 0
  ret i1 %c
}

define i1 @weak() {
  %c = icmp eq i32 ptrtoint (ptr @w to i32), 0
  ret i1 %c
}
