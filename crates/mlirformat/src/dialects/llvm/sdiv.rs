#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.sdiv",
    format = "(`exact` $isExact^)? $lhs `,` $rhs attr-dict `:` type($res)",
    results(res),
    traits(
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
pub struct SDivOp<'a> {
    #[slot(res)]
    pub lhs: ValueId,
    #[slot(res)]
    pub rhs: ValueId,
    #[attr(name = "isExact")]
    pub is_exact: bool,
    pub res: Type<'a>,
}


impl<'a> crate::ConditionallySpeculatable<'a> for SDivOp<'a> {
    /// `SDivOp::getSpeculatability` (LLVMDialect.cpp): `X / 0` and `INT_MIN / -1` are UB
    fn get_speculatability<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> crate::Speculatability {
        crate::interfaces::div_speculatability(ssa, SDivOp::rhs(ssa, op), true)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept sdiv_accept_0 {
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
        accept sdiv_cover_0 {
            input: r#"func.func @no_speculate_sdiv(
    %num: i32, %denom: i32, %lb: index, %ub: index, %step: index) {
  scf.for %i = %lb to %ub step %step {
    %val = llvm.sdiv %num, %denom : i32
  }

  return
}
"#,
            custom: r#"module {
  func.func @no_speculate_sdiv(%arg0: i32, %arg1: i32, %arg2: index, %arg3: index, %arg4: index) {
    scf.for %arg5 = %arg2 to %arg3 step %arg4 {
      %0 = llvm.sdiv %arg0, %arg1 : i32
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32, index, index, index) -> (), sym_name = "no_speculate_sdiv"}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: index, %arg3: index, %arg4: index):
    "scf.for"(%arg2, %arg3, %arg4) ({
    ^bb0(%arg5: index):
      %0 = "llvm.sdiv"(%arg0, %arg1) : (i32, i32) -> i32
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
