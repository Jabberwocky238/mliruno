
declare void @use(i32)

declare { i32, i32 } @mk(ptr)

declare void @g(ptr)

declare void @h(ptr noundef nonnull)

declare i32 @__gxx_personality_v0(...)

define { i32, i32 } @overwritten(i32 %a, i32 %b, i32 %c) {
  %y = insertvalue { i32, i32 } poison, i32 %b, 0
  %z = insertvalue { i32, i32 } %y, i32 %c, 1
  ret { i32, i32 } %z
}

define { i32, i32 } @same(ptr %p) {
  %s = call { i32, i32 } @mk(ptr %p)
  %a = extractvalue { i32, i32 } %s, 0
  call void @use(i32 %a)
  ret { i32, i32 } %s
}

define { i32, i32 } @merged(i1 %c, ptr %p, ptr %q) {
entry:
  br i1 %c, label %l, label %r

l:                                                ; preds = %entry
  %s = call { i32, i32 } @mk(ptr %p)
  %sa = extractvalue { i32, i32 } %s, 0
  %sb = extractvalue { i32, i32 } %s, 1
  call void @use(i32 %sa)
  call void @use(i32 %sb)
  br label %join

r:                                                ; preds = %entry
  %t = call { i32, i32 } @mk(ptr %q)
  %ta = extractvalue { i32, i32 } %t, 0
  %tb = extractvalue { i32, i32 } %t, 1
  call void @use(i32 %ta)
  call void @use(i32 %tb)
  br label %join

join:                                             ; preds = %r, %l
  %y.merged = phi { i32, i32 } [ %s, %l ], [ %t, %r ]
  ret { i32, i32 } %y.merged
}

define i32 @phi_of_extracts(i1 %c, ptr %p, ptr %q) {
entry:
  br i1 %c, label %l, label %r

l:                                                ; preds = %entry
  %s = call { i32, i32 } @mk(ptr %p)
  br label %join

r:                                                ; preds = %entry
  %t = call { i32, i32 } @mk(ptr %q)
  br label %join

join:                                             ; preds = %r, %l
  %s.pn = phi { i32, i32 } [ %s, %l ], [ %t, %r ]
  %a = extractvalue { i32, i32 } %s.pn, 1
  ret i32 %a
}

define i32 @identical_phis(i1 %c, i32 %x, i32 %y) {
entry:
  br i1 %c, label %l, label %join

l:                                                ; preds = %entry
  br label %join

join:                                             ; preds = %l, %entry
  %a = phi i32 [ %x, %l ], [ %y, %entry ]
  %s = shl i32 %a, 1
  ret i32 %s
}

define void @invoked(ptr %p) personality ptr @__gxx_personality_v0 {
  invoke void @h(ptr %p)
          to label %ok unwind label %lp

ok:                                               ; preds = %0
  invoke void @g(ptr nonnull %p)
          to label %done unwind label %lp

done:                                             ; preds = %ok
  ret void

lp:                                               ; preds = %ok, %0
  %l = landingpad { ptr, i32 }
          cleanup
  call void @g(ptr %p)
  resume { ptr, i32 } %l
}
