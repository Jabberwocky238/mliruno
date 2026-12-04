use super::*;

#[mlir::op("index.casts", format = "$input attr-dict `:` type($input) `to` type($output)", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct CastSOp<'a> {
    #[slot(in_ty)]
    pub input: ValueId,
    pub in_ty: Type<'a>,
    pub output: Type<'a>,
}
