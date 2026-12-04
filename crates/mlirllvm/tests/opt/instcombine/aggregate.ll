; insertvalue: one a later one of the chain overwrites gone; an aggregate taken apart and put
; back together the aggregate itself, or of several blocks a phi of their aggregates (named
; .merged); a phi of extractvalues one extractvalue of a phi (.pn); identical phis one.

declare void @use(i32)
declare { i32, i32 } @mk(ptr)
declare void @g(ptr)
declare void @h(ptr noundef nonnull)
declare i32 @__gxx_personality_v0(...)

define { i32, i32 } @overwritten(i32 %a, i32 %b, i32 %c) {
  %x = insertvalue { i32, i32 } poison, i32 %a, 0
  %y = insertvalue { i32, i32 } %x, i32 %b, 0
  %z = insertvalue { i32, i32 } %y, i32 %c, 1
  ret { i32, i32 } %z
}

define { i32, i32 } @same(ptr %p) {
  %s = call { i32, i32 } @mk(ptr %p)
  %a = extractvalue { i32, i32 } %s, 0
  %b = extractvalue { i32, i32 } %s, 1
  call void @use(i32 %a)
  %x = insertvalue { i32, i32 } undef, i32 %a, 0
  %y = insertvalue { i32, i32 } %x, i32 %b, 1
  ret { i32, i32 } %y
}

define { i32, i32 } @merged(i1 %c, ptr %p, ptr %q) {
entry:
  br i1 %c, label %l, label %r

l:
  %s = call { i32, i32 } @mk(ptr %p)
  %sa = extractvalue { i32, i32 } %s, 0
  %sb = extractvalue { i32, i32 } %s, 1
  call void @use(i32 %sa)
  call void @use(i32 %sb)
  br label %join

r:
  %t = call { i32, i32 } @mk(ptr %q)
  %ta = extractvalue { i32, i32 } %t, 0
  %tb = extractvalue { i32, i32 } %t, 1
  call void @use(i32 %ta)
  call void @use(i32 %tb)
  br label %join

join:
  %a = phi i32 [ %sa, %l ], [ %ta, %r ]
  %b = phi i32 [ %sb, %l ], [ %tb, %r ]
  %x = insertvalue { i32, i32 } undef, i32 %a, 0
  %y = insertvalue { i32, i32 } %x, i32 %b, 1
  ret { i32, i32 } %y
}

define i32 @phi_of_extracts(i1 %c, ptr %p, ptr %q) {
entry:
  br i1 %c, label %l, label %r

l:
  %s = call { i32, i32 } @mk(ptr %p)
  %sa = extractvalue { i32, i32 } %s, 1
  br label %join

r:
  %t = call { i32, i32 } @mk(ptr %q)
  %ta = extractvalue { i32, i32 } %t, 1
  br label %join

join:
  %a = phi i32 [ %sa, %l ], [ %ta, %r ]
  ret i32 %a
}

define i32 @identical_phis(i1 %c, i32 %x, i32 %y) {
entry:
  br i1 %c, label %l, label %join

l:
  br label %join

join:
  %a = phi i32 [ %x, %l ], [ %y, %entry ]
  %b = phi i32 [ %y, %entry ], [ %x, %l ]
  %s = add i32 %a, %b
  ret i32 %s
}

define void @invoked(ptr %p) personality ptr @__gxx_personality_v0 {
  invoke void @h(ptr %p)
          to label %ok unwind label %lp

ok:
  invoke void @g(ptr %p)
          to label %done unwind label %lp

done:
  ret void

lp:
  %l = landingpad { ptr, i32 }
          cleanup
  call void @g(ptr %p)
  resume { ptr, i32 } %l
}
