#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op(
    "arm_sve.intr.whilelt",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(operands = [
        K::Integer,
        K::Integer
    ]),
    types(
        "base" = Tp::Int(
            Some(64),
            Some(Sign::Signless)
        ),
        "n" = Tp::Int(
            Some(64),
            Some(Sign::Signless)
        )
    )
)]
pub struct WhileLTIntrOp<'a> {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(n_ty)]
    pub n: ValueId,
    #[dtype(is = i64)]
    pub base_ty: Type<'a>,
    #[dtype(is = i64)]
    pub n_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_whilelt_upstream {
            input: r#"llvm.func @arm_sve_whilelt(%base: i64, %n: i64) {
  // call <vscale x 2 x i1> @llvm.aarch64.sve.whilelt.nxv2i1.i64(i64 %[[BASE]], i64 %[[N]])
  %1 = "arm_sve.intr.whilelt"(%base, %n) : (i64, i64) -> vector<[2]xi1>
  // call <vscale x 4 x i1> @llvm.aarch64.sve.whilelt.nxv4i1.i64(i64 %[[BASE]], i64 %[[N]])
  %2 = "arm_sve.intr.whilelt"(%base, %n) : (i64, i64) -> vector<[4]xi1>
  // call <vscale x 8 x i1> @llvm.aarch64.sve.whilelt.nxv8i1.i64(i64 %[[BASE]], i64 %[[N]])
  %3 = "arm_sve.intr.whilelt"(%base, %n) : (i64, i64) -> vector<[8]xi1>
  // call <vscale x 16 x i1> @llvm.aarch64.sve.whilelt.nxv16i1.i64(i64 %[[BASE]], i64 %[[N]])
  %4 = "arm_sve.intr.whilelt"(%base, %n) : (i64, i64) -> vector<[16]xi1>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @arm_sve_whilelt(%arg0: i64, %arg1: i64) {
    %0 = "arm_sve.intr.whilelt"(%arg0, %arg1) : (i64, i64) -> vector<[2]xi1>
    %1 = "arm_sve.intr.whilelt"(%arg0, %arg1) : (i64, i64) -> vector<[4]xi1>
    %2 = "arm_sve.intr.whilelt"(%arg0, %arg1) : (i64, i64) -> vector<[8]xi1>
    %3 = "arm_sve.intr.whilelt"(%arg0, %arg1) : (i64, i64) -> vector<[16]xi1>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i64, i64)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_whilelt", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i64, %arg1: i64):
    %0 = "arm_sve.intr.whilelt"(%arg0, %arg1) : (i64, i64) -> vector<[2]xi1>
    %1 = "arm_sve.intr.whilelt"(%arg0, %arg1) : (i64, i64) -> vector<[4]xi1>
    %2 = "arm_sve.intr.whilelt"(%arg0, %arg1) : (i64, i64) -> vector<[8]xi1>
    %3 = "arm_sve.intr.whilelt"(%arg0, %arg1) : (i64, i64) -> vector<[16]xi1>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
