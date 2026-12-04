#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.INTEL.MaskedGather`: Gather values from memory using a vector of pointers and a mask
///
/// Reads values from a vector of pointers gathering them into a result
/// vector. Lanes where the mask is false receive the corresponding
/// FillEmpty value.
///
/// Result Type must be a vector of numerical type.
///
/// PtrVector must be a vector of pointers to the scalar element type of
/// Result Type. It must have the same number of components as Result Type.
///
/// Alignment is the known minimum alignment in bytes of each pointer in
/// PtrVector.
///
/// Mask must be a vector of boolean type with the same number of components
/// as Result Type.
///
/// FillEmpty must have the same type as Result Type.
///
/// #### Example:
///
/// ```mlir
/// %result = spirv.INTEL.MaskedGather %ptrs, %alignment, %mask, %fill
///           : vector<4x!spirv.ptr<f32, CrossWorkgroup>>, i32,
///             vector<4xi1>, vector<4xf32> -> vector<4xf32>
/// ```
#[mlir::op(
    "spirv.INTEL.MaskedGather",
    format = "$ptr_vector `,` $alignment `,` $mask `,` $fill_empty attr-dict `:` type($ptr_vector) `,` type($alignment) `,` type($mask) `,` type($fill_empty) `->` type($result)",
    results(result),
    kinds(
        operands = [
            K::Vector,
            K::Integer,
            K::Vector,
            K::Vector
        ],
        results = [K::Vector]
    ),
    types(
        "ptr_vector" = Tp::And(&[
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
            Tp::Elem(&Tp::Dialect("spirv.ptr")),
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
        ]),
        "alignment" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "mask" = Tp::And(&[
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
            Tp::Elem(&Tp::Int(
                Some(1),
                Some(Sign::Signless)
            )),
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
        ]),
        "fill_empty" = Tp::And(&[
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
                ),
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::F64)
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
        ]),
        "result" = Tp::And(&[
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
                ),
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::F64)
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
    ),
    matches(
        "all of {fill_empty, result} have same type" = Same(
            What::Type,
            &[
                "fill_empty",
                "result"
            ]
        ),
        "mask must be a vector of i1 matching result shape" = With(
            "result",
            "mask",
            Xf::I1Shape
        )
    )
)]
pub struct INTELMaskedGatherOp<'a> {
    #[slot(ptr_vector_ty)]
    pub ptr_vector: ValueId,
    #[slot(alignment_ty)]
    pub alignment: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(result)]
    pub fill_empty: ValueId,
    pub ptr_vector_ty: Type<'a>,
    #[dtype(is = i32)]
    pub alignment_ty: Type<'a>,
    #[dtype(i1 = result)]
    pub mask_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intel_maskedgather_accept_0 {
            input: r#"spirv.func @masked_gather(
    %ptrs : vector<4x!spirv.ptr<f32, CrossWorkgroup>>,
    %alignment : i32,
    %mask : vector<4xi1>,
    %fill : vector<4xf32>) "None" {
  %0 = spirv.INTEL.MaskedGather %ptrs, %alignment, %mask, %fill
       : vector<4x!spirv.ptr<f32, CrossWorkgroup>>, i32,
         vector<4xi1>, vector<4xf32> -> vector<4xf32>
  spirv.Return
}
"#,
            custom: r#"module {
  spirv.func @masked_gather(%arg0: vector<4x!spirv.ptr<f32, CrossWorkgroup>>, %arg1: i32, %arg2: vector<4xi1>, %arg3: vector<4xf32>) "None" {
    %0 = spirv.INTEL.MaskedGather %arg0, %arg1, %arg2, %arg3 : vector<4x!spirv.ptr<f32, CrossWorkgroup>>, i32, vector<4xi1>, vector<4xf32> -> vector<4xf32>
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4x!spirv.ptr<f32, CrossWorkgroup>>, i32, vector<4xi1>, vector<4xf32>) -> (), sym_name = "masked_gather"}> ({
  ^bb0(%arg0: vector<4x!spirv.ptr<f32, CrossWorkgroup>>, %arg1: i32, %arg2: vector<4xi1>, %arg3: vector<4xf32>):
    %0 = "spirv.INTEL.MaskedGather"(%arg0, %arg1, %arg2, %arg3) : (vector<4x!spirv.ptr<f32, CrossWorkgroup>>, i32, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept intel_maskedgather_accept_1 {
            input: r#"spirv.func @masked_gather_i32(
    %ptrs : vector<4x!spirv.ptr<i32, CrossWorkgroup>>,
    %alignment : i32,
    %mask : vector<4xi1>,
    %fill : vector<4xi32>) "None" {
  %0 = spirv.INTEL.MaskedGather %ptrs, %alignment, %mask, %fill
       : vector<4x!spirv.ptr<i32, CrossWorkgroup>>, i32,
         vector<4xi1>, vector<4xi32> -> vector<4xi32>
  spirv.Return
}
"#,
            custom: r#"module {
  spirv.func @masked_gather_i32(%arg0: vector<4x!spirv.ptr<i32, CrossWorkgroup>>, %arg1: i32, %arg2: vector<4xi1>, %arg3: vector<4xi32>) "None" {
    %0 = spirv.INTEL.MaskedGather %arg0, %arg1, %arg2, %arg3 : vector<4x!spirv.ptr<i32, CrossWorkgroup>>, i32, vector<4xi1>, vector<4xi32> -> vector<4xi32>
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4x!spirv.ptr<i32, CrossWorkgroup>>, i32, vector<4xi1>, vector<4xi32>) -> (), sym_name = "masked_gather_i32"}> ({
  ^bb0(%arg0: vector<4x!spirv.ptr<i32, CrossWorkgroup>>, %arg1: i32, %arg2: vector<4xi1>, %arg3: vector<4xi32>):
    %0 = "spirv.INTEL.MaskedGather"(%arg0, %arg1, %arg2, %arg3) : (vector<4x!spirv.ptr<i32, CrossWorkgroup>>, i32, vector<4xi1>, vector<4xi32>) -> vector<4xi32>
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify intel_maskedgather_reject_verify_2 {
            input: r#"spirv.func @masked_gather_mask_not_bool(
    %ptrs : vector<4x!spirv.ptr<f32, CrossWorkgroup>>,
    %alignment : i32,
    %mask : vector<4xi8>,
    %fill : vector<4xf32>) "None" {
  %0 = spirv.INTEL.MaskedGather %ptrs, %alignment, %mask, %fill
       : vector<4x!spirv.ptr<f32, CrossWorkgroup>>, i32,
         vector<4xi8>, vector<4xf32> -> vector<4xf32>
  spirv.Return
}
"#,
            error: r#"'spirv.INTEL.MaskedGather' op operand #2 must be fixed-length vector of bool values of length 2/3/4/8/16 of ranks 1, but got 'vector<4xi8>'"#,
        }
        reject_verify intel_maskedgather_reject_verify_3 {
            input: r#"spirv.func @masked_gather_elem_count_mismatch(
    %ptrs : vector<2x!spirv.ptr<f32, CrossWorkgroup>>,
    %alignment : i32,
    %mask : vector<4xi1>,
    %fill : vector<4xf32>) "None" {
  %0 = spirv.INTEL.MaskedGather %ptrs, %alignment, %mask, %fill
       : vector<2x!spirv.ptr<f32, CrossWorkgroup>>, i32,
         vector<4xi1>, vector<4xf32> -> vector<4xf32>
  spirv.Return
}
"#,
            error: r#"'spirv.INTEL.MaskedGather' op failed to verify that pointee type of ptr_vector must match result element type"#,
        }
    }
}
