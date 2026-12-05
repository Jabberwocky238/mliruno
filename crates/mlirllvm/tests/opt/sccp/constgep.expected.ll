
%struct.body = type { [3 x double], [3 x double], double }

@bs = global [3 x %struct.body] zeroinitializer, align 16

define double @f() {
entry:
  br label %l

l:                                                ; preds = %entry
  %v = load double, ptr getelementptr inbounds nuw (i8, ptr @bs, i64 128), align 8
  br label %x

x:                                                ; preds = %l
  ret double %v
}
