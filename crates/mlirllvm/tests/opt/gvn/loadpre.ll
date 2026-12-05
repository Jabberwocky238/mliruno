; GVN of loads whose block lacks their value: the values of the blocks joined by phis; the load
; made where one predecessor lacks it (`.pre`), a critical edge to it split (`_crit_edge`); in a
; loop, in the preheader and the one block that clobbers it; a load the same in the other
; successor hoisted instead.

declare void @clobber(ptr)

define i32 @join(ptr %p, i1 %c) {
entry:
  br i1 %c, label %a, label %b

a:
  store i32 1, ptr %p, align 4
  br label %m

b:
  store i32 2, ptr %p, align 4
  br label %m

m:
  %v = load i32, ptr %p, align 4
  ret i32 %v
}

define i32 @pre(ptr %p, i1 %c) {
entry:
  br i1 %c, label %a, label %b

a:
  store i32 1, ptr %p, align 4
  br label %m

b:
  call void @clobber(ptr %p)
  br label %m

m:
  %v = load i32, ptr %p, align 4
  ret i32 %v
}

define i32 @split(ptr %p, i1 %c, i1 %d) {
entry:
  call void @clobber(ptr %p)
  br i1 %c, label %a, label %b

a:
  store i32 1, ptr %p, align 4
  br label %m

b:
  br i1 %d, label %m, label %x

x:
  ret i32 0

m:
  %v = load i32, ptr %p, align 4
  ret i32 %v
}

define i32 @hoist(ptr %p, i1 %c, i1 %d) {
entry:
  call void @clobber(ptr %p)
  br i1 %c, label %a, label %b

a:
  store i32 1, ptr %p, align 4
  br label %m

b:
  br i1 %d, label %m, label %x

x:
  %w = load i32, ptr %p, align 4
  ret i32 %w

m:
  %v = load i32, ptr %p, align 4
  ret i32 %v
}

define i32 @loop(i32 %n, i1 %c) {
entry:
  %p = alloca i32, align 4
  call void @clobber(ptr %p)
  br label %h

h:
  %i = phi i32 [ 0, %entry ], [ %i1, %l ]
  %s = phi i32 [ 0, %entry ], [ %s1, %l ]
  %v = load i32, ptr %p, align 4
  %s1 = add i32 %s, %v
  br i1 %c, label %cl, label %l

cl:
  call void @clobber(ptr %p)
  br label %l

l:
  %i1 = add i32 %i, 1
  %e = icmp eq i32 %i1, %n
  br i1 %e, label %x, label %h

x:
  ret i32 %s1
}
