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
#[mlir::op("pdl.pattern", format = "($sym_name^)? `:` `benefit` `(` $benefit `)` attr-dict-with-keyword $bodyRegion", traits(IsIsolatedFromAbove, SingleBlock), ods("benefit" = C::Int { width: 16, sign: Sign::Signless, min: Some(0), cases: None }, "sym_name" = C::Str))]
pub struct PatternOp<'a> {
    #[attr(int = "i16")]
    pub benefit: Attribute<'a>,
    #[attr(symbol)]
    pub sym_name: Option<Attribute<'a>>,
    #[region(name = "bodyRegion")]
    pub body_region: RegionId,
}
