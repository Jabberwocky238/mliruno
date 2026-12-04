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
#[mlir::op(
    "vector.print",
    format = "($source^ `:` type($source))? oilist(`str` $stringLiteral | `punctuation` $punctuation) attr-dict",
    effects(write(op)),
    ods("punctuation" = C::DialectCases(
        "vector.punctuation",
        Pick::OneOf(&[
            "no_punctuation",
            "newline",
            "comma",
            "open",
            "close"
        ])
    )),
    types("source" = Tp::Or(&[
        Tp::And(&[
            Tp::Vector,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        Tp::Int(
            None,
            None
        ),
        Tp::Index,
        Tp::AnyFloat
    ]))
)]
pub struct PrintOp<'a> {
    #[slot(source_ty)]
    pub source: Vec<ValueId>,
    #[attr(dialect = "vector.punctuation", default = "<newline>")]
    pub punctuation: Option<Attribute<'a>>,
    #[attr(name = "stringLiteral")]
    pub string_literal: Option<Attribute<'a>>,
    pub source_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept print_accept_0 {
            input: r#"func.func @print_string() {
  vector.print str "Hello, World!"
  return
}
"#,
            custom: r#"module {
  func.func @print_string() {
    vector.print str "Hello, World!"
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "print_string"}> ({
    "vector.print"() <{punctuation = #vector.punctuation<newline>, stringLiteral = "Hello, World!"}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept print_accept_1 {
            input: r#"func.func @print_scalar_i1(%arg0: i1) {
  vector.print %arg0 : i1
  return
}
"#,
            custom: r#"module {
  func.func @print_scalar_i1(%arg0: i1) {
    vector.print %arg0 : i1
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> (), sym_name = "print_scalar_i1"}> ({
  ^bb0(%arg0: i1):
    "vector.print"(%arg0) <{punctuation = #vector.punctuation<newline>}> : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept print_accept_2 {
            input: r#"func.func @print_scalar_i4(%arg0: i4) {
  vector.print %arg0 : i4
  return
}
"#,
            custom: r#"module {
  func.func @print_scalar_i4(%arg0: i4) {
    vector.print %arg0 : i4
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i4) -> (), sym_name = "print_scalar_i4"}> ({
  ^bb0(%arg0: i4):
    "vector.print"(%arg0) <{punctuation = #vector.punctuation<newline>}> : (i4) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
