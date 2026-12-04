#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op(
    "arm_sme.intr.read.horiz",
    results(res),
    ods("tile_id" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
    kinds(operands = [
        K::Vector,
        K::Vector,
        K::Integer
    ]),
    types(
        "vector" = Tp::And(&[
            Tp::ScalableVector,
            Tp::Rank(
                Cmp::Eq,
                1
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    Some(8),
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(16),
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(32),
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(64),
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(128),
                    Some(Sign::Signless)
                ),
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::BF16),
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::F64)
            ])),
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
        "predicate" = Tp::And(&[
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
        "tile_slice_index" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    ),
    matches(
        "all of {vector, predicate, res} have same shape" = Same(
            What::Shape,
            &[
                "vector",
                "predicate",
                "res"
            ]
        ),
        "all of {vector, res} have same element type" = Same(
            What::Elem,
            &[
                "vector",
                "res"
            ]
        )
    )
)]
pub struct aarch64_sme_read_horiz<'a> {
    #[slot(vector_ty)]
    pub vector: ValueId,
    #[slot(predicate_ty)]
    pub predicate: ValueId,
    #[slot(tile_slice_index_ty)]
    pub tile_slice_index: ValueId,
    #[attr(int = "i32")]
    pub tile_id: Attribute<'a>,
    pub vector_ty: Type<'a>,
    pub predicate_ty: Type<'a>,
    #[dtype(is = i32)]
    pub tile_slice_index_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_read_horiz_upstream {
            input: r#"llvm.func @arm_sme_tile_slice_to_vector_horiz(%tileslice : i32,
                                              %nxv16i1   : vector<[16]xi1>,
                                              %nxv8i1    : vector<[8]xi1>,
                                              %nxv4i1    : vector<[4]xi1>,
                                              %nxv2i1    : vector<[2]xi1>,
                                              %nxv1i1    : vector<[1]xi1>,
                                              %nxv16i8   : vector<[16]xi8>,
                                              %nxv8i16   : vector<[8]xi16>,
                                              %nxv4i32   : vector<[4]xi32>,
                                              %nxv2i64   : vector<[2]xi64>,
                                              %nxv1i128  : vector<[1]xi128>,
                                              %nxv8f16   : vector<[8]xf16>,
                                              %nxv8bf16  : vector<[8]xbf16>,
                                              %nxv4f32   : vector<[4]xf32>,
                                              %nxv2f64   : vector<[2]xf64>) {
  %res0 = "arm_sme.intr.read.horiz"(%nxv16i8, %nxv16i1, %tileslice) <{tile_id = 0 : i32}>
    : (vector<[16]xi8>, vector<[16]xi1>, i32) -> vector<[16]xi8>
  %res1 = "arm_sme.intr.read.horiz"(%nxv8i16, %nxv8i1, %tileslice) <{tile_id = 0 : i32}>
    : (vector<[8]xi16>, vector<[8]xi1>, i32) -> vector<[8]xi16>
  %res2 = "arm_sme.intr.read.horiz"(%nxv4i32, %nxv4i1, %tileslice) <{tile_id = 0 : i32}>
    : (vector<[4]xi32>, vector<[4]xi1>, i32) -> vector<[4]xi32>
  %res3 = "arm_sme.intr.read.horiz"(%nxv2i64, %nxv2i1, %tileslice) <{tile_id = 0 : i32}>
    : (vector<[2]xi64>, vector<[2]xi1>, i32) -> vector<[2]xi64>
  %res4 = "arm_sme.intr.read.horiz"(%nxv1i128, %nxv1i1, %tileslice) <{tile_id = 0 : i32}>
    : (vector<[1]xi128>, vector<[1]xi1>, i32) -> vector<[1]xi128>
  %res5 = "arm_sme.intr.read.horiz"(%nxv8f16, %nxv8i1, %tileslice) <{tile_id = 0 : i32}>
    : (vector<[8]xf16>, vector<[8]xi1>, i32) -> vector<[8]xf16>
  %res6 = "arm_sme.intr.read.horiz"(%nxv8bf16, %nxv8i1, %tileslice) <{tile_id = 0 : i32}>
    : (vector<[8]xbf16>, vector<[8]xi1>, i32) -> vector<[8]xbf16>
  %res7 = "arm_sme.intr.read.horiz"(%nxv4f32, %nxv4i1, %tileslice) <{tile_id = 0 : i32}>
    : (vector<[4]xf32>, vector<[4]xi1>, i32) -> vector<[4]xf32>
  %res8 = "arm_sme.intr.read.horiz"(%nxv2f64, %nxv2i1, %tileslice) <{tile_id = 0 : i32}>
    : (vector<[2]xf64>, vector<[2]xi1>, i32) -> vector<[2]xf64>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @arm_sme_tile_slice_to_vector_horiz(%arg0: i32, %arg1: vector<[16]xi1>, %arg2: vector<[8]xi1>, %arg3: vector<[4]xi1>, %arg4: vector<[2]xi1>, %arg5: vector<[1]xi1>, %arg6: vector<[16]xi8>, %arg7: vector<[8]xi16>, %arg8: vector<[4]xi32>, %arg9: vector<[2]xi64>, %arg10: vector<[1]xi128>, %arg11: vector<[8]xf16>, %arg12: vector<[8]xbf16>, %arg13: vector<[4]xf32>, %arg14: vector<[2]xf64>) {
    %0 = "arm_sme.intr.read.horiz"(%arg6, %arg1, %arg0) <{tile_id = 0 : i32}> : (vector<[16]xi8>, vector<[16]xi1>, i32) -> vector<[16]xi8>
    %1 = "arm_sme.intr.read.horiz"(%arg7, %arg2, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xi16>, vector<[8]xi1>, i32) -> vector<[8]xi16>
    %2 = "arm_sme.intr.read.horiz"(%arg8, %arg3, %arg0) <{tile_id = 0 : i32}> : (vector<[4]xi32>, vector<[4]xi1>, i32) -> vector<[4]xi32>
    %3 = "arm_sme.intr.read.horiz"(%arg9, %arg4, %arg0) <{tile_id = 0 : i32}> : (vector<[2]xi64>, vector<[2]xi1>, i32) -> vector<[2]xi64>
    %4 = "arm_sme.intr.read.horiz"(%arg10, %arg5, %arg0) <{tile_id = 0 : i32}> : (vector<[1]xi128>, vector<[1]xi1>, i32) -> vector<[1]xi128>
    %5 = "arm_sme.intr.read.horiz"(%arg11, %arg2, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xf16>, vector<[8]xi1>, i32) -> vector<[8]xf16>
    %6 = "arm_sme.intr.read.horiz"(%arg12, %arg2, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xbf16>, vector<[8]xi1>, i32) -> vector<[8]xbf16>
    %7 = "arm_sme.intr.read.horiz"(%arg13, %arg3, %arg0) <{tile_id = 0 : i32}> : (vector<[4]xf32>, vector<[4]xi1>, i32) -> vector<[4]xf32>
    %8 = "arm_sme.intr.read.horiz"(%arg14, %arg4, %arg0) <{tile_id = 0 : i32}> : (vector<[2]xf64>, vector<[2]xi1>, i32) -> vector<[2]xf64>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, vector<[16]xi1>, vector<[8]xi1>, vector<[4]xi1>, vector<[2]xi1>, vector<[1]xi1>, vector<[16]xi8>, vector<[8]xi16>, vector<[4]xi32>, vector<[2]xi64>, vector<[1]xi128>, vector<[8]xf16>, vector<[8]xbf16>, vector<[4]xf32>, vector<[2]xf64>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sme_tile_slice_to_vector_horiz", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: vector<[16]xi1>, %arg2: vector<[8]xi1>, %arg3: vector<[4]xi1>, %arg4: vector<[2]xi1>, %arg5: vector<[1]xi1>, %arg6: vector<[16]xi8>, %arg7: vector<[8]xi16>, %arg8: vector<[4]xi32>, %arg9: vector<[2]xi64>, %arg10: vector<[1]xi128>, %arg11: vector<[8]xf16>, %arg12: vector<[8]xbf16>, %arg13: vector<[4]xf32>, %arg14: vector<[2]xf64>):
    %0 = "arm_sme.intr.read.horiz"(%arg6, %arg1, %arg0) <{tile_id = 0 : i32}> : (vector<[16]xi8>, vector<[16]xi1>, i32) -> vector<[16]xi8>
    %1 = "arm_sme.intr.read.horiz"(%arg7, %arg2, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xi16>, vector<[8]xi1>, i32) -> vector<[8]xi16>
    %2 = "arm_sme.intr.read.horiz"(%arg8, %arg3, %arg0) <{tile_id = 0 : i32}> : (vector<[4]xi32>, vector<[4]xi1>, i32) -> vector<[4]xi32>
    %3 = "arm_sme.intr.read.horiz"(%arg9, %arg4, %arg0) <{tile_id = 0 : i32}> : (vector<[2]xi64>, vector<[2]xi1>, i32) -> vector<[2]xi64>
    %4 = "arm_sme.intr.read.horiz"(%arg10, %arg5, %arg0) <{tile_id = 0 : i32}> : (vector<[1]xi128>, vector<[1]xi1>, i32) -> vector<[1]xi128>
    %5 = "arm_sme.intr.read.horiz"(%arg11, %arg2, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xf16>, vector<[8]xi1>, i32) -> vector<[8]xf16>
    %6 = "arm_sme.intr.read.horiz"(%arg12, %arg2, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xbf16>, vector<[8]xi1>, i32) -> vector<[8]xbf16>
    %7 = "arm_sme.intr.read.horiz"(%arg13, %arg3, %arg0) <{tile_id = 0 : i32}> : (vector<[4]xf32>, vector<[4]xi1>, i32) -> vector<[4]xf32>
    %8 = "arm_sme.intr.read.horiz"(%arg14, %arg4, %arg0) <{tile_id = 0 : i32}> : (vector<[2]xf64>, vector<[2]xi1>, i32) -> vector<[2]xf64>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
