#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sve.zip.x2`: Multi-vector two-way zip op
///
/// This operation interleaves elements from two input SVE vectors, returning
/// two new SVE vectors (`resultV1` and `resultV2`), which contain the low and
/// high halves of the result respectively.
///
/// Example:
/// ```mlir
/// // sourceV1 = [ A1, A2, A3, ... An ]
/// // sourceV2 = [ B1, B2, B3, ... Bn ]
/// // (resultV1, resultV2) = [ A1, B1, A2, B2, A3, B3, ... An, Bn ]
/// %resultV1, %resultV2 = arm_sve.zip.x2 %sourceV1, %sourceV2 : vector<[16]xi8>
/// ```
///
/// Note: This requires SME 2 (`+sme2` in LLVM target features)
///
/// [Source](https://developer.arm.com/documentation/ddi0602/2023-12/SME-Instructions/ZIP--two-registers---Interleave-elements-from-two-vectors-?lang=en)
#[mlir::op(
    "arm_sve.zip.x2",
    format = "$sourceV1 `,` $sourceV2 attr-dict `:` type($sourceV1)",
    results(
        result_v1,
        result_v2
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
        ])
    ),
    matches("all of {sourceV1, sourceV2, resultV1, resultV2} have same type" = Same(
        What::Type,
        &[
            "sourceV1",
            "sourceV2",
            "resultV1",
            "resultV2"
        ]
    ))
)]
pub struct ZipX2Op<'a> {
    #[slot(result_v1, name = "sourceV1")]
    pub source_v1: ValueId,
    #[slot(result_v1, name = "sourceV2")]
    pub source_v2: ValueId,
    #[dtype(name = "resultV1")]
    pub result_v1: Type<'a>,
    #[dtype(name = "resultV2", eq = result_v1)]
    pub result_v2: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept zip_x2_accept_0 {
            input: r#"func.func @arm_sve_zip_x2(%a: vector<[8]xi16>, %b: vector<[8]xi16>)
  -> (vector<[8]xi16>, vector<[8]xi16>)
{
  %0, %1 = arm_sve.zip.x2 %a, %b : vector<[8]xi16>
  return %0, %1 : vector<[8]xi16>, vector<[8]xi16>
}
"#,
            custom: r#"module {
  func.func @arm_sve_zip_x2(%arg0: vector<[8]xi16>, %arg1: vector<[8]xi16>) -> (vector<[8]xi16>, vector<[8]xi16>) {
    %resultV1, %resultV2 = arm_sve.zip.x2 %arg0, %arg1 : vector<[8]xi16>
    return %resultV1, %resultV2 : vector<[8]xi16>, vector<[8]xi16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xi16>, vector<[8]xi16>) -> (vector<[8]xi16>, vector<[8]xi16>), sym_name = "arm_sve_zip_x2"}> ({
  ^bb0(%arg0: vector<[8]xi16>, %arg1: vector<[8]xi16>):
    %0:2 = "arm_sve.zip.x2"(%arg0, %arg1) : (vector<[8]xi16>, vector<[8]xi16>) -> (vector<[8]xi16>, vector<[8]xi16>)
    "func.return"(%0#0, %0#1) : (vector<[8]xi16>, vector<[8]xi16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept zip_x2_accept_1 {
            input: r#"func.func @arm_sve_zip_x2(
  %v1: vector<[2]xi64>,
  %v2: vector<[2]xf64>,
  %v3: vector<[4]xi32>,
  %v4: vector<[4]xf32>,
  %v5: vector<[8]xi16>,
  %v6: vector<[8]xf16>,
  %v7: vector<[8]xbf16>,
  %v8: vector<[16]xi8>
) {
  %a1, %b1 = arm_sve.zip.x2 %v1, %v1 : vector<[2]xi64>
  %a2, %b2 = arm_sve.zip.x2 %v2, %v2 : vector<[2]xf64>
  %a3, %b3 = arm_sve.zip.x2 %v3, %v3 : vector<[4]xi32>
  %a4, %b4 = arm_sve.zip.x2 %v4, %v4 : vector<[4]xf32>
  %a5, %b5 = arm_sve.zip.x2 %v5, %v5 : vector<[8]xi16>
  %a6, %b6 = arm_sve.zip.x2 %v6, %v6 : vector<[8]xf16>
  %a7, %b7 = arm_sve.zip.x2 %v7, %v7 : vector<[8]xbf16>
  %a8, %b8 = arm_sve.zip.x2 %v8, %v8 : vector<[16]xi8>
  return
}
"#,
            custom: r#"module {
  func.func @arm_sve_zip_x2(%arg0: vector<[2]xi64>, %arg1: vector<[2]xf64>, %arg2: vector<[4]xi32>, %arg3: vector<[4]xf32>, %arg4: vector<[8]xi16>, %arg5: vector<[8]xf16>, %arg6: vector<[8]xbf16>, %arg7: vector<[16]xi8>) {
    %resultV1, %resultV2 = arm_sve.zip.x2 %arg0, %arg0 : vector<[2]xi64>
    %resultV1_0, %resultV2_1 = arm_sve.zip.x2 %arg1, %arg1 : vector<[2]xf64>
    %resultV1_2, %resultV2_3 = arm_sve.zip.x2 %arg2, %arg2 : vector<[4]xi32>
    %resultV1_4, %resultV2_5 = arm_sve.zip.x2 %arg3, %arg3 : vector<[4]xf32>
    %resultV1_6, %resultV2_7 = arm_sve.zip.x2 %arg4, %arg4 : vector<[8]xi16>
    %resultV1_8, %resultV2_9 = arm_sve.zip.x2 %arg5, %arg5 : vector<[8]xf16>
    %resultV1_10, %resultV2_11 = arm_sve.zip.x2 %arg6, %arg6 : vector<[8]xbf16>
    %resultV1_12, %resultV2_13 = arm_sve.zip.x2 %arg7, %arg7 : vector<[16]xi8>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[2]xi64>, vector<[2]xf64>, vector<[4]xi32>, vector<[4]xf32>, vector<[8]xi16>, vector<[8]xf16>, vector<[8]xbf16>, vector<[16]xi8>) -> (), sym_name = "arm_sve_zip_x2"}> ({
  ^bb0(%arg0: vector<[2]xi64>, %arg1: vector<[2]xf64>, %arg2: vector<[4]xi32>, %arg3: vector<[4]xf32>, %arg4: vector<[8]xi16>, %arg5: vector<[8]xf16>, %arg6: vector<[8]xbf16>, %arg7: vector<[16]xi8>):
    %0:2 = "arm_sve.zip.x2"(%arg0, %arg0) : (vector<[2]xi64>, vector<[2]xi64>) -> (vector<[2]xi64>, vector<[2]xi64>)
    %1:2 = "arm_sve.zip.x2"(%arg1, %arg1) : (vector<[2]xf64>, vector<[2]xf64>) -> (vector<[2]xf64>, vector<[2]xf64>)
    %2:2 = "arm_sve.zip.x2"(%arg2, %arg2) : (vector<[4]xi32>, vector<[4]xi32>) -> (vector<[4]xi32>, vector<[4]xi32>)
    %3:2 = "arm_sve.zip.x2"(%arg3, %arg3) : (vector<[4]xf32>, vector<[4]xf32>) -> (vector<[4]xf32>, vector<[4]xf32>)
    %4:2 = "arm_sve.zip.x2"(%arg4, %arg4) : (vector<[8]xi16>, vector<[8]xi16>) -> (vector<[8]xi16>, vector<[8]xi16>)
    %5:2 = "arm_sve.zip.x2"(%arg5, %arg5) : (vector<[8]xf16>, vector<[8]xf16>) -> (vector<[8]xf16>, vector<[8]xf16>)
    %6:2 = "arm_sve.zip.x2"(%arg6, %arg6) : (vector<[8]xbf16>, vector<[8]xbf16>) -> (vector<[8]xbf16>, vector<[8]xbf16>)
    %7:2 = "arm_sve.zip.x2"(%arg7, %arg7) : (vector<[16]xi8>, vector<[16]xi8>) -> (vector<[16]xi8>, vector<[16]xi8>)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify zip_x2_reject_verify_2 {
            input: r#"func.func @arm_sve_zip_x2_bad_vector_type(%a : vector<[7]xi8>) {
  arm_sve.zip.x2 %a, %a : vector<[7]xi8>
  return
}
"#,
            error: r#"'arm_sve.zip.x2' op operand #0 must be an SVE vector with element size <= 64-bit, but got 'vector<[7]xi8>'"#,
        }
    }
}
