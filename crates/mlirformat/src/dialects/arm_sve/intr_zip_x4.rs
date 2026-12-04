#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op(
    "arm_sve.intr.zip.x4",
    results(res),
    kinds(operands = [
        K::Vector,
        K::Vector,
        K::Vector,
        K::Vector
    ]),
    types(
        "v1" = Tp::And(&[
            Tp::ScalableVector,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "v2" = Tp::And(&[
            Tp::ScalableVector,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "v3" = Tp::And(&[
            Tp::ScalableVector,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "v4" = Tp::And(&[
            Tp::ScalableVector,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct ZipX4IntrOp<'a> {
    #[slot(v1_ty)]
    pub v1: ValueId,
    #[slot(v2_ty)]
    pub v2: ValueId,
    #[slot(v3_ty)]
    pub v3: ValueId,
    #[slot(v4_ty)]
    pub v4: ValueId,
    pub v1_ty: Type<'a>,
    pub v2_ty: Type<'a>,
    pub v3_ty: Type<'a>,
    pub v4_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_zip_x4_upstream {
            input: r#"llvm.func @arm_sve_zip_x4(%nxv16i8: vector<[16]xi8>, %nxv8i16: vector<[8]xi16>, %nxv4i32: vector<[4]xi32>, %nxv2i64: vector<[2]xi64>) {
  %0 = "arm_sve.intr.zip.x4"(%nxv16i8, %nxv16i8, %nxv16i8, %nxv16i8) : (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>)
    -> !llvm.struct<(vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>)>
  %1 = "arm_sve.intr.zip.x4"(%nxv8i16, %nxv8i16, %nxv8i16, %nxv8i16) : (vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>)
    -> !llvm.struct<(vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>)>
  %2 = "arm_sve.intr.zip.x4"(%nxv4i32, %nxv4i32, %nxv4i32, %nxv4i32) : (vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>)
    -> !llvm.struct<(vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>)>
  %3 = "arm_sve.intr.zip.x4"(%nxv2i64, %nxv2i64, %nxv2i64, %nxv2i64) : (vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>)
     -> !llvm.struct<(vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>)>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @arm_sve_zip_x4(%arg0: vector<[16]xi8>, %arg1: vector<[8]xi16>, %arg2: vector<[4]xi32>, %arg3: vector<[2]xi64>) {
    %0 = "arm_sve.intr.zip.x4"(%arg0, %arg0, %arg0, %arg0) : (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>) -> !llvm.struct<(vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>)>
    %1 = "arm_sve.intr.zip.x4"(%arg1, %arg1, %arg1, %arg1) : (vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>) -> !llvm.struct<(vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>)>
    %2 = "arm_sve.intr.zip.x4"(%arg2, %arg2, %arg2, %arg2) : (vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>) -> !llvm.struct<(vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>)>
    %3 = "arm_sve.intr.zip.x4"(%arg3, %arg3, %arg3, %arg3) : (vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>) -> !llvm.struct<(vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>)>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<[16]xi8>, vector<[8]xi16>, vector<[4]xi32>, vector<[2]xi64>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_zip_x4", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<[16]xi8>, %arg1: vector<[8]xi16>, %arg2: vector<[4]xi32>, %arg3: vector<[2]xi64>):
    %0 = "arm_sve.intr.zip.x4"(%arg0, %arg0, %arg0, %arg0) : (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>) -> !llvm.struct<(vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>)>
    %1 = "arm_sve.intr.zip.x4"(%arg1, %arg1, %arg1, %arg1) : (vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>) -> !llvm.struct<(vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>)>
    %2 = "arm_sve.intr.zip.x4"(%arg2, %arg2, %arg2, %arg2) : (vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>) -> !llvm.struct<(vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>)>
    %3 = "arm_sve.intr.zip.x4"(%arg3, %arg3, %arg3, %arg3) : (vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>) -> !llvm.struct<(vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>)>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
