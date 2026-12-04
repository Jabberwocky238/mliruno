#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sve.zip.x4`: Multi-vector four-way zip op
///
/// This operation interleaves elements from four input SVE vectors, returning
/// four new SVE vectors, each of which contain a quarter of the result. The
/// first quarter will be in `resultV1`, second in `resultV2`, third in
/// `resultV3`, and fourth in `resultV4`.
///
/// ```mlir
/// // sourceV1 = [ A1, A2, ... An ]
/// // sourceV2 = [ B1, B2, ... Bn ]
/// // sourceV3 = [ C1, C2, ... Cn ]
/// // sourceV4 = [ D1, D2, ... Dn ]
/// // (resultV1, resultV2, resultV3, resultV4)
/// //   = [ A1, B1, C1, D1, A2, B2, C2, D2, ... An, Bn, Cn, Dn ]
/// %resultV1, %resultV2, %resultV3, %resultV4 = arm_sve.zip.x4
///   %sourceV1, %sourceV2, %sourceV3, %sourceV4 : vector<[16]xi8>
/// ```
///
/// **Warning:** The result of this op is undefined for 64-bit elements on
/// hardware with less than 256-bit vectors!
///
/// Note: This requires SME 2 (`+sme2` in LLVM target features)
///
/// [Source](https://developer.arm.com/documentation/ddi0602/2023-12/SME-Instructions/ZIP--four-registers---Interleave-elements-from-four-vectors-?lang=en)
#[mlir::op(
    "arm_sve.zip.x4",
    format = "$sourceV1 `,` $sourceV2 `,` $sourceV3 `,` $sourceV4 attr-dict `:` type($sourceV1)",
    results(
        result_v1,
        result_v2,
        result_v3,
        result_v4
    ),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "sourceV1" = Tp::Or(&[
            Tp::And(&[
                Tp::Shape(&[2]),
                Tp::ScalableVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(64),
                        Some(Sign::Signless)
                    ),
                    Tp::Float(FloatKind::F64)
                ]))
            ]),
            Tp::And(&[
                Tp::Shape(&[4]),
                Tp::ScalableVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(32),
                        Some(Sign::Signless)
                    ),
                    Tp::Float(FloatKind::F32)
                ]))
            ]),
            Tp::And(&[
                Tp::Shape(&[8]),
                Tp::ScalableVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(16),
                        Some(Sign::Signless)
                    ),
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::BF16)
                ]))
            ]),
            Tp::And(&[
                Tp::Shape(&[16]),
                Tp::ScalableVector,
                Tp::Elem(&Tp::Int(
                    Some(8),
                    Some(Sign::Signless)
                ))
            ])
        ]),
        "sourceV2" = Tp::Or(&[
            Tp::And(&[
                Tp::Shape(&[2]),
                Tp::ScalableVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(64),
                        Some(Sign::Signless)
                    ),
                    Tp::Float(FloatKind::F64)
                ]))
            ]),
            Tp::And(&[
                Tp::Shape(&[4]),
                Tp::ScalableVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(32),
                        Some(Sign::Signless)
                    ),
                    Tp::Float(FloatKind::F32)
                ]))
            ]),
            Tp::And(&[
                Tp::Shape(&[8]),
                Tp::ScalableVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(16),
                        Some(Sign::Signless)
                    ),
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::BF16)
                ]))
            ]),
            Tp::And(&[
                Tp::Shape(&[16]),
                Tp::ScalableVector,
                Tp::Elem(&Tp::Int(
                    Some(8),
                    Some(Sign::Signless)
                ))
            ])
        ]),
        "sourceV3" = Tp::Or(&[
            Tp::And(&[
                Tp::Shape(&[2]),
                Tp::ScalableVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(64),
                        Some(Sign::Signless)
                    ),
                    Tp::Float(FloatKind::F64)
                ]))
            ]),
            Tp::And(&[
                Tp::Shape(&[4]),
                Tp::ScalableVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(32),
                        Some(Sign::Signless)
                    ),
                    Tp::Float(FloatKind::F32)
                ]))
            ]),
            Tp::And(&[
                Tp::Shape(&[8]),
                Tp::ScalableVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(16),
                        Some(Sign::Signless)
                    ),
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::BF16)
                ]))
            ]),
            Tp::And(&[
                Tp::Shape(&[16]),
                Tp::ScalableVector,
                Tp::Elem(&Tp::Int(
                    Some(8),
                    Some(Sign::Signless)
                ))
            ])
        ]),
        "sourceV4" = Tp::Or(&[
            Tp::And(&[
                Tp::Shape(&[2]),
                Tp::ScalableVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(64),
                        Some(Sign::Signless)
                    ),
                    Tp::Float(FloatKind::F64)
                ]))
            ]),
            Tp::And(&[
                Tp::Shape(&[4]),
                Tp::ScalableVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(32),
                        Some(Sign::Signless)
                    ),
                    Tp::Float(FloatKind::F32)
                ]))
            ]),
            Tp::And(&[
                Tp::Shape(&[8]),
                Tp::ScalableVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(16),
                        Some(Sign::Signless)
                    ),
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::BF16)
                ]))
            ]),
            Tp::And(&[
                Tp::Shape(&[16]),
                Tp::ScalableVector,
                Tp::Elem(&Tp::Int(
                    Some(8),
                    Some(Sign::Signless)
                ))
            ])
        ]),
        "resultV1" = Tp::Or(&[
            Tp::And(&[
                Tp::Shape(&[2]),
                Tp::ScalableVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(64),
                        Some(Sign::Signless)
                    ),
                    Tp::Float(FloatKind::F64)
                ]))
            ]),
            Tp::And(&[
                Tp::Shape(&[4]),
                Tp::ScalableVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(32),
                        Some(Sign::Signless)
                    ),
                    Tp::Float(FloatKind::F32)
                ]))
            ]),
            Tp::And(&[
                Tp::Shape(&[8]),
                Tp::ScalableVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(16),
                        Some(Sign::Signless)
                    ),
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::BF16)
                ]))
            ]),
            Tp::And(&[
                Tp::Shape(&[16]),
                Tp::ScalableVector,
                Tp::Elem(&Tp::Int(
                    Some(8),
                    Some(Sign::Signless)
                ))
            ])
        ]),
        "resultV2" = Tp::Or(&[
            Tp::And(&[
                Tp::Shape(&[2]),
                Tp::ScalableVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(64),
                        Some(Sign::Signless)
                    ),
                    Tp::Float(FloatKind::F64)
                ]))
            ]),
            Tp::And(&[
                Tp::Shape(&[4]),
                Tp::ScalableVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(32),
                        Some(Sign::Signless)
                    ),
                    Tp::Float(FloatKind::F32)
                ]))
            ]),
            Tp::And(&[
                Tp::Shape(&[8]),
                Tp::ScalableVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(16),
                        Some(Sign::Signless)
                    ),
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::BF16)
                ]))
            ]),
            Tp::And(&[
                Tp::Shape(&[16]),
                Tp::ScalableVector,
                Tp::Elem(&Tp::Int(
                    Some(8),
                    Some(Sign::Signless)
                ))
            ])
        ]),
        "resultV3" = Tp::Or(&[
            Tp::And(&[
                Tp::Shape(&[2]),
                Tp::ScalableVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(64),
                        Some(Sign::Signless)
                    ),
                    Tp::Float(FloatKind::F64)
                ]))
            ]),
            Tp::And(&[
                Tp::Shape(&[4]),
                Tp::ScalableVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(32),
                        Some(Sign::Signless)
                    ),
                    Tp::Float(FloatKind::F32)
                ]))
            ]),
            Tp::And(&[
                Tp::Shape(&[8]),
                Tp::ScalableVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(16),
                        Some(Sign::Signless)
                    ),
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::BF16)
                ]))
            ]),
            Tp::And(&[
                Tp::Shape(&[16]),
                Tp::ScalableVector,
                Tp::Elem(&Tp::Int(
                    Some(8),
                    Some(Sign::Signless)
                ))
            ])
        ]),
        "resultV4" = Tp::Or(&[
            Tp::And(&[
                Tp::Shape(&[2]),
                Tp::ScalableVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(64),
                        Some(Sign::Signless)
                    ),
                    Tp::Float(FloatKind::F64)
                ]))
            ]),
            Tp::And(&[
                Tp::Shape(&[4]),
                Tp::ScalableVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(32),
                        Some(Sign::Signless)
                    ),
                    Tp::Float(FloatKind::F32)
                ]))
            ]),
            Tp::And(&[
                Tp::Shape(&[8]),
                Tp::ScalableVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(16),
                        Some(Sign::Signless)
                    ),
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::BF16)
                ]))
            ]),
            Tp::And(&[
                Tp::Shape(&[16]),
                Tp::ScalableVector,
                Tp::Elem(&Tp::Int(
                    Some(8),
                    Some(Sign::Signless)
                ))
            ])
        ])
    ),
    matches("all of {sourceV1, sourceV2, sourceV3, sourceV4, resultV1, resultV2, resultV3, resultV4} have same type" = Same(
        What::Type,
        &[
            "sourceV1",
            "sourceV2",
            "sourceV3",
            "sourceV4",
            "resultV1",
            "resultV2",
            "resultV3",
            "resultV4"
        ]
    ))
)]
pub struct ZipX4Op<'a> {
    #[slot(result_v1, name = "sourceV1")]
    pub source_v1: ValueId,
    #[slot(result_v1, name = "sourceV2")]
    pub source_v2: ValueId,
    #[slot(result_v1, name = "sourceV3")]
    pub source_v3: ValueId,
    #[slot(result_v1, name = "sourceV4")]
    pub source_v4: ValueId,
    #[dtype(name = "resultV1")]
    pub result_v1: Type<'a>,
    #[dtype(name = "resultV2", eq = result_v1)]
    pub result_v2: Type<'a>,
    #[dtype(name = "resultV3", eq = result_v1)]
    pub result_v3: Type<'a>,
    #[dtype(name = "resultV4", eq = result_v1)]
    pub result_v4: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept zip_x4_accept_0 {
            input: r#"func.func @arm_sve_zip_x4(
  %a: vector<[16]xi8>,
  %b: vector<[16]xi8>,
  %c: vector<[16]xi8>,
  %d: vector<[16]xi8>
) -> (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>)
{
  %0, %1, %2, %3 = arm_sve.zip.x4 %a, %b, %c, %d : vector<[16]xi8>
  return %0, %1, %2, %3 : vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>
}
"#,
            custom: r#"module {
  func.func @arm_sve_zip_x4(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[16]xi8>, %arg3: vector<[16]xi8>) -> (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>) {
    %resultV1, %resultV2, %resultV3, %resultV4 = arm_sve.zip.x4 %arg0, %arg1, %arg2, %arg3 : vector<[16]xi8>
    return %resultV1, %resultV2, %resultV3, %resultV4 : vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>) -> (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>), sym_name = "arm_sve_zip_x4"}> ({
  ^bb0(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[16]xi8>, %arg3: vector<[16]xi8>):
    %0:4 = "arm_sve.zip.x4"(%arg0, %arg1, %arg2, %arg3) : (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>) -> (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>)
    "func.return"(%0#0, %0#1, %0#2, %0#3) : (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept zip_x4_accept_1 {
            input: r#"func.func @arm_sve_zip_x4(
  %v1: vector<[2]xi64>,
  %v2: vector<[2]xf64>,
  %v3: vector<[4]xi32>,
  %v4: vector<[4]xf32>,
  %v5: vector<[8]xi16>,
  %v6: vector<[8]xf16>,
  %v7: vector<[8]xbf16>,
  %v8: vector<[16]xi8>
) {
  %a1, %b1, %c1, %d1 = arm_sve.zip.x4 %v1, %v1, %v1, %v1 : vector<[2]xi64>
  %a2, %b2, %c2, %d2 = arm_sve.zip.x4 %v2, %v2, %v2, %v2 : vector<[2]xf64>
  %a3, %b3, %c3, %d3 = arm_sve.zip.x4 %v3, %v3, %v3, %v3 : vector<[4]xi32>
  %a4, %b4, %c4, %d4 = arm_sve.zip.x4 %v4, %v4, %v4, %v4 : vector<[4]xf32>
  %a5, %b5, %c5, %d5 = arm_sve.zip.x4 %v5, %v5, %v5, %v5 : vector<[8]xi16>
  %a6, %b6, %c6, %d6 = arm_sve.zip.x4 %v6, %v6, %v6, %v6 : vector<[8]xf16>
  %a7, %b7, %c7, %d7 = arm_sve.zip.x4 %v7, %v7, %v7, %v7 : vector<[8]xbf16>
  %a8, %b8, %c8, %d8 = arm_sve.zip.x4 %v8, %v8, %v8, %v8 : vector<[16]xi8>
  return
}
"#,
            custom: r#"module {
  func.func @arm_sve_zip_x4(%arg0: vector<[2]xi64>, %arg1: vector<[2]xf64>, %arg2: vector<[4]xi32>, %arg3: vector<[4]xf32>, %arg4: vector<[8]xi16>, %arg5: vector<[8]xf16>, %arg6: vector<[8]xbf16>, %arg7: vector<[16]xi8>) {
    %resultV1, %resultV2, %resultV3, %resultV4 = arm_sve.zip.x4 %arg0, %arg0, %arg0, %arg0 : vector<[2]xi64>
    %resultV1_0, %resultV2_1, %resultV3_2, %resultV4_3 = arm_sve.zip.x4 %arg1, %arg1, %arg1, %arg1 : vector<[2]xf64>
    %resultV1_4, %resultV2_5, %resultV3_6, %resultV4_7 = arm_sve.zip.x4 %arg2, %arg2, %arg2, %arg2 : vector<[4]xi32>
    %resultV1_8, %resultV2_9, %resultV3_10, %resultV4_11 = arm_sve.zip.x4 %arg3, %arg3, %arg3, %arg3 : vector<[4]xf32>
    %resultV1_12, %resultV2_13, %resultV3_14, %resultV4_15 = arm_sve.zip.x4 %arg4, %arg4, %arg4, %arg4 : vector<[8]xi16>
    %resultV1_16, %resultV2_17, %resultV3_18, %resultV4_19 = arm_sve.zip.x4 %arg5, %arg5, %arg5, %arg5 : vector<[8]xf16>
    %resultV1_20, %resultV2_21, %resultV3_22, %resultV4_23 = arm_sve.zip.x4 %arg6, %arg6, %arg6, %arg6 : vector<[8]xbf16>
    %resultV1_24, %resultV2_25, %resultV3_26, %resultV4_27 = arm_sve.zip.x4 %arg7, %arg7, %arg7, %arg7 : vector<[16]xi8>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[2]xi64>, vector<[2]xf64>, vector<[4]xi32>, vector<[4]xf32>, vector<[8]xi16>, vector<[8]xf16>, vector<[8]xbf16>, vector<[16]xi8>) -> (), sym_name = "arm_sve_zip_x4"}> ({
  ^bb0(%arg0: vector<[2]xi64>, %arg1: vector<[2]xf64>, %arg2: vector<[4]xi32>, %arg3: vector<[4]xf32>, %arg4: vector<[8]xi16>, %arg5: vector<[8]xf16>, %arg6: vector<[8]xbf16>, %arg7: vector<[16]xi8>):
    %0:4 = "arm_sve.zip.x4"(%arg0, %arg0, %arg0, %arg0) : (vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>) -> (vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>)
    %1:4 = "arm_sve.zip.x4"(%arg1, %arg1, %arg1, %arg1) : (vector<[2]xf64>, vector<[2]xf64>, vector<[2]xf64>, vector<[2]xf64>) -> (vector<[2]xf64>, vector<[2]xf64>, vector<[2]xf64>, vector<[2]xf64>)
    %2:4 = "arm_sve.zip.x4"(%arg2, %arg2, %arg2, %arg2) : (vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>) -> (vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>)
    %3:4 = "arm_sve.zip.x4"(%arg3, %arg3, %arg3, %arg3) : (vector<[4]xf32>, vector<[4]xf32>, vector<[4]xf32>, vector<[4]xf32>) -> (vector<[4]xf32>, vector<[4]xf32>, vector<[4]xf32>, vector<[4]xf32>)
    %4:4 = "arm_sve.zip.x4"(%arg4, %arg4, %arg4, %arg4) : (vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>) -> (vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>)
    %5:4 = "arm_sve.zip.x4"(%arg5, %arg5, %arg5, %arg5) : (vector<[8]xf16>, vector<[8]xf16>, vector<[8]xf16>, vector<[8]xf16>) -> (vector<[8]xf16>, vector<[8]xf16>, vector<[8]xf16>, vector<[8]xf16>)
    %6:4 = "arm_sve.zip.x4"(%arg6, %arg6, %arg6, %arg6) : (vector<[8]xbf16>, vector<[8]xbf16>, vector<[8]xbf16>, vector<[8]xbf16>) -> (vector<[8]xbf16>, vector<[8]xbf16>, vector<[8]xbf16>, vector<[8]xbf16>)
    %7:4 = "arm_sve.zip.x4"(%arg7, %arg7, %arg7, %arg7) : (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>) -> (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify zip_x4_reject_verify_2 {
            input: r#"func.func @arm_sve_zip_x4_bad_vector_type(%a : vector<[5]xf64>) {
  arm_sve.zip.x4 %a, %a, %a, %a : vector<[5]xf64>
  return
}
"#,
            error: r#"'arm_sve.zip.x4' op operand #0 must be an SVE vector with element size <= 64-bit, but got 'vector<[5]xf64>'"#,
        }
    }
}
