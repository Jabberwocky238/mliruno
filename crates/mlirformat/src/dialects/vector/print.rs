use super::*;

use mlircontext::Attr;

#[mlir::op(
    "vector.print",
    format = "($source^ `:` type($source))? oilist(`str` $stringLiteral | `punctuation` $punctuation) attr-dict",
    traits(WritesAny, PrintString(source, punctuation, string_literal))
)]
pub struct PrintOp {
    pub source: Vec<ValueId>,
    #[attr(default = "newline")]
    pub punctuation: Option<PrintPunctuation>,
    #[name = "stringLiteral"]
    pub string_literal: Option<Attr>,
}
