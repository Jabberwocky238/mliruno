#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Performs a `permlanex16` operation with the given operands, applying the
/// permutation specified by $fi to the provided inputs.
///
/// Example:
/// ```mlir
/// // Scalar permlanex16.
/// %ret0 = rocdl.permlanex16 %src0, %src0, %sel, %sel, 0, -1 : f32, i32
///
/// // Vector permlanex16.
/// %ret1 = rocdl.permlanex16 %src1, %src1, %sel, %sel, 0, -1 : vector<2xf32>, i32
/// ```
#[mlir::op("rocdl.permlanex16", format = "attr-dict $old `,` $src0 `,` $src1 `,` $src2 `,` $fi `,` $boundControl `:` type($src0) `,` type($src1)", results(res), ods("fi" = C::Int { width: 1, sign: Sign::Signless, min: None, cases: None }, "boundControl" = C::Int { width: 1, sign: Sign::Signless, min: None, cases: None }))]
pub struct PermlaneX16Op<'a> {
    #[slot(res)]
    pub old: ValueId,
    #[slot(res)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src1_ty)]
    pub src2: ValueId,
    #[attr(int = "i1")]
    pub fi: Attribute<'a>,
    #[attr(name = "boundControl", int = "i1")]
    pub bound_control: Attribute<'a>,
    pub src1_ty: Type<'a>,
    pub res: Type<'a>,
}
