#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.allocate_dir`: allocate directive
///
/// The storage for each list item that appears in the allocate directive is
/// provided an allocation through the memory allocator.
///
/// The `align` clause is used to specify the byte alignment to use for
/// allocations associated with the construct on which the clause appears.
///
/// `allocator` specifies the memory allocator to be used for allocations
/// associated with the construct on which the clause appears.
#[mlir::op("omp.allocate_dir", format = "`(` $varList `:` type($varList) `)` oilist( `align` `(` $align `)` | `allocator` `(` $allocator `:` type($allocator) `)` ) attr-dict", traits(AttrSizedOperandSegments), ods("align" = C::Int { width: 64, sign: Sign::Signless, min: Some(1), cases: None }))]
pub struct AllocateDirOp<'a> {
    #[slot(var_list_ty, name = "varList")]
    pub var_list: Vec<ValueId>,
    #[slot(allocator_ty)]
    pub allocator: Vec<ValueId>,
    #[attr(int = "i64")]
    pub align: Option<Attribute<'a>>,
    pub var_list_ty: Vec<Type<'a>>,
    pub allocator_ty: Vec<Type<'a>>,
}
