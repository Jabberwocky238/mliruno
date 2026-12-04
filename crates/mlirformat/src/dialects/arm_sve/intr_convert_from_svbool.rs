#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op(
    "arm_sve.intr.convert.from.svbool",
    results(res),
    kinds(operands = [K::Vector]),
    types("svbool" = Tp::And(&[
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
    ]))
)]
pub struct ConvertFromSvboolIntrOp<'a> {
    #[slot(svbool_ty)]
    pub svbool: ValueId,
    pub svbool_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_convert_from_svbool_upstream {
            input: r#"llvm.func @arm_sve_convert_from_svbool(%nxv16i1 : vector<[16]xi1>) {
  %res0 = "arm_sve.intr.convert.from.svbool"(%nxv16i1)
    : (vector<[16]xi1>) -> vector<[8]xi1>
  %res1 = "arm_sve.intr.convert.from.svbool"(%nxv16i1)
    : (vector<[16]xi1>) -> vector<[4]xi1>
  %res2 = "arm_sve.intr.convert.from.svbool"(%nxv16i1)
    : (vector<[16]xi1>) -> vector<[2]xi1>
  %res3 = "arm_sve.intr.convert.from.svbool"(%nxv16i1)
    : (vector<[16]xi1>) -> vector<[1]xi1>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @arm_sve_convert_from_svbool(%arg0: vector<[16]xi1>) {
    %0 = "arm_sve.intr.convert.from.svbool"(%arg0) : (vector<[16]xi1>) -> vector<[8]xi1>
    %1 = "arm_sve.intr.convert.from.svbool"(%arg0) : (vector<[16]xi1>) -> vector<[4]xi1>
    %2 = "arm_sve.intr.convert.from.svbool"(%arg0) : (vector<[16]xi1>) -> vector<[2]xi1>
    %3 = "arm_sve.intr.convert.from.svbool"(%arg0) : (vector<[16]xi1>) -> vector<[1]xi1>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<[16]xi1>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_convert_from_svbool", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<[16]xi1>):
    %0 = "arm_sve.intr.convert.from.svbool"(%arg0) : (vector<[16]xi1>) -> vector<[8]xi1>
    %1 = "arm_sve.intr.convert.from.svbool"(%arg0) : (vector<[16]xi1>) -> vector<[4]xi1>
    %2 = "arm_sve.intr.convert.from.svbool"(%arg0) : (vector<[16]xi1>) -> vector<[2]xi1>
    %3 = "arm_sve.intr.convert.from.svbool"(%arg0) : (vector<[16]xi1>) -> vector<[1]xi1>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
