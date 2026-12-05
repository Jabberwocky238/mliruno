; instcombine of vectors of integers with splat constants: demanded bits (constants shrunk,
; what is known made a constant), the xor folds of add, and through a constant, the flags of
; shifts; an and of a bool extended a select; an and into a phi.

define <4 x i8> @sext_in_reg(<4 x i8> %x) {
  %1 = add <4 x i8> %x, splat (i8 64)
  %2 = and <4 x i8> %1, splat (i8 127)
  %3 = add nsw <4 x i8> %2, splat (i8 -64)
  ret <4 x i8> %3
}

define <2 x i32> @shrink(<2 x i32> %x) {
  %1 = and <2 x i32> %x, splat (i32 255)
  %2 = and <2 x i32> %1, splat (i32 4095)
  ret <2 x i32> %2
}

define <2 x i32> @known_zero(<2 x i32> %x) {
  %1 = shl <2 x i32> %x, splat (i32 8)
  %2 = and <2 x i32> %1, splat (i32 255)
  ret <2 x i32> %2
}

define <2 x i32> @through(<2 x i32> %x) {
  %1 = xor <2 x i32> %x, splat (i32 12)
  %2 = and <2 x i32> %1, splat (i32 8)
  ret <2 x i32> %2
}

define <2 x i8> @signmask(<2 x i8> %x) {
  %1 = add <2 x i8> %x, splat (i8 -128)
  ret <2 x i8> %1
}

define <2 x i32> @and_bool(<2 x i32> %a, <2 x i32> %b, <2 x i32> %p) {
  %c = icmp sle <2 x i32> %a, %b
  %z = zext <2 x i1> %c to <2 x i32>
  %r = and <2 x i32> %p, %z
  ret <2 x i32> %r
}

define <2 x i32> @into_phi(<2 x i32> %x, <2 x i1> %c, i1 %go) {
entry:
  br label %loop

loop:
  %p = phi <2 x i32> [ <i32 1, i32 -1>, %entry ], [ %s, %loop ]
  %a = and <2 x i32> %p, splat (i32 1)
  %s = select <2 x i1> %c, <2 x i32> zeroinitializer, <2 x i32> %a
  br i1 %go, label %loop, label %done

done:
  ret <2 x i32> %s
}
