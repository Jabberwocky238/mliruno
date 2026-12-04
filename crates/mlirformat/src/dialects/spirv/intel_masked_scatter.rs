#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.INTEL.MaskedScatter`: Scatter values to memory using a vector of pointers and a mask
///
/// Writes values from a vector into memory locations pointed to by a
/// vector of pointers. Only lanes where the mask is true are written.
///
/// PtrVector must be a vector of pointers to the scalar element type of
/// InputVector. It must have the same number of components as InputVector.
///
/// Alignment is the known minimum alignment in bytes of each pointer in
/// PtrVector.
///
/// Mask must be a vector of boolean type with the same number of components
/// as InputVector.
///
/// InputVector is the vector of values to scatter into memory.
///
/// #### Example:
///
/// ```mlir
/// spirv.INTEL.MaskedScatter %ptrs, %alignment, %mask, %values
///           : vector<4x!spirv.ptr<f32, CrossWorkgroup>>, i32,
///             vector<4xi1>, vector<4xf32>
/// ```
#[mlir::op(
    "spirv.INTEL.MaskedScatter",
    format = "$ptr_vector `,` $alignment `,` $mask `,` $input_vector attr-dict `:` type($ptr_vector) `,` type($alignment) `,` type($mask) `,` type($input_vector)",
    kinds(operands = [
        K::Vector,
        K::Integer,
        K::Vector,
        K::Vector
    ]),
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
        "input_vector" = Tp::And(&[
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
    matches("mask must be a vector of i1 matching input shape" = With(
        "input_vector",
        "mask",
        Xf::I1Shape
    ))
)]
pub struct INTELMaskedScatterOp<'a> {
    #[slot(ptr_vector_ty)]
    pub ptr_vector: ValueId,
    #[slot(alignment_ty)]
    pub alignment: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(input_vector_ty)]
    pub input_vector: ValueId,
    pub ptr_vector_ty: Type<'a>,
    #[dtype(is = i32)]
    pub alignment_ty: Type<'a>,
    #[dtype(i1 = input_vector_ty)]
    pub mask_ty: Type<'a>,
    pub input_vector_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intel_maskedscatter_accept_0 {
            input: r#"spirv.func @masked_scatter(
    %ptrs : vector<4x!spirv.ptr<f32, CrossWorkgroup>>,
    %alignment : i32,
    %mask : vector<4xi1>,
    %values : vector<4xf32>) "None" {
  spirv.INTEL.MaskedScatter %ptrs, %alignment, %mask, %values
       : vector<4x!spirv.ptr<f32, CrossWorkgroup>>, i32,
         vector<4xi1>, vector<4xf32>
  spirv.Return
}
"#,
            custom: r#"module {
  spirv.func @masked_scatter(%arg0: vector<4x!spirv.ptr<f32, CrossWorkgroup>>, %arg1: i32, %arg2: vector<4xi1>, %arg3: vector<4xf32>) "None" {
    spirv.INTEL.MaskedScatter %arg0, %arg1, %arg2, %arg3 : vector<4x!spirv.ptr<f32, CrossWorkgroup>>, i32, vector<4xi1>, vector<4xf32>
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4x!spirv.ptr<f32, CrossWorkgroup>>, i32, vector<4xi1>, vector<4xf32>) -> (), sym_name = "masked_scatter"}> ({
  ^bb0(%arg0: vector<4x!spirv.ptr<f32, CrossWorkgroup>>, %arg1: i32, %arg2: vector<4xi1>, %arg3: vector<4xf32>):
    "spirv.INTEL.MaskedScatter"(%arg0, %arg1, %arg2, %arg3) : (vector<4x!spirv.ptr<f32, CrossWorkgroup>>, i32, vector<4xi1>, vector<4xf32>) -> ()
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify intel_maskedscatter_reject_verify_1 {
            input: r#"spirv.func @masked_scatter_pointee_mismatch(
    %ptrs : vector<4x!spirv.ptr<i32, CrossWorkgroup>>,
    %alignment : i32,
    %mask : vector<4xi1>,
    %values : vector<4xf32>) "None" {
  spirv.INTEL.MaskedScatter %ptrs, %alignment, %mask, %values
       : vector<4x!spirv.ptr<i32, CrossWorkgroup>>, i32,
         vector<4xi1>, vector<4xf32>
  spirv.Return
}
"#,
            error: r#"'spirv.INTEL.MaskedScatter' op failed to verify that pointee type of ptr_vector must match input element type"#,
        }
        reject_verify intel_maskedscatter_reject_verify_2 {
            input: r#"spirv.func @masked_scatter_mask_count_mismatch(
    %ptrs : vector<4x!spirv.ptr<f32, CrossWorkgroup>>,
    %alignment : i32,
    %mask : vector<2xi1>,
    %values : vector<4xf32>) "None" {
  spirv.INTEL.MaskedScatter %ptrs, %alignment, %mask, %values
       : vector<4x!spirv.ptr<f32, CrossWorkgroup>>, i32,
         vector<2xi1>, vector<4xf32>
  spirv.Return
}
"#,
            error: r#"'spirv.INTEL.MaskedScatter' op failed to verify that mask must be a vector of i1 matching input shape"#,
        }
    }
}
