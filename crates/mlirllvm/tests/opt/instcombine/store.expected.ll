
@g = global i32 0
@k = constant i32 7

declare void @f()

define void @diamond(i1 %c, ptr %p, i8 %a, i8 %b) {
entry:
  br i1 %c, label %then, label %else

then:                                             ; preds = %entry
  %x = add i8 %a, 1
  br label %join

else:                                             ; preds = %entry
  %y = mul i8 %b, 3
  br label %join

join:                                             ; preds = %else, %then
  %storemerge = phi i8 [ %y, %else ], [ %x, %then ]
  store i8 %storemerge, ptr %p, align 1
  ret void
}

define void @triangle(i1 %c, ptr %p, i32 %a, i32 %b) {
entry:
  br i1 %c, label %then, label %join

then:                                             ; preds = %entry
  br label %join

join:                                             ; preds = %then, %entry
  %storemerge = phi i32 [ %b, %then ], [ %a, %entry ]
  store i32 %storemerge, ptr %p, align 4
  ret void
}

define void @triangle_call(i1 %c, ptr %p, i32 %a, i32 %b) {
entry:
  store i32 %a, ptr %p, align 4
  br i1 %c, label %then, label %join

then:                                             ; preds = %entry
  call void @f()
  store i32 %b, ptr %p, align 4
  br label %join

join:                                             ; preds = %then, %entry
  ret void
}

define void @same_value(i1 %c, ptr %p, i32 %a) {
entry:
  br i1 %c, label %then, label %else

then:                                             ; preds = %entry
  br label %join

else:                                             ; preds = %entry
  br label %join

join:                                             ; preds = %else, %then
  store i32 %a, ptr %p, align 4
  ret void
}

define void @different_align(i1 %c, ptr %p, i32 %a, i32 %b) {
entry:
  br i1 %c, label %then, label %else

then:                                             ; preds = %entry
  store i32 %a, ptr %p, align 4
  br label %join

else:                                             ; preds = %entry
  store i32 %b, ptr %p, align 2
  br label %join

join:                                             ; preds = %else, %then
  ret void
}

define void @dead_stores(ptr %p, i32 %a, i32 %b) {
  ret void
}

define void @dead_places(i32 %a) {
  store i32 %a, ptr @g, align 4
  ret void
}
