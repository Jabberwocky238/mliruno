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
#[mlir::op("spirv.KHR.CooperativeMatrixStore", format = "$pointer `,` $object `,` $stride `,` $matrix_layout ( `,` $memory_operand^)? ( `,` $alignment^)? attr-dict `:` qualified(type($pointer)) `,` qualified(type($object)) `,` qualified(type($stride))", ods("matrix_layout" = C::DialectCases("spirv.coop_matrix_layout_khr", Pick::OneOf(&["RowMajor", "ColumnMajor"])), "memory_operand" = C::Dialect("spirv.memory_access")), kinds(operands = [K::Any, K::Any, K::Integer]))]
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
