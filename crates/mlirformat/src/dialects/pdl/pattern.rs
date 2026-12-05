#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl.pattern`: Define a rewrite pattern
///
/// `pdl.pattern` operations provide a transformable representation for a
/// `RewritePattern`. The attributes on this operation correspond to the various
/// metadata on a `RewritePattern`, such as the benefit. The match section of
/// the pattern is specified within the region body, with the rewrite provided
/// by a terminating `pdl.rewrite`.
///
/// Example:
///
/// ```mlir
/// // Provide a pattern matching "foo.op" that replaces the root with its
/// // operand.
/// pdl.pattern : benefit(1) {
///   %resultType = pdl.type
///   %inputOperand = pdl.operand
///   %root = pdl.operation "foo.op"(%inputOperand) -> (%resultType)
///   pdl.rewrite %root {
///     pdl.replace %root with (%inputOperand)
///   }
/// }
/// ```
#[mlir::op(
    "pdl.pattern",
    default_dialect = "pdl",
    format = "($sym_name^)? `:` `benefit` `(` $benefit `)` attr-dict-with-keyword $bodyRegion",
    traits(
        IsIsolatedFromAbove,
        SingleBlock
    ),
    ods(
        "benefit" = C::Int {
            width: 16,
            sign: Sign::Signless,
            min: Some(0),
            cases: None
        },
        "sym_name" = C::Str
    )
)]
pub struct PatternOp<'a> {
    #[attr(int = "i16")]
    pub benefit: Attribute<'a>,
    #[attr(symbol)]
    pub sym_name: Option<Attribute<'a>>,
    #[region(name = "bodyRegion")]
    pub body_region: RegionId,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept pattern_accept_0 {
            input: r#"module @simple {

  pdl.pattern : benefit(1) {
    %root = operation "foo.op"
    rewrite %root with "rewriter"
  }
}
"#,
            custom: r#"module @simple {
  pdl.pattern : benefit(1) {
    %0 = operation "foo.op" 
    rewrite %0 with "rewriter"
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "simple"}> ({
  "pdl.pattern"() <{benefit = 1 : i16}> ({
    %0 = "pdl.operation"() <{attributeValueNames = [], opName = "foo.op", operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> !pdl.operation
    "pdl.rewrite"(%0) <{name = "rewriter", operandSegmentSizes = array<i32: 1, 0>}> ({
    }) : (!pdl.operation) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept pattern_accept_1 {
            input: r#"module @erase {
  pdl.pattern : benefit(1) {
    %root = operation "foo.op"
    rewrite %root {
      erase %root
    }
  }
}
"#,
            custom: r#"module @erase {
  pdl.pattern : benefit(1) {
    %0 = operation "foo.op" 
    rewrite %0 {
      erase %0
    }
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "erase"}> ({
  "pdl.pattern"() <{benefit = 1 : i16}> ({
    %0 = "pdl.operation"() <{attributeValueNames = [], opName = "foo.op", operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> !pdl.operation
    "pdl.rewrite"(%0) <{operandSegmentSizes = array<i32: 1, 0>}> ({
      "pdl.erase"(%0) : (!pdl.operation) -> ()
    }) : (!pdl.operation) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept pattern_accept_2 {
            input: r#"module @named_pattern {
  pdl.pattern @my_pattern : benefit(1) {
    %root = operation "foo.op"
    rewrite %root with "rewriter"
  }
}
"#,
            custom: r#"module @named_pattern {
  pdl.pattern @my_pattern : benefit(1) {
    %0 = operation "foo.op" 
    rewrite %0 with "rewriter"
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "named_pattern"}> ({
  "pdl.pattern"() <{benefit = 1 : i16, sym_name = "my_pattern"}> ({
    %0 = "pdl.operation"() <{attributeValueNames = [], opName = "foo.op", operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> !pdl.operation
    "pdl.rewrite"(%0) <{name = "rewriter", operandSegmentSizes = array<i32: 1, 0>}> ({
    }) : (!pdl.operation) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::SymbolOpInterface<'a> for PatternOp<'a> {
    /// Its name may be left out
    fn is_optional_symbol<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId) -> bool {
        true
    }
}
