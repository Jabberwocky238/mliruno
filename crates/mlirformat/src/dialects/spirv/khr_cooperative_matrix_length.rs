#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.KHR.CooperativeMatrixLength`: Queries the number of cooperative matrix components
///
/// Number of components of a cooperative matrix type accessible to each
/// invocation when treated as a composite.
///
/// The type attribute must be a cooperative matrix type.
///
/// #### Example:
///
/// ```text
/// %0 = spirv.KHR.CooperativeMatrixLength :
///        !spirv.coopmatrix<8x16xi32, Subgroup, MatrixA>
/// ```
#[mlir::op(
    "spirv.KHR.CooperativeMatrixLength",
    format = "attr-dict `:` $cooperative_matrix_type",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(results = [K::Integer]),
    types(
        "cooperative_matrix_type" = Tp::Dialect("spirv.coopmatrix"),
        "result" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    )
)]
pub struct KHRCooperativeMatrixLengthOp<'a> {
    pub cooperative_matrix_type: Attribute<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept khr_cooperativematrixlength_accept_0 {
            input: r#"spirv.func @cooperative_matrix_length() -> i32 "None" {
  %0 = spirv.KHR.CooperativeMatrixLength : !spirv.coopmatrix<8x16xi32, Subgroup, MatrixA>
  spirv.ReturnValue %0 : i32
}
"#,
            custom: r#"module {
  spirv.func @cooperative_matrix_length() -> i32 "None" {
    %0 = spirv.KHR.CooperativeMatrixLength : !spirv.coopmatrix<8x16xi32, Subgroup, MatrixA>
    spirv.ReturnValue %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> i32, sym_name = "cooperative_matrix_length"}> ({
    %0 = "spirv.KHR.CooperativeMatrixLength"() <{cooperative_matrix_type = !spirv.coopmatrix<8x16xi32, Subgroup, MatrixA>}> : () -> i32
    "spirv.ReturnValue"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
