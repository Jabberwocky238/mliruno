#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op(
    "arm_sve.intr.convert.to.svbool",
    results(res),
    kinds(operands = [K::Vector]),
    types("mask" = Tp::And(&[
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
    ]))
)]
pub struct ConvertToSvboolIntrOp<'a> {
    #[slot(mask_ty)]
    pub mask: ValueId,
    pub mask_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_convert_to_svbool_upstream {
            input: r#"llvm.func @arm_sve_convert_to_svbool(
                                       %nxv8i1  : vector<[8]xi1>,
                                       %nxv4i1  : vector<[4]xi1>,
                                       %nxv2i1  : vector<[2]xi1>,
                                       %nxv1i1  : vector<[1]xi1>
) {
  %res0 = "arm_sve.intr.convert.to.svbool"(%nxv8i1)
    : (vector<[8]xi1>) -> vector<[16]xi1>
  %res1 = "arm_sve.intr.convert.to.svbool"(%nxv4i1)
    : (vector<[4]xi1>) -> vector<[16]xi1>
  %res2 = "arm_sve.intr.convert.to.svbool"(%nxv2i1)
    : (vector<[2]xi1>) -> vector<[16]xi1>
  %res3 = "arm_sve.intr.convert.to.svbool"(%nxv1i1)
    : (vector<[1]xi1>) -> vector<[16]xi1>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @arm_sve_convert_to_svbool(%arg0: vector<[8]xi1>, %arg1: vector<[4]xi1>, %arg2: vector<[2]xi1>, %arg3: vector<[1]xi1>) {
    %0 = "arm_sve.intr.convert.to.svbool"(%arg0) : (vector<[8]xi1>) -> vector<[16]xi1>
    %1 = "arm_sve.intr.convert.to.svbool"(%arg1) : (vector<[4]xi1>) -> vector<[16]xi1>
    %2 = "arm_sve.intr.convert.to.svbool"(%arg2) : (vector<[2]xi1>) -> vector<[16]xi1>
    %3 = "arm_sve.intr.convert.to.svbool"(%arg3) : (vector<[1]xi1>) -> vector<[16]xi1>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<[8]xi1>, vector<[4]xi1>, vector<[2]xi1>, vector<[1]xi1>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_convert_to_svbool", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<[8]xi1>, %arg1: vector<[4]xi1>, %arg2: vector<[2]xi1>, %arg3: vector<[1]xi1>):
    %0 = "arm_sve.intr.convert.to.svbool"(%arg0) : (vector<[8]xi1>) -> vector<[16]xi1>
    %1 = "arm_sve.intr.convert.to.svbool"(%arg1) : (vector<[4]xi1>) -> vector<[16]xi1>
    %2 = "arm_sve.intr.convert.to.svbool"(%arg2) : (vector<[2]xi1>) -> vector<[16]xi1>
    %3 = "arm_sve.intr.convert.to.svbool"(%arg3) : (vector<[1]xi1>) -> vector<[16]xi1>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
