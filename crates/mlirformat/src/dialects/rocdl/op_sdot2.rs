#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Packed intra-lane dot-product with optional result clamping (`clamp`).
/// Computes `res = sum_i a[i]*b[i] + c`, where `a` and `b` hold packed
/// 4/8/16-bit data (for `dot2`,`dot4`,`dot8`).
///
/// Example:
/// ```mlir
/// %r = rocdl.sdot2 %a, %b, %c {clamp = true} :
///      (vector<2xi16>, vector<2xi16>, i32) -> i32
/// ```
#[mlir::op("rocdl.sdot2", format = "$a `,` $b `,` $c attr-dict `:` functional-type($a $b $c, $res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("clamp" = C::Int { width: 1, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Vector, K::Vector, K::Any]))]
pub struct sdot2<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(c_ty)]
    pub c: ValueId,
    #[attr(int = "i1", default = "0")]
    pub clamp: Option<Attribute<'a>>,
    #[dtype(is = "vector<2xi16>")]
    pub a_ty: Type<'a>,
    #[dtype(is = "vector<2xi16>")]
    pub b_ty: Type<'a>,
    #[dtype(is = i32)]
    pub c_ty: Type<'a>,
    #[dtype(is = i32)]
    pub res: Type<'a>,
}
