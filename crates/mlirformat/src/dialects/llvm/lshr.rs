#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.lshr", format = "(`exact` $isExact^)? $lhs `,` $rhs attr-dict `:` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects(), ods("isExact" = C::Unit))]
pub struct LShrOp<'a> {
    #[slot(res)]
    pub lhs: ValueId,
    #[slot(res)]
    pub rhs: ValueId,
    #[attr(name = "isExact")]
    pub is_exact: bool,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept lshr_accept_0 {
            input: r#"llvm.func @exactflag_func(%arg0: i64, %arg1: i64) {
  %0 = llvm.udiv exact %arg0, %arg1 : i64
  %1 = llvm.sdiv exact %arg0, %arg1 : i64
  %2 = llvm.lshr exact %arg0, %arg1 : i64
  %3 = llvm.ashr exact %arg0, %arg1 : i64
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @exactflag_func(%arg0: i64, %arg1: i64) {
    %0 = llvm.udiv exact %arg0, %arg1 : i64
    %1 = llvm.sdiv exact %arg0, %arg1 : i64
    %2 = llvm.lshr exact %arg0, %arg1 : i64
    %3 = llvm.ashr exact %arg0, %arg1 : i64
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i64, i64)>, linkage = #llvm.linkage<external>, sym_name = "exactflag_func", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i64, %arg1: i64):
    %0 = "llvm.udiv"(%arg0, %arg1) <{isExact}> : (i64, i64) -> i64
    %1 = "llvm.sdiv"(%arg0, %arg1) <{isExact}> : (i64, i64) -> i64
    %2 = "llvm.lshr"(%arg0, %arg1) <{isExact}> : (i64, i64) -> i64
    %3 = "llvm.ashr"(%arg0, %arg1) <{isExact}> : (i64, i64) -> i64
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
