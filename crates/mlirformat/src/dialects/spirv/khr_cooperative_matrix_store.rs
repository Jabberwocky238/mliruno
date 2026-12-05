#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.KHR.CooperativeMatrixStore`: Stores a cooperative matrix through a pointer
///
/// Store a cooperative matrix through a pointer.
/// Pointer is a pointer. Its type must be an OpTypePointer whose Type operand
/// is a scalar or vector type. If the Shader capability was declared, Pointer
/// must point into an array and any ArrayStride decoration on Pointer is
/// ignored.
///
/// Object is the object to store. Its type must be an
/// OpTypeCooperativeMatrixKHR.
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
///   spirv.KHR.CooperativeMatrixStore %ptr, %obj, %stride, <RowMajor> :
///     !spirv.ptr<i32, StorageBuffer>, !spirv.coopmatrix<16x8xi32, Workgroup, MatrixA>, i32
///
///   spirv.KHR.CooperativeMatrixStore %ptr, %obj, %stride, <ColumnMajor>, <Volatile> :
///     !spirv.ptr<f32, StorageBuffer>, !spirv.coopmatrix<8x8xf32, Subgroup, MatrixAcc>, i64
/// ```
#[mlir::op(
    "spirv.KHR.CooperativeMatrixStore",
    verifier,
    format = "$pointer `,` $object `,` $stride `,` $matrix_layout (`,` $memory_operand^)? (`,` $alignment^)? attr-dict `:` qualified(type($pointer)) `,` qualified(type($object)) `,` qualified(type($stride))",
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
        K::Any,
        K::Integer
    ]),
    types(
        "pointer" = Tp::Dialect("spirv.ptr"),
        "object" = Tp::Dialect("spirv.coopmatrix"),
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
        ])
    )
)]
pub struct KHRCooperativeMatrixStoreOp<'a> {
    #[slot(pointer_ty)]
    pub pointer: ValueId,
    #[slot(object_ty)]
    pub object: ValueId,
    #[slot(stride_ty)]
    pub stride: ValueId,
    #[attr(dialect = "spirv.coop_matrix_layout_khr")]
    pub matrix_layout: Attribute<'a>,
    #[attr(dialect = "spirv.memory_access")]
    pub memory_operand: Option<Attribute<'a>>,
    #[attr(int = "i32")]
    pub alignment: Option<Attribute<'a>>,
    pub pointer_ty: Type<'a>,
    pub object_ty: Type<'a>,
    pub stride_ty: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for KHRCooperativeMatrixStoreOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::coop_matrix_memory(ssa, op, false)?;
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        reject_verify khr_cooperativematrixstore_reject_verify_0 {
            input: r#"spirv.func @cooperative_matrix_store_bad_object_type(%ptr : !spirv.ptr<i32, StorageBuffer>,
                                                     %stride : i32) "None" {
  spirv.KHR.CooperativeMatrixStore %ptr, %stride, %stride, <RowMajor> :
    !spirv.ptr<i32, StorageBuffer>, i32, i32
  spirv.Return
}
"#,
            error: r#"'spirv.KHR.CooperativeMatrixStore' op operand #1 must be any SPIR-V cooperative matrix type, but got 'i32'"#,
        }
        reject_verify khr_cooperativematrixstore_reject_verify_1 {
            input: r#"spirv.func @cooperative_matrix_store(%ptr : !spirv.ptr<i32, StorageBuffer>, %stride : i32,
                                     %m : !spirv.coopmatrix<8x16xi32, Workgroup, MatrixA>) "None" {
  spirv.KHR.CooperativeMatrixStore %ptr, %m, %stride, <RowMajor>, <Aligned> :
    !spirv.ptr<i32, StorageBuffer>, !spirv.coopmatrix<8x16xi32, Workgroup, MatrixA>, i32
  spirv.Return
}
"#,
            error: r#"'spirv.KHR.CooperativeMatrixStore' op missing value for the 'Aligned' memory operand"#,
        }
        accept khr_cooperativematrixstore_cover_0 {
            input: r#"spirv.func @cooperative_matrix_store(%ptr : !spirv.ptr<i32, StorageBuffer>, %stride : i32,
                                     %m : !spirv.coopmatrix<8x16xi32, Workgroup, MatrixA>) "None" {
  spirv.KHR.CooperativeMatrixStore %ptr, %m, %stride, <RowMajor> :
    !spirv.ptr<i32, StorageBuffer>, !spirv.coopmatrix<8x16xi32, Workgroup, MatrixA>, i32
  spirv.Return
}
"#,
            custom: r#"module {
  spirv.func @cooperative_matrix_store(%arg0: !spirv.ptr<i32, StorageBuffer>, %arg1: i32, %arg2: !spirv.coopmatrix<8x16xi32, Workgroup, MatrixA>) "None" {
    spirv.KHR.CooperativeMatrixStore %arg0, %arg2, %arg1, <RowMajor> : !spirv.ptr<i32, StorageBuffer>, !spirv.coopmatrix<8x16xi32, Workgroup, MatrixA>, i32
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.ptr<i32, StorageBuffer>, i32, !spirv.coopmatrix<8x16xi32, Workgroup, MatrixA>) -> (), sym_name = "cooperative_matrix_store"}> ({
  ^bb0(%arg0: !spirv.ptr<i32, StorageBuffer>, %arg1: i32, %arg2: !spirv.coopmatrix<8x16xi32, Workgroup, MatrixA>):
    "spirv.KHR.CooperativeMatrixStore"(%arg0, %arg2, %arg1) <{matrix_layout = #spirv.coop_matrix_layout_khr<RowMajor>}> : (!spirv.ptr<i32, StorageBuffer>, !spirv.coopmatrix<8x16xi32, Workgroup, MatrixA>, i32) -> ()
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept khr_cooperativematrixstore_cover_1 {
            input: r#"spirv.func @cooperative_matrix_store_aligned(%ptr : !spirv.ptr<i32, StorageBuffer>, %stride : i32,
                                     %m : !spirv.coopmatrix<8x16xi32, Workgroup, MatrixA>) "None" {
  spirv.KHR.CooperativeMatrixStore %ptr, %m, %stride, <RowMajor>, <Aligned>, 16 :
    !spirv.ptr<i32, StorageBuffer>, !spirv.coopmatrix<8x16xi32, Workgroup, MatrixA>, i32
  spirv.Return
}
"#,
            custom: r#"module {
  spirv.func @cooperative_matrix_store_aligned(%arg0: !spirv.ptr<i32, StorageBuffer>, %arg1: i32, %arg2: !spirv.coopmatrix<8x16xi32, Workgroup, MatrixA>) "None" {
    spirv.KHR.CooperativeMatrixStore %arg0, %arg2, %arg1, <RowMajor>, <Aligned>, 16 : !spirv.ptr<i32, StorageBuffer>, !spirv.coopmatrix<8x16xi32, Workgroup, MatrixA>, i32
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.ptr<i32, StorageBuffer>, i32, !spirv.coopmatrix<8x16xi32, Workgroup, MatrixA>) -> (), sym_name = "cooperative_matrix_store_aligned"}> ({
  ^bb0(%arg0: !spirv.ptr<i32, StorageBuffer>, %arg1: i32, %arg2: !spirv.coopmatrix<8x16xi32, Workgroup, MatrixA>):
    "spirv.KHR.CooperativeMatrixStore"(%arg0, %arg2, %arg1) <{alignment = 16 : i32, matrix_layout = #spirv.coop_matrix_layout_khr<RowMajor>, memory_operand = #spirv.memory_access<Aligned>}> : (!spirv.ptr<i32, StorageBuffer>, !spirv.coopmatrix<8x16xi32, Workgroup, MatrixA>, i32) -> ()
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
