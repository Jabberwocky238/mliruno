#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op(
    "arm_sve.intr.psel",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(operands = [
        K::Vector,
        K::Vector,
        K::Integer
    ]),
    types(
        "p1" = Tp::And(&[
            Tp::ScalableVector,
            Tp::Rank(
                Cmp::Eq,
                1
            ),
            Tp::Elem(&Tp::Int(
                Some(1),
                Some(Sign::Signless)
            )),
            Tp::NumElements(
                Cmp::Eq,
                16
            )
        ]),
        "p2" = Tp::And(&[
            Tp::ScalableVector,
            Tp::Rank(
                Cmp::Eq,
                1
            ),
            Tp::Elem(&Tp::Int(
                Some(1),
                Some(Sign::Signless)
            )),
            Tp::Or(&[
                Tp::NumElements(
                    Cmp::Eq,
                    16
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    8
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    4
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    2
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    1
                )
            ])
        ]),
        "index" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    )
)]
pub struct PselIntrOp<'a> {
    #[slot(p1_ty)]
    pub p1: ValueId,
    #[slot(p2_ty)]
    pub p2: ValueId,
    #[slot(index_ty)]
    pub index: ValueId,
    pub p1_ty: Type<'a>,
    pub p2_ty: Type<'a>,
    #[dtype(is = i32)]
    pub index_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_psel_upstream {
            input: r#"llvm.func @arm_sve_psel(%pn: vector<[16]xi1>, %p1: vector<[2]xi1>, %p2: vector<[4]xi1>, %p3: vector<[8]xi1>, %p4: vector<[16]xi1>, %index: i32) {
  "arm_sve.intr.psel"(%pn, %p1, %index) : (vector<[16]xi1>, vector<[2]xi1>, i32) -> vector<[16]xi1>
  "arm_sve.intr.psel"(%pn, %p2, %index) : (vector<[16]xi1>, vector<[4]xi1>, i32) -> vector<[16]xi1>
  "arm_sve.intr.psel"(%pn, %p3, %index) : (vector<[16]xi1>, vector<[8]xi1>, i32) -> vector<[16]xi1>
  "arm_sve.intr.psel"(%pn, %p4, %index) : (vector<[16]xi1>, vector<[16]xi1>, i32) -> vector<[16]xi1>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @arm_sve_psel(%arg0: vector<[16]xi1>, %arg1: vector<[2]xi1>, %arg2: vector<[4]xi1>, %arg3: vector<[8]xi1>, %arg4: vector<[16]xi1>, %arg5: i32) {
    %0 = "arm_sve.intr.psel"(%arg0, %arg1, %arg5) : (vector<[16]xi1>, vector<[2]xi1>, i32) -> vector<[16]xi1>
    %1 = "arm_sve.intr.psel"(%arg0, %arg2, %arg5) : (vector<[16]xi1>, vector<[4]xi1>, i32) -> vector<[16]xi1>
    %2 = "arm_sve.intr.psel"(%arg0, %arg3, %arg5) : (vector<[16]xi1>, vector<[8]xi1>, i32) -> vector<[16]xi1>
    %3 = "arm_sve.intr.psel"(%arg0, %arg4, %arg5) : (vector<[16]xi1>, vector<[16]xi1>, i32) -> vector<[16]xi1>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<[16]xi1>, vector<[2]xi1>, vector<[4]xi1>, vector<[8]xi1>, vector<[16]xi1>, i32)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_psel", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<[16]xi1>, %arg1: vector<[2]xi1>, %arg2: vector<[4]xi1>, %arg3: vector<[8]xi1>, %arg4: vector<[16]xi1>, %arg5: i32):
    %0 = "arm_sve.intr.psel"(%arg0, %arg1, %arg5) : (vector<[16]xi1>, vector<[2]xi1>, i32) -> vector<[16]xi1>
    %1 = "arm_sve.intr.psel"(%arg0, %arg2, %arg5) : (vector<[16]xi1>, vector<[4]xi1>, i32) -> vector<[16]xi1>
    %2 = "arm_sve.intr.psel"(%arg0, %arg3, %arg5) : (vector<[16]xi1>, vector<[8]xi1>, i32) -> vector<[16]xi1>
    %3 = "arm_sve.intr.psel"(%arg0, %arg4, %arg5) : (vector<[16]xi1>, vector<[16]xi1>, i32) -> vector<[16]xi1>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
