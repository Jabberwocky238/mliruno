#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.lshr",
    format = "(`exact` $isExact^)? $lhs `,` $rhs attr-dict `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultType
    ),
    effects(),
    ods("isExact" = C::Unit),
    types(
        "lhs" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::Elem(&Tp::Int(
                None,
                Some(Sign::Signless)
            ))
        ]),
        "rhs" = Tp::Or(&[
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
        accept lshr_cover_0 {
            input: r#"llvm.func @vector_ops(%arg0: vector<4xf32>, %arg1: vector<4xi1>, %arg2: vector<4xi64>) -> vector<4xf32> {
  %0 = llvm.mlir.constant(dense<4.200000e+01> : vector<4xf32>) : vector<4xf32>
  %1 = llvm.fadd %arg0, %0 : vector<4xf32>
  %2 = llvm.select %arg1, %1, %arg0 : vector<4xi1>, vector<4xf32>
  %3 = llvm.sdiv %arg2, %arg2 : vector<4xi64>
  %4 = llvm.udiv %arg2, %arg2 : vector<4xi64>
  %5 = llvm.srem %arg2, %arg2 : vector<4xi64>
  %6 = llvm.urem %arg2, %arg2 : vector<4xi64>
  %7 = llvm.fdiv %arg0, %0 : vector<4xf32>
  %8 = llvm.frem %arg0, %0 : vector<4xf32>
  %9 = llvm.and %arg2, %arg2 : vector<4xi64>
  %10 = llvm.or %arg2, %arg2 : vector<4xi64>
  %11 = llvm.xor %arg2, %arg2 : vector<4xi64>
  %12 = llvm.shl %arg2, %arg2 : vector<4xi64>
  %13 = llvm.lshr %arg2, %arg2 : vector<4xi64>
  %14 = llvm.ashr %arg2, %arg2 : vector<4xi64>
  llvm.return %1 : vector<4xf32>
}
"#,
            custom: r#"module {
  llvm.func @vector_ops(%arg0: vector<4xf32>, %arg1: vector<4xi1>, %arg2: vector<4xi64>) -> vector<4xf32> {
    %0 = llvm.mlir.constant(dense<4.200000e+01> : vector<4xf32>) : vector<4xf32>
    %1 = llvm.fadd %arg0, %0 : vector<4xf32>
    %2 = llvm.select %arg1, %1, %arg0 : vector<4xi1>, vector<4xf32>
    %3 = llvm.sdiv %arg2, %arg2 : vector<4xi64>
    %4 = llvm.udiv %arg2, %arg2 : vector<4xi64>
    %5 = llvm.srem %arg2, %arg2 : vector<4xi64>
    %6 = llvm.urem %arg2, %arg2 : vector<4xi64>
    %7 = llvm.fdiv %arg0, %0 : vector<4xf32>
    %8 = llvm.frem %arg0, %0 : vector<4xf32>
    %9 = llvm.and %arg2, %arg2 : vector<4xi64>
    %10 = llvm.or %arg2, %arg2 : vector<4xi64>
    %11 = llvm.xor %arg2, %arg2 : vector<4xi64>
    %12 = llvm.shl %arg2, %arg2 : vector<4xi64>
    %13 = llvm.lshr %arg2, %arg2 : vector<4xi64>
    %14 = llvm.ashr %arg2, %arg2 : vector<4xi64>
    llvm.return %1 : vector<4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<4xf32> (vector<4xf32>, vector<4xi1>, vector<4xi64>)>, linkage = #llvm.linkage<external>, sym_name = "vector_ops", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<4xf32>, %arg1: vector<4xi1>, %arg2: vector<4xi64>):
    %0 = "llvm.mlir.constant"() <{value = dense<4.200000e+01> : vector<4xf32>}> : () -> vector<4xf32>
    %1 = "llvm.fadd"(%arg0, %0) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<4xf32>, vector<4xf32>) -> vector<4xf32>
    %2 = "llvm.select"(%arg1, %1, %arg0) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<4xi1>, vector<4xf32>, vector<4xf32>) -> vector<4xf32>
    %3 = "llvm.sdiv"(%arg2, %arg2) : (vector<4xi64>, vector<4xi64>) -> vector<4xi64>
    %4 = "llvm.udiv"(%arg2, %arg2) : (vector<4xi64>, vector<4xi64>) -> vector<4xi64>
    %5 = "llvm.srem"(%arg2, %arg2) : (vector<4xi64>, vector<4xi64>) -> vector<4xi64>
    %6 = "llvm.urem"(%arg2, %arg2) : (vector<4xi64>, vector<4xi64>) -> vector<4xi64>
    %7 = "llvm.fdiv"(%arg0, %0) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<4xf32>, vector<4xf32>) -> vector<4xf32>
    %8 = "llvm.frem"(%arg0, %0) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<4xf32>, vector<4xf32>) -> vector<4xf32>
    %9 = "llvm.and"(%arg2, %arg2) : (vector<4xi64>, vector<4xi64>) -> vector<4xi64>
    %10 = "llvm.or"(%arg2, %arg2) : (vector<4xi64>, vector<4xi64>) -> vector<4xi64>
    %11 = "llvm.xor"(%arg2, %arg2) : (vector<4xi64>, vector<4xi64>) -> vector<4xi64>
    %12 = "llvm.shl"(%arg2, %arg2) <{overflowFlags = 0 : i32}> : (vector<4xi64>, vector<4xi64>) -> vector<4xi64>
    %13 = "llvm.lshr"(%arg2, %arg2) : (vector<4xi64>, vector<4xi64>) -> vector<4xi64>
    %14 = "llvm.ashr"(%arg2, %arg2) : (vector<4xi64>, vector<4xi64>) -> vector<4xi64>
    "llvm.return"(%1) : (vector<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
