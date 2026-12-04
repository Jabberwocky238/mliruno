@g = global i32 0
@k = constant i32 7

declare void @f()

define void @diamond(i1 %c, ptr %p, i8 %a, i8 %b) {
entry:
  br i1 %c, label %then, label %else

then:
  %x = add i8 %a, 1
  store i8 %x, ptr %p, align 1
  br label %join

else:
  %y = mul i8 %b, 3
  store i8 %y, ptr %p, align 1
  br label %join

join:
  ret void
}

define void @triangle(i1 %c, ptr %p, i32 %a, i32 %b) {
entry:
  store i32 %a, ptr %p, align 4
  br i1 %c, label %then, label %join

then:
  store i32 %b, ptr %p, align 4
  br label %join

join:
  ret void
}

define void @triangle_call(i1 %c, ptr %p, i32 %a, i32 %b) {
entry:
  store i32 %a, ptr %p, align 4
  br i1 %c, label %then, label %join

then:
  call void @f()
  store i32 %b, ptr %p, align 4
  br label %join

join:
  ret void
}

define void @same_value(i1 %c, ptr %p, i32 %a) {
entry:
  br i1 %c, label %then, label %else

then:
  store i32 %a, ptr %p, align 4
  br label %join

else:
  store i32 %a, ptr %p, align 4
  br label %join

join:
  ret void
}

define void @different_align(i1 %c, ptr %p, i32 %a, i32 %b) {
entry:
  br i1 %c, label %then, label %else

then:
  store i32 %a, ptr %p, align 4
  br label %join

else:
  store i32 %b, ptr %p, align 2
  br label %join

join:
  ret void
}

define void @dead_stores(ptr %p, i32 %a, i32 %b) {
  store i32 %a, ptr %p, align 4
  %x = add i32 %a, %b
  store i32 %x, ptr %p, align 4
  %l = load i32, ptr %p, align 4
  store i32 %l, ptr %p, align 4
  store i32 undef, ptr %p, align 4
  ret void
}

define void @dead_places(i32 %a) {
  %s = alloca i32, align 4
  store i32 %a, ptr %s, align 4
  store i32 7, ptr @k, align 4
  store i32 %a, ptr @g, align 4
  ret void
}
