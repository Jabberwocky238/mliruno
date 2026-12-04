#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.uitofp", format = "(`nneg` $nonNeg^)? $arg attr-dict `:` type($arg) `to` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("nonNeg" = C::Unit))]
pub struct UIToFPOp<'a> {
    #[slot(arg_ty)]
    pub arg: ValueId,
    #[attr(name = "nonNeg")]
    pub non_neg: bool,
    pub arg_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept uitofp_accept_0 {
            input: r#"llvm.func @nnegflag_func(%arg0: i32) {
  %0 = llvm.zext nneg %arg0 : i32 to i64
  %1 = llvm.uitofp nneg %arg0 : i32 to f32
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nnegflag_func(%arg0: i32) {
    %0 = llvm.zext nneg %arg0 : i32 to i64
    %1 = llvm.uitofp nneg %arg0 : i32 to f32
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32)>, linkage = #llvm.linkage<external>, sym_name = "nnegflag_func", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    %0 = "llvm.zext"(%arg0) <{nonNeg}> : (i32) -> i64
    %1 = "llvm.uitofp"(%arg0) <{nonNeg}> : (i32) -> f32
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
