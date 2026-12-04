#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sve.dupq_lane`: Broadcast indexed 128-bit segment to vector
///
/// This operation fills each 128-bit segment of a vector with the elements
/// from the indexed 128-bit segment of the source vector. If the VL is
/// 128 bits the operation is a NOP. If the index exceeds the number of
/// 128-bit segments in a vector the result is an all-zeroes vector.
///
/// Example:
/// ```mlir
/// // VL == 256
/// // %X = [A B C D x x x x]
/// %Y = arm_sve.dupq_lane %X[0] : vector<[4]xi32>
/// // Y = [A B C D A B C D]
///
/// // %U = [x x x x x x x x A B C D E F G H]
/// %V = arm_sve.dupq_lane %U[1] : vector<[8]xf16>
/// // %V = [A B C D E F H A B C D E F H]
/// ```
///
/// Note: The semantics of the operation match those of the `svdupq_lane` intrinsics.
/// [Source](https://developer.arm.com/architectures/instruction-sets/intrinsics/#q=svdupq_lane)
#[mlir::op(
    "arm_sve.dupq_lane",
    format = "$src `[` $lane `]` attr-dict `:` type($dst)",
    results(dst),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("lane" = C::Int {
        width: 64,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
    types(
        "src" = Tp::Or(&[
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
        "dst" = Tp::Or(&[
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
    matches("all of {src, dst} have same type" = Same(
        What::Type,
        &[
            "src",
            "dst"
        ]
    ))
)]
pub struct DupQLaneOp<'a> {
    #[slot(dst)]
    pub src: ValueId,
    #[attr(int = "i64")]
    pub lane: Attribute<'a>,
    pub dst: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept dupq_lane_accept_0 {
            input: r#"func.func @arm_sve_dupq_lane(
  %v16i8: vector<[16]xi8>, %v8i16: vector<[8]xi16>,
  %v8f16: vector<[8]xf16>, %v8bf16: vector<[8]xbf16>,
  %v4i32: vector<[4]xi32>, %v4f32: vector<[4]xf32>,
  %v2i64: vector<[2]xi64>, %v2f64: vector<[2]xf64>)
  -> (vector<[16]xi8>, vector<[8]xi16>, vector<[8]xf16>, vector<[8]xbf16>,
      vector<[4]xi32>, vector<[4]xf32>, vector<[2]xi64>, vector<[2]xf64>) {
  %0 = arm_sve.dupq_lane %v16i8[0]  : vector<[16]xi8>
  %1 = arm_sve.dupq_lane %v8i16[1]  : vector<[8]xi16>
  %2 = arm_sve.dupq_lane %v8f16[2]  : vector<[8]xf16>
  %3 = arm_sve.dupq_lane %v8bf16[3] : vector<[8]xbf16>
  %4 = arm_sve.dupq_lane %v4i32[4]  : vector<[4]xi32>
  %5 = arm_sve.dupq_lane %v4f32[5]  : vector<[4]xf32>
  %6 = arm_sve.dupq_lane %v2i64[6]  : vector<[2]xi64>
  %7 = arm_sve.dupq_lane %v2f64[7]  : vector<[2]xf64>

  return %0, %1, %2, %3, %4, %5, %6, %7
    : vector<[16]xi8>, vector<[8]xi16>, vector<[8]xf16>, vector<[8]xbf16>,
      vector<[4]xi32>, vector<[4]xf32>, vector<[2]xi64>, vector<[2]xf64>
}
"#,
            custom: r#"module {
  func.func @arm_sve_dupq_lane(%arg0: vector<[16]xi8>, %arg1: vector<[8]xi16>, %arg2: vector<[8]xf16>, %arg3: vector<[8]xbf16>, %arg4: vector<[4]xi32>, %arg5: vector<[4]xf32>, %arg6: vector<[2]xi64>, %arg7: vector<[2]xf64>) -> (vector<[16]xi8>, vector<[8]xi16>, vector<[8]xf16>, vector<[8]xbf16>, vector<[4]xi32>, vector<[4]xf32>, vector<[2]xi64>, vector<[2]xf64>) {
    %0 = arm_sve.dupq_lane %arg0[0] : vector<[16]xi8>
    %1 = arm_sve.dupq_lane %arg1[1] : vector<[8]xi16>
    %2 = arm_sve.dupq_lane %arg2[2] : vector<[8]xf16>
    %3 = arm_sve.dupq_lane %arg3[3] : vector<[8]xbf16>
    %4 = arm_sve.dupq_lane %arg4[4] : vector<[4]xi32>
    %5 = arm_sve.dupq_lane %arg5[5] : vector<[4]xf32>
    %6 = arm_sve.dupq_lane %arg6[6] : vector<[2]xi64>
    %7 = arm_sve.dupq_lane %arg7[7] : vector<[2]xf64>
    return %0, %1, %2, %3, %4, %5, %6, %7 : vector<[16]xi8>, vector<[8]xi16>, vector<[8]xf16>, vector<[8]xbf16>, vector<[4]xi32>, vector<[4]xf32>, vector<[2]xi64>, vector<[2]xf64>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[16]xi8>, vector<[8]xi16>, vector<[8]xf16>, vector<[8]xbf16>, vector<[4]xi32>, vector<[4]xf32>, vector<[2]xi64>, vector<[2]xf64>) -> (vector<[16]xi8>, vector<[8]xi16>, vector<[8]xf16>, vector<[8]xbf16>, vector<[4]xi32>, vector<[4]xf32>, vector<[2]xi64>, vector<[2]xf64>), sym_name = "arm_sve_dupq_lane"}> ({
  ^bb0(%arg0: vector<[16]xi8>, %arg1: vector<[8]xi16>, %arg2: vector<[8]xf16>, %arg3: vector<[8]xbf16>, %arg4: vector<[4]xi32>, %arg5: vector<[4]xf32>, %arg6: vector<[2]xi64>, %arg7: vector<[2]xf64>):
    %0 = "arm_sve.dupq_lane"(%arg0) <{lane = 0 : i64}> : (vector<[16]xi8>) -> vector<[16]xi8>
    %1 = "arm_sve.dupq_lane"(%arg1) <{lane = 1 : i64}> : (vector<[8]xi16>) -> vector<[8]xi16>
    %2 = "arm_sve.dupq_lane"(%arg2) <{lane = 2 : i64}> : (vector<[8]xf16>) -> vector<[8]xf16>
    %3 = "arm_sve.dupq_lane"(%arg3) <{lane = 3 : i64}> : (vector<[8]xbf16>) -> vector<[8]xbf16>
    %4 = "arm_sve.dupq_lane"(%arg4) <{lane = 4 : i64}> : (vector<[4]xi32>) -> vector<[4]xi32>
    %5 = "arm_sve.dupq_lane"(%arg5) <{lane = 5 : i64}> : (vector<[4]xf32>) -> vector<[4]xf32>
    %6 = "arm_sve.dupq_lane"(%arg6) <{lane = 6 : i64}> : (vector<[2]xi64>) -> vector<[2]xi64>
    %7 = "arm_sve.dupq_lane"(%arg7) <{lane = 7 : i64}> : (vector<[2]xf64>) -> vector<[2]xf64>
    "func.return"(%0, %1, %2, %3, %4, %5, %6, %7) : (vector<[16]xi8>, vector<[8]xi16>, vector<[8]xf16>, vector<[8]xbf16>, vector<[4]xi32>, vector<[4]xf32>, vector<[2]xi64>, vector<[2]xf64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
