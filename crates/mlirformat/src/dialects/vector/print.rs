use super::*;

#[mlir::op(
    "vector.print",
    format = "($source^ `:` type($source))? oilist(`str` $stringLiteral | `punctuation` $punctuation) attr-dict",
    traits(WritesAny, PrintString(source, punctuation, string_literal))
)]
pub struct PrintOp {
    pub source: Vec<ValueId>,
    #[attr(dialect = "vector.punctuation", default = "<newline>")]
    pub punctuation: Option<Attribute<'static>>,
    #[name = "stringLiteral"]
    pub string_literal: Option<Attribute<'static>>,
}
