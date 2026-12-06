use super::*;

#[mlir::op(
    "vector.print",
    format = "($source^ `:` type($source))? oilist(`str` $stringLiteral | `punctuation` $punctuation) attr-dict"
)]
pub struct PrintOp {
    pub source: Vec<ValueId>,
    #[attr(dialect = "vector.punctuation", default = "<newline>")]
    pub punctuation: Option<Attribute<'static>>,
    #[name = "stringLiteral"]
    #[attr]
    pub string_literal: Option<Attribute<'static>>,
}
