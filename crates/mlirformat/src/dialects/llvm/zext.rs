#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.zext",
    format = "(`nneg` $nonNeg^)? $arg attr-dict `:` type($arg) `to` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("nonNeg" = C::Unit),
    types(
        "arg" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::Elem(&Tp::Int(
                None,
                Some(Sign::Signless)
            ))
        ]),
        "res" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::Elem(&Tp::Int(
                None,
                Some(Sign::Signless)
            ))
        ])
    )
)]
pub struct ZExtOp<'a> {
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
        accept zext_accept_0 {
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
        accept zext_accept_1 {
            input: r#"llvm.func @zero_integer() -> i64 {
  %zero = llvm.mlir.zero : i32
  %zero_extended = llvm.zext %zero : i32 to i64
  llvm.return %zero_extended : i64
}
"#,
            custom: r#"module {
  llvm.func @zero_integer() -> i64 {
    %0 = llvm.mlir.zero : i32
    %1 = llvm.zext %0 : i32 to i64
    llvm.return %1 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i64 ()>, linkage = #llvm.linkage<external>, sym_name = "zero_integer", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.zero"() : () -> i32
    %1 = "llvm.zext"(%0) : (i32) -> i64
    "llvm.return"(%1) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept zext_accept_2 {
            input: r#"llvm.func @zext_basic() -> i64 {
  %0 = llvm.mlir.constant(1 : i32) : i32
  %1 = llvm.zext %0 : i32 to i64
  llvm.return %1 : i64
}

llvm.func @zext_neg() -> i64 {
  %0 = llvm.mlir.constant(-1 : i32) : i32
  %1 = llvm.zext %0 : i32 to i64
  llvm.return %1 : i64
}
"#,
            custom: r#"module {
  llvm.func @zext_basic() -> i64 {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.zext %0 : i32 to i64
    llvm.return %1 : i64
  }
  llvm.func @zext_neg() -> i64 {
    %0 = llvm.mlir.constant(-1 : i32) : i32
    %1 = llvm.zext %0 : i32 to i64
    llvm.return %1 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i64 ()>, linkage = #llvm.linkage<external>, sym_name = "zext_basic", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %2 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %3 = "llvm.zext"(%2) : (i32) -> i64
    "llvm.return"(%3) : (i64) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i64 ()>, linkage = #llvm.linkage<external>, sym_name = "zext_neg", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = -1 : i32}> : () -> i32
    %1 = "llvm.zext"(%0) : (i32) -> i64
    "llvm.return"(%1) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
