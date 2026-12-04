#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op(
    "arm_sme.intr.write.horiz",
    ods("tile_id" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
    kinds(operands = [
        K::Integer,
        K::Vector,
        K::Vector
    ]),
    types(
        "tile_slice_index" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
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
        ])
    ),
    matches("all of {predicate, vector} have same shape" = Same(
        What::Shape,
        &[
            "predicate",
            "vector"
        ]
    ))
)]
pub struct aarch64_sme_write_horiz<'a> {
    #[slot(tile_slice_index_ty)]
    pub tile_slice_index: ValueId,
    #[slot(predicate_ty)]
    pub predicate: ValueId,
    #[slot(vector_ty)]
    pub vector: ValueId,
    #[attr(int = "i32")]
    pub tile_id: Attribute<'a>,
    #[dtype(is = i32)]
    pub tile_slice_index_ty: Type<'a>,
    pub predicate_ty: Type<'a>,
    pub vector_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_write_horiz_upstream {
            input: r#"llvm.func @arm_sme_vector_to_tile_horiz(%tileslice : i32,
                                        %nxv16i1 : vector<[16]xi1>,
                                        %nxv8i1 : vector<[8]xi1>,
                                        %nxv4i1 : vector<[4]xi1>,
                                        %nxv2i1 : vector<[2]xi1>,
                                        %nxv1i1 : vector<[1]xi1>,
                                        %nxv16i8 : vector<[16]xi8>,
                                        %nxv8i16 : vector<[8]xi16>,
                                        %nxv4i32 : vector<[4]xi32>,
                                        %nxv2i64 : vector<[2]xi64>,
                                        %nxv1i128 : vector<[1]xi128>,
                                        %nxv8f16 : vector<[8]xf16>,
                                        %nxv8bf16 : vector<[8]xbf16>,
                                        %nxv4f32 : vector<[4]xf32>,
                                        %nxv2f64 : vector<[2]xf64>) {
  "arm_sme.intr.write.horiz"(%tileslice, %nxv16i1, %nxv16i8) <{tile_id = 0 : i32}> :
      (i32, vector<[16]xi1>, vector<[16]xi8>) -> ()
  "arm_sme.intr.write.horiz"(%tileslice, %nxv8i1, %nxv8i16) <{tile_id = 0 : i32}> :
      (i32, vector<[8]xi1>, vector<[8]xi16>) -> ()
  "arm_sme.intr.write.horiz"(%tileslice, %nxv4i1, %nxv4i32) <{tile_id = 0 : i32}> :
      (i32, vector<[4]xi1>, vector<[4]xi32>) -> ()
  "arm_sme.intr.write.horiz"(%tileslice, %nxv2i1, %nxv2i64) <{tile_id = 0 : i32}> :
      (i32, vector<[2]xi1>, vector<[2]xi64>) -> ()
  "arm_sme.intr.write.horiz"(%tileslice, %nxv1i1, %nxv1i128) <{tile_id = 0 : i32}> :
      (i32, vector<[1]xi1>, vector<[1]xi128>) -> ()
  "arm_sme.intr.write.horiz"(%tileslice, %nxv8i1, %nxv8f16) <{tile_id = 0 : i32}> :
      (i32, vector<[8]xi1>, vector<[8]xf16>) -> ()
  "arm_sme.intr.write.horiz"(%tileslice, %nxv8i1, %nxv8bf16) <{tile_id = 0 : i32}> :
      (i32, vector<[8]xi1>, vector<[8]xbf16>) -> ()
  "arm_sme.intr.write.horiz"(%tileslice, %nxv4i1, %nxv4f32) <{tile_id = 0 : i32}> :
      (i32, vector<[4]xi1>, vector<[4]xf32>) -> ()
  "arm_sme.intr.write.horiz"(%tileslice, %nxv2i1, %nxv2f64) <{tile_id = 0 : i32}> :
      (i32, vector<[2]xi1>, vector<[2]xf64>) -> ()
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @arm_sme_vector_to_tile_horiz(%arg0: i32, %arg1: vector<[16]xi1>, %arg2: vector<[8]xi1>, %arg3: vector<[4]xi1>, %arg4: vector<[2]xi1>, %arg5: vector<[1]xi1>, %arg6: vector<[16]xi8>, %arg7: vector<[8]xi16>, %arg8: vector<[4]xi32>, %arg9: vector<[2]xi64>, %arg10: vector<[1]xi128>, %arg11: vector<[8]xf16>, %arg12: vector<[8]xbf16>, %arg13: vector<[4]xf32>, %arg14: vector<[2]xf64>) {
    "arm_sme.intr.write.horiz"(%arg0, %arg1, %arg6) <{tile_id = 0 : i32}> : (i32, vector<[16]xi1>, vector<[16]xi8>) -> ()
    "arm_sme.intr.write.horiz"(%arg0, %arg2, %arg7) <{tile_id = 0 : i32}> : (i32, vector<[8]xi1>, vector<[8]xi16>) -> ()
    "arm_sme.intr.write.horiz"(%arg0, %arg3, %arg8) <{tile_id = 0 : i32}> : (i32, vector<[4]xi1>, vector<[4]xi32>) -> ()
    "arm_sme.intr.write.horiz"(%arg0, %arg4, %arg9) <{tile_id = 0 : i32}> : (i32, vector<[2]xi1>, vector<[2]xi64>) -> ()
    "arm_sme.intr.write.horiz"(%arg0, %arg5, %arg10) <{tile_id = 0 : i32}> : (i32, vector<[1]xi1>, vector<[1]xi128>) -> ()
    "arm_sme.intr.write.horiz"(%arg0, %arg2, %arg11) <{tile_id = 0 : i32}> : (i32, vector<[8]xi1>, vector<[8]xf16>) -> ()
    "arm_sme.intr.write.horiz"(%arg0, %arg2, %arg12) <{tile_id = 0 : i32}> : (i32, vector<[8]xi1>, vector<[8]xbf16>) -> ()
    "arm_sme.intr.write.horiz"(%arg0, %arg3, %arg13) <{tile_id = 0 : i32}> : (i32, vector<[4]xi1>, vector<[4]xf32>) -> ()
    "arm_sme.intr.write.horiz"(%arg0, %arg4, %arg14) <{tile_id = 0 : i32}> : (i32, vector<[2]xi1>, vector<[2]xf64>) -> ()
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, vector<[16]xi1>, vector<[8]xi1>, vector<[4]xi1>, vector<[2]xi1>, vector<[1]xi1>, vector<[16]xi8>, vector<[8]xi16>, vector<[4]xi32>, vector<[2]xi64>, vector<[1]xi128>, vector<[8]xf16>, vector<[8]xbf16>, vector<[4]xf32>, vector<[2]xf64>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sme_vector_to_tile_horiz", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: vector<[16]xi1>, %arg2: vector<[8]xi1>, %arg3: vector<[4]xi1>, %arg4: vector<[2]xi1>, %arg5: vector<[1]xi1>, %arg6: vector<[16]xi8>, %arg7: vector<[8]xi16>, %arg8: vector<[4]xi32>, %arg9: vector<[2]xi64>, %arg10: vector<[1]xi128>, %arg11: vector<[8]xf16>, %arg12: vector<[8]xbf16>, %arg13: vector<[4]xf32>, %arg14: vector<[2]xf64>):
    "arm_sme.intr.write.horiz"(%arg0, %arg1, %arg6) <{tile_id = 0 : i32}> : (i32, vector<[16]xi1>, vector<[16]xi8>) -> ()
    "arm_sme.intr.write.horiz"(%arg0, %arg2, %arg7) <{tile_id = 0 : i32}> : (i32, vector<[8]xi1>, vector<[8]xi16>) -> ()
    "arm_sme.intr.write.horiz"(%arg0, %arg3, %arg8) <{tile_id = 0 : i32}> : (i32, vector<[4]xi1>, vector<[4]xi32>) -> ()
    "arm_sme.intr.write.horiz"(%arg0, %arg4, %arg9) <{tile_id = 0 : i32}> : (i32, vector<[2]xi1>, vector<[2]xi64>) -> ()
    "arm_sme.intr.write.horiz"(%arg0, %arg5, %arg10) <{tile_id = 0 : i32}> : (i32, vector<[1]xi1>, vector<[1]xi128>) -> ()
    "arm_sme.intr.write.horiz"(%arg0, %arg2, %arg11) <{tile_id = 0 : i32}> : (i32, vector<[8]xi1>, vector<[8]xf16>) -> ()
    "arm_sme.intr.write.horiz"(%arg0, %arg2, %arg12) <{tile_id = 0 : i32}> : (i32, vector<[8]xi1>, vector<[8]xbf16>) -> ()
    "arm_sme.intr.write.horiz"(%arg0, %arg3, %arg13) <{tile_id = 0 : i32}> : (i32, vector<[4]xi1>, vector<[4]xf32>) -> ()
    "arm_sme.intr.write.horiz"(%arg0, %arg4, %arg14) <{tile_id = 0 : i32}> : (i32, vector<[2]xi1>, vector<[2]xf64>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
