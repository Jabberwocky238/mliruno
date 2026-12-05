#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.KHR.CooperativeMatrixLoad`: Loads a cooperative matrix through a pointer
///
/// Load a cooperative matrix through a pointer.
///
/// Result Type is the type of the loaded object. It must be a cooperative
/// matrix type.
///
/// Pointer is a pointer. Its type must be an OpTypePointer whose Type operand is
/// a scalar or vector type. If the Shader capability was declared, Pointer must
/// point into an array and any ArrayStride decoration on Pointer is ignored.
///
/// MemoryLayout specifies how matrix elements are laid out in memory. It must
/// come from a 32-bit integer constant instruction whose value corresponds to a
/// Cooperative Matrix Layout. See the Cooperative Matrix Layout table for a
/// description of the layouts and detailed layout-specific rules.
///
/// Stride further qualifies how matrix elements are laid out in memory. It must
/// be a scalar integer type and its exact semantics depend on MemoryLayout.
///
/// Memory Operand must be a Memory Operand literal. If not present, it is the
/// same as specifying None.
///
/// NOTE: In earlier versions of the SPIR-V spec, 'Memory Operand' was known
/// as 'Memory Access'.
///
/// For a given dynamic instance of this instruction, all operands of this
/// instruction must be the same for all invocations in a given scope instance
/// (where the scope is the scope the cooperative matrix type was created with).
/// All invocations in a given scope instance must be active or all must be
/// inactive.
///
/// TODO: In the SPIR-V spec, `stride` is an optional argument. We should also
/// support this optionality in the SPIR-V dialect.
///
/// #### Example:
///
/// ```text
/// %0 = spirv.KHR.CooperativeMatrixLoad %ptr, %stride, <RowMajor>
///      : !spirv.ptr<i32, StorageBuffer>, i32
///          -> !spirv.KHR.coopmatrix<16x8xi32, Workgroup, MatrixA>
///
/// %1 = spirv.KHR.CooperativeMatrixLoad %ptr, %stride, <ColumnMajor>, <Volatile>
///      : !spirv.ptr<f32, StorageBuffer>, i64
///          -> !spirv.KHR.coopmatrix<8x8xf32, Subgroup, MatrixAcc>
/// ```
#[mlir::op(
    "spirv.KHR.CooperativeMatrixLoad",
    verifier,
    format = "$pointer `,` $stride `,` $matrix_layout (`,` $memory_operand^)? (`,` $alignment^)? attr-dict `:` qualified(type($pointer)) `,` qualified(type($stride)) `->` type($result)",
    results(result),
    ods(
        "matrix_layout" = C::DialectCases(
            "spirv.coop_matrix_layout_khr",
            Pick::OneOf(&[
                "RowMajor",
                "ColumnMajor"
            ])
        ),
        "memory_operand" = C::Dialect("spirv.memory_access")
    ),
    kinds(operands = [
        K::Any,
        K::Integer
    ]),
    types(
        "pointer" = Tp::Dialect("spirv.ptr"),
        "stride" = Tp::Or(&[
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
        "result" = Tp::Dialect("spirv.coopmatrix")
    )
)]
pub struct KHRCooperativeMatrixLoadOp<'a> {
    #[slot(pointer_ty)]
    pub pointer: ValueId,
    #[slot(stride_ty)]
    pub stride: ValueId,
    #[attr(dialect = "spirv.coop_matrix_layout_khr")]
    pub matrix_layout: Attribute<'a>,
    #[attr(dialect = "spirv.memory_access")]
    pub memory_operand: Option<Attribute<'a>>,
    #[attr(int = "i32")]
    pub alignment: Option<Attribute<'a>>,
    pub pointer_ty: Type<'a>,
    pub stride_ty: Type<'a>,
    pub result: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for KHRCooperativeMatrixLoadOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::coop_matrix_memory(ssa, op, true)?;
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        reject_verify khr_cooperativematrixload_reject_verify_0 {
            input: r#"spirv.func @cooperative_matrix_load_aligned(%ptr : !spirv.ptr<i32, StorageBuffer>, %stride : i32) "None" {
  %0 = spirv.KHR.CooperativeMatrixLoad %ptr, %stride, <ColumnMajor>, <Aligned> :
    !spirv.ptr<i32, StorageBuffer>, i32 -> !spirv.coopmatrix<8x16xi32, Subgroup, MatrixA>
  spirv.Return
}
"#,
            error: r#"'spirv.KHR.CooperativeMatrixLoad' op missing value for the 'Aligned' memory operand"#,
        }
        reject_verify khr_cooperativematrixload_reject_verify_1 {
            input: r#"spirv.func @cooperative_matrix_load_aligned(%ptr : !spirv.ptr<i32, StorageBuffer>, %stride : i32) "None" {
  %0 = spirv.KHR.CooperativeMatrixLoad %ptr, %stride, <ColumnMajor>, <Volatile|Aligned> :
    !spirv.ptr<i32, StorageBuffer>, i32 -> !spirv.coopmatrix<8x16xi32, Subgroup, MatrixA>
  spirv.Return
}
"#,
            error: r#"'spirv.KHR.CooperativeMatrixLoad' op missing value for the 'Aligned' memory operand"#,
        }
        accept khr_cooperativematrixload_cover_0 {
            input: r#"spirv.func @cooperative_matrix_load(%ptr : !spirv.ptr<i32, StorageBuffer>, %stride : i32) "None" {
  %0 = spirv.KHR.CooperativeMatrixLoad %ptr, %stride, <RowMajor> :
    !spirv.ptr<i32, StorageBuffer>, i32 -> !spirv.coopmatrix<16x8xi32, Workgroup, MatrixA>
  spirv.Return
}
"#,
            custom: r#"module {
  spirv.func @cooperative_matrix_load(%arg0: !spirv.ptr<i32, StorageBuffer>, %arg1: i32) "None" {
    %0 = spirv.KHR.CooperativeMatrixLoad %arg0, %arg1, <RowMajor> : !spirv.ptr<i32, StorageBuffer>, i32 -> !spirv.coopmatrix<16x8xi32, Workgroup, MatrixA>
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.ptr<i32, StorageBuffer>, i32) -> (), sym_name = "cooperative_matrix_load"}> ({
  ^bb0(%arg0: !spirv.ptr<i32, StorageBuffer>, %arg1: i32):
    %0 = "spirv.KHR.CooperativeMatrixLoad"(%arg0, %arg1) <{matrix_layout = #spirv.coop_matrix_layout_khr<RowMajor>}> : (!spirv.ptr<i32, StorageBuffer>, i32) -> !spirv.coopmatrix<16x8xi32, Workgroup, MatrixA>
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept khr_cooperativematrixload_cover_1 {
            input: r#"spirv.func @cooperative_matrix_load_aligned(%ptr : !spirv.ptr<i32, StorageBuffer>, %stride : i32) "None" {
  %0 = spirv.KHR.CooperativeMatrixLoad %ptr, %stride, <RowMajor>, <Aligned>, 16 :
    !spirv.ptr<i32, StorageBuffer>, i32 -> !spirv.coopmatrix<16x8xi32, Workgroup, MatrixA>
  spirv.Return
}
"#,
            custom: r#"module {
  spirv.func @cooperative_matrix_load_aligned(%arg0: !spirv.ptr<i32, StorageBuffer>, %arg1: i32) "None" {
    %0 = spirv.KHR.CooperativeMatrixLoad %arg0, %arg1, <RowMajor>, <Aligned>, 16 : !spirv.ptr<i32, StorageBuffer>, i32 -> !spirv.coopmatrix<16x8xi32, Workgroup, MatrixA>
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.ptr<i32, StorageBuffer>, i32) -> (), sym_name = "cooperative_matrix_load_aligned"}> ({
  ^bb0(%arg0: !spirv.ptr<i32, StorageBuffer>, %arg1: i32):
    %0 = "spirv.KHR.CooperativeMatrixLoad"(%arg0, %arg1) <{alignment = 16 : i32, matrix_layout = #spirv.coop_matrix_layout_khr<RowMajor>, memory_operand = #spirv.memory_access<Aligned>}> : (!spirv.ptr<i32, StorageBuffer>, i32) -> !spirv.coopmatrix<16x8xi32, Workgroup, MatrixA>
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
