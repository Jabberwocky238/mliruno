
declare void @clobber(ptr)

define i32 @join(ptr %p, i1 %c) {
entry:
  br i1 %c, label %a, label %b

a:                                                ; preds = %entry
  store i32 1, ptr %p, align 4
  br label %m

b:                                                ; preds = %entry
  store i32 2, ptr %p, align 4
  br label %m

m:                                                ; preds = %b, %a
  %v = phi i32 [ 2, %b ], [ 1, %a ]
  ret i32 %v
}

define i32 @pre(ptr %p, i1 %c) {
entry:
  br i1 %c, label %a, label %b

a:                                                ; preds = %entry
  store i32 1, ptr %p, align 4
  br label %m

b:                                                ; preds = %entry
  call void @clobber(ptr %p)
  %v.pre = load i32, ptr %p, align 4
  br label %m

m:                                                ; preds = %b, %a
  %v = phi i32 [ %v.pre, %b ], [ 1, %a ]
  ret i32 %v
}

define i32 @split(ptr %p, i1 %c, i1 %d) {
entry:
  call void @clobber(ptr %p)
  br i1 %c, label %a, label %b

a:                                                ; preds = %entry
  store i32 1, ptr %p, align 4
  br label %m

b:                                                ; preds = %entry
  br i1 %d, label %b.m_crit_edge, label %x

b.m_crit_edge:                                    ; preds = %b
  %v.pre = load i32, ptr %p, align 4
  br label %m

x:                                                ; preds = %b
  ret i32 0

m:                                                ; preds = %b.m_crit_edge, %a
  %v = phi i32 [ %v.pre, %b.m_crit_edge ], [ 1, %a ]
  ret i32 %v
}

define i32 @hoist(ptr %p, i1 %c, i1 %d) {
entry:
  call void @clobber(ptr %p)
  br i1 %c, label %a, label %b

a:                                                ; preds = %entry
  store i32 1, ptr %p, align 4
  br label %m

b:                                                ; preds = %entry
  %v.pre = load i32, ptr %p, align 4
  br i1 %d, label %m, label %x

x:                                                ; preds = %b
  ret i32 %v.pre

m:                                                ; preds = %b, %a
  %v = phi i32 [ %v.pre, %b ], [ 1, %a ]
  ret i32 %v
}

define i32 @loop(i32 %n, i1 %c) {
entry:
  %p = alloca i32, align 4
  call void @clobber(ptr %p)
  %v.pre1 = load i32, ptr %p, align 4
  br label %h

h:                                                ; preds = %l, %entry
  %v = phi i32 [ %v.pre1, %entry ], [ %v2, %l ]
  %i = phi i32 [ 0, %entry ], [ %i1, %l ]
  %s = phi i32 [ 0, %entry ], [ %s1, %l ]
  %s1 = add i32 %s, %v
  br i1 %c, label %cl, label %l

cl:                                               ; preds = %h
  call void @clobber(ptr %p)
  %v.pre = load i32, ptr %p, align 4
  br label %l

l:                                                ; preds = %cl, %h
  %v2 = phi i32 [ %v.pre, %cl ], [ %v, %h ]
  %i1 = add i32 %i, 1
  %e = icmp eq i32 %i1, %n
  br i1 %e, label %x, label %h

x:                                                ; preds = %l
  ret i32 %s1
}
