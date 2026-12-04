#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.BitFieldSExtract`: Extract a bit field from an object, with sign extension.
///
/// Results are computed per component.
///
/// Result Type must be a scalar or vector of integer type.
///
/// The type of Base must be the same as Result Type.
///
/// If Count is greater than 0: The bits of Base numbered in [Offset, Offset
/// + Count -  1] (inclusive) become the bits numbered [0, Count - 1] of the
/// result. The remaining bits of the result will all be the same as bit
/// Offset + Count -  1 of Base.
///
/// Count  must be an integer type scalar. Count is the number of bits
/// extracted from Base. It will be consumed as an unsigned value. Count can
/// be 0, in which case the result will be 0.
///
/// Offset  must be an integer type scalar. Offset is the lowest-order bit
/// of the bit field to extract from Base.  It will be consumed as an
/// unsigned value.
///
/// The resulting value is undefined if Count or Offset or their sum is
/// greater than the number of bits in the result.
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.BitFieldSExtract %base, %offset, %count : vector<3xi32>, i8, i8
/// ```
#[mlir::op(
    "spirv.BitFieldSExtract",
    format = "$base `,` $offset `,` $count attr-dict `:` type($base) `,` type($offset) `,` type($count)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SignedOp
    ),
    effects(),
    kinds(operands = [
        K::Any,
        K::Integer,
        K::Integer
    ]),
    types(
        "base" = Tp::Or(&[
            Tp::Int(
                Some(8),
                None
            ),
            Tp::Int(
                Some(16),
                None
            ),
            Tp::Int(
                Some(32),
                None
            ),
            Tp::Int(
                Some(64),
                None
            ),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::FixedVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(8),
                        None
                    ),
                    Tp::Int(
                        Some(16),
                        None
                    ),
                    Tp::Int(
                        Some(32),
                        None
                    ),
                    Tp::Int(
                        Some(64),
                        None
                    )
                ])),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        2
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        3
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        4
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    )
                ])
            ])
        ]),
        "offset" = Tp::Or(&[
            Tp::Int(
                Some(8),
                None
            ),
            Tp::Int(
                Some(16),
                None
            ),
            Tp::Int(
                Some(32),
                None
            ),
            Tp::Int(
                Some(64),
                None
            )
        ]),
        "count" = Tp::Or(&[
            Tp::Int(
                Some(8),
                None
            ),
            Tp::Int(
                Some(16),
                None
            ),
            Tp::Int(
                Some(32),
                None
            ),
            Tp::Int(
                Some(64),
                None
            )
        ]),
        "result" = Tp::Or(&[
            Tp::Int(
                Some(8),
                None
            ),
            Tp::Int(
                Some(16),
                None
            ),
            Tp::Int(
                Some(32),
                None
            ),
            Tp::Int(
                Some(64),
                None
            ),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::FixedVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(8),
                        None
                    ),
                    Tp::Int(
                        Some(16),
                        None
                    ),
                    Tp::Int(
                        Some(32),
                        None
                    ),
                    Tp::Int(
                        Some(64),
                        None
                    )
                ])),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        2
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        3
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        4
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    )
                ])
            ])
        ])
    ),
    matches("all of {base, result} have same type" = Same(
        What::Type,
        &[
            "base",
            "result"
        ]
    ))
)]
pub struct BitFieldSExtractOp<'a> {
    #[slot(result)]
    pub base: ValueId,
    #[slot(offset_ty)]
    pub offset: ValueId,
    #[slot(count_ty)]
    pub count: ValueId,
    pub offset_ty: Type<'a>,
    pub count_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept bitfieldsextract_accept_0 {
            input: r#"func.func @bit_field_s_extract_vec(%base: vector<3xi32>, %offset: i8, %count: i8) -> vector<3xi32> {
  %0 = spirv.BitFieldSExtract %base, %offset, %count : vector<3xi32>, i8, i8
  spirv.ReturnValue %0 : vector<3xi32>
}


func.func @bit_field_u_extract_vec(%base: vector<3xi32>, %offset: i8, %count: i8) -> vector<3xi32> {
  %0 = spirv.BitFieldUExtract %base, %offset, %count : vector<3xi32>, i8, i8
  spirv.ReturnValue %0 : vector<3xi32>
}
"#,
            custom: r#"module {
  func.func @bit_field_s_extract_vec(%arg0: vector<3xi32>, %arg1: i8, %arg2: i8) -> vector<3xi32> {
    %0 = spirv.BitFieldSExtract %arg0, %arg1, %arg2 : vector<3xi32>, i8, i8
    spirv.ReturnValue %0 : vector<3xi32>
  }
  func.func @bit_field_u_extract_vec(%arg0: vector<3xi32>, %arg1: i8, %arg2: i8) -> vector<3xi32> {
    %0 = spirv.BitFieldUExtract %arg0, %arg1, %arg2 : vector<3xi32>, i8, i8
    spirv.ReturnValue %0 : vector<3xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<3xi32>, i8, i8) -> vector<3xi32>, sym_name = "bit_field_s_extract_vec"}> ({
  ^bb0(%arg3: vector<3xi32>, %arg4: i8, %arg5: i8):
    %1 = "spirv.BitFieldSExtract"(%arg3, %arg4, %arg5) : (vector<3xi32>, i8, i8) -> vector<3xi32>
    "spirv.ReturnValue"(%1) : (vector<3xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi32>, i8, i8) -> vector<3xi32>, sym_name = "bit_field_u_extract_vec"}> ({
  ^bb0(%arg0: vector<3xi32>, %arg1: i8, %arg2: i8):
    %0 = "spirv.BitFieldUExtract"(%arg0, %arg1, %arg2) : (vector<3xi32>, i8, i8) -> vector<3xi32>
    "spirv.ReturnValue"(%0) : (vector<3xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
