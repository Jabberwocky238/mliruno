#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.assume",
    format = "$cond (custom<OpBundles>($op_bundle_operands, type($op_bundle_operands), $op_bundle_tags)^)? `:` type($cond) attr-dict",
    ods("op_bundle_sizes" = C::DenseArray {
        elem: Elem::Int(32),
        order: None,
        min: None
    }),
    types("cond" = Tp::Int(
        Some(1),
        Some(Sign::Signless)
    ))
)]
pub struct AssumeOp<'a> {
    #[slot(cond_ty)]
    pub cond: ValueId,
    #[slot(op_bundle_operands_ty, groups = "op_bundle_sizes")]
    pub op_bundle_operands: Vec<ValueId>,
    #[attr(dense = "i32")]
    pub op_bundle_sizes: Attribute<'a>,
    pub op_bundle_tags: Option<Attribute<'a>>,
    #[dtype(is = i1)]
    pub cond_ty: Type<'a>,
    pub op_bundle_operands_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_assume_upstream {
            input: r#"llvm.func @assume_without_opbundles(%cond: i1) {
  llvm.intr.assume %cond : i1
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @assume_without_opbundles(%arg0: i1) {
    llvm.intr.assume %arg0 : i1
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i1)>, linkage = #llvm.linkage<external>, sym_name = "assume_without_opbundles", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i1):
    "llvm.intr.assume"(%arg0) <{op_bundle_sizes = array<i32>}> : (i1) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept intr_assume_cover_0 {
            input: r#"llvm.func @assume_with_opbundles(%p: !llvm.ptr) {
  %true = llvm.mlir.constant(true) : i1
  %0 = llvm.mlir.constant(8 : i32) : i32
  llvm.intr.assume %true ["align"(%p, %0 : !llvm.ptr, i32)] : i1
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @assume_with_opbundles(%arg0: !llvm.ptr) {
    %0 = llvm.mlir.constant(true) : i1
    %1 = llvm.mlir.constant(8 : i32) : i32
    llvm.intr.assume %0 ["align"(%arg0, %1 : !llvm.ptr, i32)] : i1
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "assume_with_opbundles", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "llvm.mlir.constant"() <{value = true}> : () -> i1
    %1 = "llvm.mlir.constant"() <{value = 8 : i32}> : () -> i32
    "llvm.intr.assume"(%0, %arg0, %1) <{op_bundle_sizes = array<i32: 2>, op_bundle_tags = ["align"]}> : (i1, !llvm.ptr, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
