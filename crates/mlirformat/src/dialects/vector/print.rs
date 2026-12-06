use super::*;

#[mlir::op(
    "vector.print",
    format = "($source^ `:` type($source))? oilist(`str` $stringLiteral | `punctuation` $punctuation) attr-dict"
)]
pub struct PrintOp {
    #[slot(source_ty)]
    pub source: Vec<ValueId>,
    #[attr(dialect = "vector.punctuation", default = "<newline>")]
    pub punctuation: Option<Attribute<'static>>,
    #[attr(name = "stringLiteral")]
    pub string_literal: Option<Attribute<'static>>,
    pub source_ty: Vec<Type<'static>>,
}
