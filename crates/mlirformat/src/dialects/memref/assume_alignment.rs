#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.assume_alignment`: assumption that gives alignment information to the input memref
///
/// The `assume_alignment` operation takes a memref and an integer alignment
/// value. It returns a new SSA value of the same memref type, but associated
/// with the assumption that the underlying buffer is aligned to the given
/// alignment.
///
/// If the buffer isn't aligned to the given alignment, its result is poison.
/// This operation doesn't affect the semantics of a program where the
/// alignment assumption holds true. It is intended for optimization purposes,
/// allowing the compiler to generate more efficient code based on the
/// alignment assumption. The optimization is best-effort.
#[mlir::op("memref.assume_alignment", asm_name = "assume_align", format = "$memref `,` $alignment attr-dict `:` type($memref)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects(), ods("alignment" = C::Int { width: 32, sign: Sign::Signless, min: Some(1), cases: None }), kinds(operands = [K::MemRef], results = [K::MemRef]))]
pub struct AssumeAlignmentOp<'a> {
    #[slot(result)]
    pub memref: ValueId,
    #[attr(int = "i32")]
    pub alignment: Attribute<'a>,
    pub result: Type<'a>,
}
