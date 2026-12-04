#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.BitFieldUExtract`: Extract a bit field from an object, without sign extension.
///
/// The semantics are the same as with OpBitFieldSExtract with the exception
/// that there is no sign extension. The remaining bits of the result will
/// all be 0.
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.BitFieldUExtract %base, %offset, %count : vector<3xi32>, i8, i8
/// ```
#[mlir::op(
    "spirv.BitFieldUExtract",
    format = "$base `,` $offset `,` $count attr-dict `:` type($base) `,` type($offset) `,` type($count)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        UnsignedOp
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
pub struct BitFieldUExtractOp<'a> {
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
        accept bitfielduextract_accept_0 {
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
        reject_verify bitfielduextract_reject_verify_1 {
            input: r#"func.func @bit_field_u_extract_invalid_result_type(%base: vector<3xi32>, %offset: i32, %count: i16) -> vector<4xi32> {
  %0 = "spirv.BitFieldUExtract" (%base, %offset, %count) : (vector<3xi32>, i32, i16) -> vector<4xi32>
  spirv.ReturnValue %0 : vector<4xi32>
}
"#,
            error: r#"'spirv.BitFieldUExtract' op failed to verify that all of {base, result} have same type"#,
        }
    }
}
