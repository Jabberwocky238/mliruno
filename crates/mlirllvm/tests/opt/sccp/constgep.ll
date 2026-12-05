; SCCP of a gep of constants: the constant expression, an i8 offset from the global
; (SymbolicallyEvaluateGEP), what uses it then of the constant.

%struct.body = type { [3 x double], [3 x double], double }

@bs = global [3 x %struct.body] zeroinitializer, align 16

define double @f() {
entry:
  br label %l

l:
  %i = phi i64 [ 2, %entry ], [ %n, %l ]
  %p = getelementptr inbounds nuw [3 x %struct.body], ptr @bs, i64 0, i64 %i
  %q = getelementptr inbounds nuw i8, ptr %p, i64 16
  %v = load double, ptr %q, align 8
  %n = add nuw nsw i64 %i, 1
  %c = icmp eq i64 %n, 3
  br i1 %c, label %x, label %l

x:
  ret double %v
}
