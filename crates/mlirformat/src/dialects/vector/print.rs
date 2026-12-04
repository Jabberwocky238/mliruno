#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.print`: print operation (for testing and debugging)
///
/// Prints the source vector (or scalar) to stdout in a human-readable format
/// (for testing and debugging). No return value.
///
/// Example:
///
/// ```mlir
/// %v = arith.constant dense<0.0> : vector<4xf32>
/// vector.print %v : vector<4xf32>
/// ```
///
/// When lowered to LLVM, the vector print is decomposed into elementary
/// printing method calls that at runtime will yield:
///
/// ```text
/// ( 0.0, 0.0, 0.0, 0.0 )
/// ```
///
/// This is printed to stdout via a small runtime support library, which only
/// needs to provide a few printing methods (single value for all data
/// types, opening/closing bracket, comma, newline).
///
/// By default `vector.print` adds a newline after the vector, but this can be
/// controlled by the `punctuation` attribute. For example, to print a comma
/// after instead do:
///
/// ```mlir
/// vector.print %v : vector<4xf32> punctuation <comma>
/// ```
///
/// Note that it is possible to use the punctuation attribute alone. The
/// following will print a single newline:
///
/// ```mlir
/// vector.print punctuation <newline>
/// ```
///
/// Additionally, to aid with debugging and testing `vector.print` can also
/// print constant strings:
///
/// ```mlir
/// vector.print str "Hello, World!"
/// ```
#[mlir::op("vector.print", format = "($source^ `:` type($source))? oilist( `str` $stringLiteral | `punctuation` $punctuation) attr-dict", effects(write(op)), ods("punctuation" = C::DialectCases("vector.punctuation", Pick::OneOf(&["no_punctuation", "newline", "comma", "open", "close"]))))]
pub struct PrintOp<'a> {
    #[slot(source_ty)]
    pub source: Vec<ValueId>,
    #[attr(dialect = "vector.punctuation", default = "<newline>")]
    pub punctuation: Option<Attribute<'a>>,
    #[attr(name = "stringLiteral")]
    pub string_literal: Option<Attribute<'a>>,
    pub source_ty: Vec<Type<'a>>,
}
