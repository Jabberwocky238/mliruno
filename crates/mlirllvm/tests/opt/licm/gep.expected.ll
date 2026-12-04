
@b = global [24 x [24 x double]] zeroinitializer, align 8

define double @column(i32 %j) {
entry:
  %jj = sext i32 %j to i64
  %invariant.gep = getelementptr [24 x double], ptr @b, i64 0, i64 %jj
  br label %head

head:                                             ; preds = %body, %entry
  %k = phi i32 [ 0, %entry ], [ %k1, %body ]
  %s = phi double [ 0.000000e+00, %entry ], [ %s1, %body ]
  %c = icmp slt i32 %k, 24
  br i1 %c, label %body, label %exit

body:                                             ; preds = %head
  %kk = sext i32 %k to i64
  %gep = getelementptr [24 x [24 x double]], ptr %invariant.gep, i64 0, i64 %kk
  %v = load double, ptr %gep, align 8
  %s1 = fadd double %s, %v
  %k1 = add nsw i32 %k, 1
  br label %head

exit:                                             ; preds = %head
  %s.lcssa = phi double [ %s, %head ]
  ret double %s.lcssa
}

define double @nonneg(i32 %j) {
entry:
  %jj = zext i32 %j to i64
  %invariant.gep = getelementptr inbounds [24 x double], ptr @b, i64 0, i64 %jj
  br label %head

head:                                             ; preds = %body, %entry
  %k = phi i64 [ 0, %entry ], [ %k1, %body ]
  %s = phi double [ 0.000000e+00, %entry ], [ %s1, %body ]
  %c = icmp ult i64 %k, 24
  br i1 %c, label %body, label %exit

body:                                             ; preds = %head
  %gep = getelementptr inbounds [24 x [24 x double]], ptr %invariant.gep, i64 0, i64 %k
  %v = load double, ptr %gep, align 8
  %s1 = fadd double %s, %v
  %k1 = add nuw nsw i64 %k, 1
  br label %head

exit:                                             ; preds = %head
  %s.lcssa = phi double [ %s, %head ]
  ret double %s.lcssa
}

define double @two_uses(i32 %j) {
entry:
  %jj = sext i32 %j to i64
  br label %head

head:                                             ; preds = %body, %entry
  %k = phi i32 [ 0, %entry ], [ %k1, %body ]
  %s = phi double [ 0.000000e+00, %entry ], [ %s2, %body ]
  %c = icmp slt i32 %k, 24
  br i1 %c, label %body, label %exit

body:                                             ; preds = %head
  %kk = sext i32 %k to i64
  %row = getelementptr inbounds [24 x [24 x double]], ptr @b, i64 0, i64 %kk
  %p = getelementptr inbounds [24 x double], ptr %row, i64 0, i64 %jj
  %v = load double, ptr %p, align 8
  %w = load double, ptr %row, align 8
  %s1 = fadd double %s, %v
  %s2 = fadd double %s1, %w
  %k1 = add nsw i32 %k, 1
  br label %head

exit:                                             ; preds = %head
  %s.lcssa = phi double [ %s, %head ]
  ret double %s.lcssa
}
