#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.select",
    format = "$condition `,` $trueValue `,` $falseValue attr-dict `:` type($condition) `,` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("fastmathFlags" = C::Dialect("llvm.fastmath")),
    types("condition" = Tp::Or(&[
        Tp::Int(
            Some(1),
            Some(Sign::Signless)
        ),
        Tp::Elem(&Tp::Int(
            Some(1),
            Some(Sign::Signless)
        ))
    ])),
    matches("all of {trueValue, falseValue, res} have same type" = Same(
        What::Type,
        &[
            "trueValue",
            "falseValue",
            "res"
        ]
    ))
)]
pub struct SelectOp<'a> {
    #[slot(condition_ty)]
    pub condition: ValueId,
    #[slot(res, name = "trueValue")]
    pub true_value: ValueId,
    #[slot(res, name = "falseValue")]
    pub false_value: ValueId,
    #[attr(name = "fastmathFlags", dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'a>>,
    pub condition_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept select_accept_0 {
            input: r#"llvm.func @omp_atomic_compare_float_neg_zero(%xf : !llvm.ptr, %ef : f32, %df : f32) {
  omp.atomic.compare %xf : !llvm.ptr {
  ^bb0(%xval : f32):
    %cmp = llvm.fcmp "oeq" %xval, %ef : f32
    %sel = llvm.select %cmp, %df, %xval : i1, f32
    omp.yield(%sel : f32)
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @omp_atomic_compare_float_neg_zero(%arg0: !llvm.ptr, %arg1: f32, %arg2: f32) {
    omp.atomic.compare %arg0 : !llvm.ptr {
    ^bb0(%arg3: f32):
      %0 = llvm.fcmp "oeq" %arg3, %arg1 : f32
      %1 = llvm.select %0, %arg2, %arg3 : i1, f32
      omp.yield(%1 : f32)
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "omp_atomic_compare_float_neg_zero", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: f32, %arg2: f32):
    "omp.atomic.compare"(%arg0) ({
    ^bb0(%arg3: f32):
      %0 = "llvm.fcmp"(%arg3, %arg1) <{fastmathFlags = #llvm.fastmath<none>, predicate = 1 : i64}> : (f32, f32) -> i1
      %1 = "llvm.select"(%0, %arg2, %arg3) <{fastmathFlags = #llvm.fastmath<none>}> : (i1, f32, f32) -> f32
      "omp.yield"(%1) : (f32) -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept select_accept_1 {
            input: r#"llvm.func @foo(%arg: i32)

llvm.func @func(%cond: i1, %arg0: !llvm.ptr {llvm.noalias}, %arg1: !llvm.ptr) {
  %selected = llvm.select %cond, %arg0, %arg1 : i1, !llvm.ptr
  %2 = llvm.load %selected : !llvm.ptr -> i32
  llvm.call @foo(%2) : (i32) -> ()
  llvm.return
}

llvm.func @multi_ptr_select(%cond: i1, %arg0: !llvm.ptr, %arg1: !llvm.ptr) {
  llvm.call @func(%cond, %arg0, %arg1) : (i1, !llvm.ptr, !llvm.ptr) -> ()
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @foo(i32)
  llvm.func @func(%arg0: i1, %arg1: !llvm.ptr {llvm.noalias}, %arg2: !llvm.ptr) {
    %0 = llvm.select %arg0, %arg1, %arg2 : i1, !llvm.ptr
    %1 = llvm.load %0 : !llvm.ptr -> i32
    llvm.call @foo(%1) : (i32) -> ()
    llvm.return
  }
  llvm.func @multi_ptr_select(%arg0: i1, %arg1: !llvm.ptr, %arg2: !llvm.ptr) {
    llvm.call @func(%arg0, %arg1, %arg2) : (i1, !llvm.ptr, !llvm.ptr) -> ()
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32)>, linkage = #llvm.linkage<external>, sym_name = "foo", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arg_attrs = [{}, {llvm.noalias}, {}], function_type = !llvm.func<void (i1, ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "func", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg3: i1, %arg4: !llvm.ptr, %arg5: !llvm.ptr):
    %0 = "llvm.select"(%arg3, %arg4, %arg5) <{fastmathFlags = #llvm.fastmath<none>}> : (i1, !llvm.ptr, !llvm.ptr) -> !llvm.ptr
    %1 = "llvm.load"(%0) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
    "llvm.call"(%1) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i1, ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "multi_ptr_select", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i1, %arg1: !llvm.ptr, %arg2: !llvm.ptr):
    "llvm.call"(%arg0, %arg1, %arg2) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @func, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 3, 0>}> : (i1, !llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept select_accept_2 {
            input: r#"llvm.func @omp_atomic_compare_weak(%x : !llvm.ptr, %e : i32, %d : i32) {
  omp.atomic.compare %x : !llvm.ptr {
  ^bb0(%xval : i32):
    %cmp = llvm.icmp "eq" %xval, %e : i32
    %sel = llvm.select %cmp, %d, %xval : i1, i32
    omp.yield(%sel : i32)
  } {weak}

  omp.atomic.compare memory_order(seq_cst) %x : !llvm.ptr {
  ^bb0(%xval : i32):
    %cmp = llvm.icmp "eq" %xval, %e : i32
    %sel = llvm.select %cmp, %d, %xval : i1, i32
    omp.yield(%sel : i32)
  } {weak}

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @omp_atomic_compare_weak(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32) {
    omp.atomic.compare %arg0 : !llvm.ptr {
    ^bb0(%arg3: i32):
      %0 = llvm.icmp "eq" %arg3, %arg1 : i32
      %1 = llvm.select %0, %arg2, %arg3 : i1, i32
      omp.yield(%1 : i32)
    } {weak}
    omp.atomic.compare memory_order(seq_cst) %arg0 : !llvm.ptr {
    ^bb0(%arg3: i32):
      %0 = llvm.icmp "eq" %arg3, %arg1 : i32
      %1 = llvm.select %0, %arg2, %arg3 : i1, i32
      omp.yield(%1 : i32)
    } {weak}
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "omp_atomic_compare_weak", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32):
    "omp.atomic.compare"(%arg0) <{weak}> ({
    ^bb0(%arg4: i32):
      %2 = "llvm.icmp"(%arg4, %arg1) <{predicate = 0 : i64}> : (i32, i32) -> i1
      %3 = "llvm.select"(%2, %arg2, %arg4) <{fastmathFlags = #llvm.fastmath<none>}> : (i1, i32, i32) -> i32
      "omp.yield"(%3) : (i32) -> ()
    }) : (!llvm.ptr) -> ()
    "omp.atomic.compare"(%arg0) <{memory_order = #omp<memoryorderkind seq_cst>, weak}> ({
    ^bb0(%arg3: i32):
      %0 = "llvm.icmp"(%arg3, %arg1) <{predicate = 0 : i64}> : (i32, i32) -> i1
      %1 = "llvm.select"(%0, %arg2, %arg3) <{fastmathFlags = #llvm.fastmath<none>}> : (i1, i32, i32) -> i32
      "omp.yield"(%1) : (i32) -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
