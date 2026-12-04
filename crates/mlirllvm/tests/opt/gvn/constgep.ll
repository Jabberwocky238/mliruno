@a = internal global i32 3, align 4
@b = internal thread_local global [4 x i64] [i64 1, i64 2, i64 3, i64 4], align 8
@s = internal global { i32, i32, [2 x i64] } zeroinitializer, align 8

define i32 @other_global(i64 %x) {
  %1 = load i32, ptr @a, align 4
  store i64 %x, ptr getelementptr inbounds ([4 x i64], ptr @b, i64 0, i64 2), align 8
  %2 = load i32, ptr @a, align 4
  %3 = add i32 %1, %2
  ret i32 %3
}

define i32 @other_field(i32 %x) {
  %1 = load i32, ptr @s, align 8
  store i32 %x, ptr getelementptr inbounds ({ i32, i32, [2 x i64] }, ptr @s, i64 0, i32 1), align 4
  %2 = load i32, ptr @s, align 8
  %3 = add i32 %1, %2
  ret i32 %3
}

define i64 @same_element(i64 %x) {
  store i64 %x, ptr getelementptr inbounds (i8, ptr @s, i64 8), align 8
  %1 = load i64, ptr getelementptr inbounds ({ i32, i32, [2 x i64] }, ptr @s, i64 0, i32 2, i64 0), align 8
  ret i64 %1
}

define i32 @overlapping(i64 %x) {
  %1 = load i32, ptr getelementptr inbounds (i8, ptr @s, i64 4), align 4
  store i64 %x, ptr @s, align 8
  %2 = load i32, ptr getelementptr inbounds (i8, ptr @s, i64 4), align 4
  %3 = add i32 %1, %2
  ret i32 %3
}
