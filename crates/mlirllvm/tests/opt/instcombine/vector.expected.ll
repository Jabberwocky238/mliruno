
define <4 x i8> @sext_in_reg(<4 x i8> %x) {
  %sext = shl <4 x i8> %x, splat (i8 1)
  %1 = ashr exact <4 x i8> %sext, splat (i8 1)
  ret <4 x i8> %1
}

define <2 x i32> @shrink(<2 x i32> %x) {
  %1 = and <2 x i32> %x, splat (i32 255)
  ret <2 x i32> %1
}

define <2 x i32> @known_zero(<2 x i32> %x) {
  ret <2 x i32> zeroinitializer
}

define <2 x i32> @through(<2 x i32> %x) {
  %1 = and <2 x i32> %x, splat (i32 8)
  %2 = xor <2 x i32> %1, splat (i32 8)
  ret <2 x i32> %2
}

define <2 x i8> @signmask(<2 x i8> %x) {
  %1 = xor <2 x i8> %x, splat (i8 -128)
  ret <2 x i8> %1
}

define <2 x i32> @and_bool(<2 x i32> %a, <2 x i32> %b, <2 x i32> %p) {
  %c.not = icmp sgt <2 x i32> %a, %b
  %1 = and <2 x i32> %p, splat (i32 1)
  %r = select <2 x i1> %c.not, <2 x i32> zeroinitializer, <2 x i32> %1
  ret <2 x i32> %r
}

define <2 x i32> @into_phi(<2 x i32> %x, <2 x i1> %c, i1 %go) {
entry:
  br label %loop

loop:                                             ; preds = %loop, %entry
  %p = phi <2 x i32> [ splat (i32 1), %entry ], [ %s, %loop ]
  %s = select <2 x i1> %c, <2 x i32> zeroinitializer, <2 x i32> %p
  br i1 %go, label %loop, label %done

done:                                             ; preds = %loop
  ret <2 x i32> %s
}
