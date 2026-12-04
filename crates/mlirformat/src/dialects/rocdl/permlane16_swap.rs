#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Performs a `permlane16.swap` operation with the given operands, applying the
/// permutation specified by $fi to the provided inputs.
///
/// Example:
/// ```mlir
/// // Swap lanes between groups of 16 threads.
/// %res = rocdl.permlane16.swap %src, %src, 0, -1 : (i32, i32) -> !llvm.struct<(i32, i32)>
/// ```
#[mlir::op("rocdl.permlane16.swap", format = "attr-dict $old `,` $src `,` $fi `,` $boundControl `:` `(` type($old) `,` type($src) `)` `->` type($res)", results(res), ods("fi" = C::Int { width: 1, sign: Sign::Signless, min: None, cases: None }, "boundControl" = C::Int { width: 1, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Integer, K::Integer]))]
pub struct Permlane16SwapOp<'a> {
    #[slot(old_ty)]
    pub old: ValueId,
    #[slot(src_ty)]
    pub src: ValueId,
    #[attr(int = "i1")]
    pub fi: Attribute<'a>,
    #[attr(name = "boundControl", int = "i1")]
    pub bound_control: Attribute<'a>,
    #[dtype(is = i32)]
    pub old_ty: Type<'a>,
    #[dtype(is = i32)]
    pub src_ty: Type<'a>,
    #[dtype(is = i32, strip = "llvm.struct")]
    pub res: Type<'a>,
}
