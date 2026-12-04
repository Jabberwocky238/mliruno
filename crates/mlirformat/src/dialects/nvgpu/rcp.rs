#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvgpu.rcp`: The reciprocal calculation for vector types
///
/// Reciprocal calculation for `vector` types using `nvvm.rcp` OPs.
///
/// Currently, only the `approx` rounding mode and `ftz` are supported, and only for the `f32` type.
///
/// The input and output must be of the same vector type and shape.
#[mlir::op("nvgpu.rcp", format = "$in attr-dict `:` type($out)", results(out), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects(), ods("rounding" = C::DialectCases("nvvm.fp_rnd_mode", Pick::OneOf(&["none", "rn", "rm", "rp", "rz", "rna", "rs"])), "approx" = C::Bool, "ftz" = C::Bool), kinds(operands = [K::Vector], results = [K::Vector]))]
pub struct RcpOp<'a> {
    #[slot(out, name = "in")]
    pub in_: ValueId,
    #[attr(dialect = "nvvm.fp_rnd_mode", default = "<none>")]
    pub rounding: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub approx: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub ftz: Option<Attribute<'a>>,
    pub out: Type<'a>,
}
