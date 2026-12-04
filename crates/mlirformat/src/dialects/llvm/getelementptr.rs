#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// This operation mirrors LLVM IRs 'getelementptr' operation that is used to
/// perform pointer arithmetic.
///
/// Like in LLVM IR, it is possible to use both constants as well as SSA values
/// as indices. In the case of indexing within a structure, it is required to
/// either use constant indices directly, or supply a constant SSA value.
///
/// The no-wrap flags can be used to specify the low-level pointer arithmetic
/// overflow behavior that LLVM uses after lowering the operation to LLVM IR.
/// Valid options include 'inbounds' (pointer arithmetic must be within object
/// bounds), 'nusw' (no unsigned signed wrap), and 'nuw' (no unsigned wrap).
/// Note that 'inbounds' implies 'nusw' which is ensured by the enum
/// definition. The flags can be set individually or in combination.
///
/// Examples:
///
/// ```mlir
/// // GEP with an SSA value offset
/// %0 = llvm.getelementptr %1[%2] : (!llvm.ptr, i64) -> !llvm.ptr, f32
///
/// // GEP with a constant offset and the inbounds attribute set
/// %0 = llvm.getelementptr inbounds %1[3] : (!llvm.ptr) -> !llvm.ptr, f32
///
/// // GEP with constant offsets into a structure
/// %0 = llvm.getelementptr %1[0, 1]
///    : (!llvm.ptr) -> !llvm.ptr, !llvm.struct<(i32, f32)>
/// ```
///
/// Generic form only (directive `custom<GEPIndices>`).
#[mlir::op("llvm.getelementptr", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("rawConstantIndices" = C::DenseArray { elem: Elem::Int(32), order: None, min: None }, "elem_type" = C::Type(None)))]
pub struct GEPOp<'a> {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(dynamic_indices_ty, name = "dynamicIndices")]
    pub dynamic_indices: Vec<ValueId>,
    #[attr(name = "rawConstantIndices", dense = "i32")]
    pub raw_constant_indices: Attribute<'a>,
    pub elem_type: Attribute<'a>,
    #[attr(name = "noWrapFlags", int = "i32", default = "0", bits = "/|/none=0;inbounds_flag=1;nusw=2;nuw=4;inbounds=3")]
    pub no_wrap_flags: Option<Attribute<'a>>,
    pub base_ty: Type<'a>,
    pub dynamic_indices_ty: Vec<Type<'a>>,
    pub res: Type<'a>,
}
