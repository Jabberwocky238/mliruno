#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl.types`: Define a range of type handles within a pattern
///
/// `pdl.types` operations capture result type constraints of `Value`s, and
/// `Operation`s. Instances of this operation define results types of a given
/// entity. A `pdl.types` may partially constrain the results by specifying
/// an array of `Type`s.
///
/// Example:
///
/// ```mlir
/// // Define a range of types:
/// %types = pdl.types
///
/// // Define a range of types with a range of constant values:
/// %types = pdl.types : [i32, i64, i32]
/// ```
#[mlir::op("pdl.types", format = "attr-dict (`:` $constantTypes^)?", results(result), ods("constantTypes" = C::TypeArray))]
pub struct TypesOp<'a> {
    #[attr(name = "constantTypes")]
    pub constant_types: Option<Attribute<'a>>,
    #[dtype(is = "!pdl.range<type>", strip = "pdl.range")]
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept types_doc {
            input: r#"%types = pdl.types : [i32, i64, i32]
"#,
            custom: r#"module {
  %0 = pdl.types : [i32, i64, i32]
}

"#,
            generic: r#""builtin.module"() ({
  %0 = "pdl.types"() <{constantTypes = [i32, i64, i32]}> : () -> !pdl.range<type>
}) : () -> ()

"#,
        }
    }
}
