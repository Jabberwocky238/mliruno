#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.cvt.f32.bf8`: Convert bf8 to f32
///
/// Convert 8-bit bf8 value from the `byteSel`th bit of `srcA` to fp32.
///
/// Example:
/// ```mlir
/// // Convert bf8 byte 0 to f32.
/// %0 = rocdl.cvt.f32.bf8 %src[0] : f32
/// ```
#[mlir::op("rocdl.cvt.f32.bf8", format = "attr-dict $srcA `[` $byteSel `]` `:` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("byteSel" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Integer]))]
pub struct CvtF32Bf8Op<'a> {
    #[slot(src_a_ty, name = "srcA")]
    pub src_a: ValueId,
    #[attr(name = "byteSel", int = "i32")]
    pub byte_sel: Attribute<'a>,
    #[dtype(is = i32)]
    pub src_a_ty: Type<'a>,
    pub res: Type<'a>,
}
