#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.sqrt`: Take the square root of a value
///
/// Compute sqrt(src) and store the result in res.
///
/// For more information, see PTX ISA:
/// [sqrt](https://docs.nvidia.com/cuda/parallel-thread-execution/#floating-point-instructions-sqrt)
#[mlir::op("nvvm.sqrt", format = "$src attr-dict `:` type($src)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct SqrtOp<'a> {
    #[slot(res)]
    pub src: ValueId,
    #[attr(dialect = "nvvm.fp_rnd_mode")]
    pub rnd: Attribute<'a>,
    #[attr(default = "false")]
    pub ftz: Option<Attribute<'a>>,
    pub res: Type<'a>,
}
