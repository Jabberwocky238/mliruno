define i32 @f(i32 noundef %0, i1 %1) {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  store i32 %0, ptr %3, align 4
  br i1 %1, label %5, label %7

5:
  %6 = load i32, ptr %3, align 4
  store i32 %6, ptr %4, align 4
  br label %8

7:
  store i32 7, ptr %4, align 4
  br label %8

8:
  %9 = load i32, ptr %4, align 4
  ret i32 %9
}
