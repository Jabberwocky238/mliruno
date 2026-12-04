#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.assume", format = "$cond ( custom<OpBundles>($op_bundle_operands, type($op_bundle_operands), $op_bundle_tags)^)? `:` type($cond) attr-dict", ods("op_bundle_sizes" = C::DenseArray { elem: Elem::Int(32), order: None, min: None }))]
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
    }
}
