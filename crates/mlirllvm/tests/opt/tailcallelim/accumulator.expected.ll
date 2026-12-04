
define i32 @fact(i32 %n) {
entry:
  br label %tailrecurse

tailrecurse:                                      ; preds = %rec, %entry
  %accumulator.tr = phi i32 [ 1, %entry ], [ %r, %rec ]
  %n.tr = phi i32 [ %n, %entry ], [ %m, %rec ]
  %c = icmp sle i32 %n.tr, 1
  br i1 %c, label %base, label %rec

rec:                                              ; preds = %tailrecurse
  %m = sub nsw i32 %n.tr, 1
  %r = mul i32 %n.tr, %accumulator.tr
  br label %tailrecurse

base:                                             ; preds = %tailrecurse
  %accumulator.ret.tr = mul i32 1, %accumulator.tr
  ret i32 %accumulator.ret.tr
}

define i64 @sum(ptr %p, i64 %n) {
entry:
  br label %tailrecurse

tailrecurse:                                      ; preds = %rec, %entry
  %accumulator.tr = phi i64 [ 0, %entry ], [ %r, %rec ]
  %n.tr = phi i64 [ %n, %entry ], [ %m, %rec ]
  %c = icmp eq i64 %n.tr, 0
  br i1 %c, label %base, label %rec

rec:                                              ; preds = %tailrecurse
  %m = add i64 %n.tr, -1
  %q = getelementptr i64, ptr %p, i64 %m
  %v = load i64, ptr %q, align 4
  %r = add i64 %accumulator.tr, %v
  br label %tailrecurse

base:                                             ; preds = %tailrecurse
  %accumulator.ret.tr = add i64 %accumulator.tr, 0
  ret i64 %accumulator.ret.tr
}

define double @fsum(double %x, i32 %n) {
entry:
  br label %tailrecurse

tailrecurse:                                      ; preds = %rec, %entry
  %accumulator.tr = phi double [ -0.000000e+00, %entry ], [ %r, %rec ]
  %n.tr = phi i32 [ %n, %entry ], [ %m, %rec ]
  %c = icmp eq i32 %n.tr, 0
  br i1 %c, label %base, label %rec

rec:                                              ; preds = %tailrecurse
  %m = sub i32 %n.tr, 1
  %r = fadd reassoc nsz double %x, %accumulator.tr
  br label %tailrecurse

base:                                             ; preds = %tailrecurse
  %accumulator.ret.tr = fadd reassoc nsz double 0.000000e+00, %accumulator.tr
  ret double %accumulator.ret.tr
}

define i32 @mixed(i32 %n) {
entry:
  br label %tailrecurse

tailrecurse:                                      ; preds = %plain, %acc, %entry
  %accumulator.tr = phi i32 [ 0, %entry ], [ %r, %acc ], [ %accumulator.tr, %plain ]
  %n.tr = phi i32 [ %n, %entry ], [ %m, %acc ], [ %h, %plain ]
  %ret.tr = phi i32 [ poison, %entry ], [ %ret.tr, %acc ], [ %current.ret.tr, %plain ]
  %ret.known.tr = phi i1 [ false, %entry ], [ %ret.known.tr, %acc ], [ true, %plain ]
  %c = icmp ult i32 %n.tr, 3
  br i1 %c, label %base, label %more

more:                                             ; preds = %tailrecurse
  %d = icmp ult i32 %n.tr, 100
  br i1 %d, label %acc, label %plain

acc:                                              ; preds = %more
  %m = sub i32 %n.tr, 1
  %r = add i32 %accumulator.tr, %n.tr
  br label %tailrecurse

plain:                                            ; preds = %more
  %h = lshr i32 %n.tr, 1
  %accumulator.ret.tr = add i32 %accumulator.tr, 7
  %current.ret.tr = select i1 %ret.known.tr, i32 %ret.tr, i32 %accumulator.ret.tr
  br label %tailrecurse

base:                                             ; preds = %tailrecurse
  %accumulator.ret.tr2 = add i32 %accumulator.tr, %n.tr
  %current.ret.tr1 = select i1 %ret.known.tr, i32 %ret.tr, i32 %accumulator.ret.tr2
  ret i32 %current.ret.tr1
}
