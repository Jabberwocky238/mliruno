#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.forall`: forall quantifier
///
/// This operation represents the forall quantifier as described in the
/// [SMT-LIB 2.7 standard](https://smt-lib.org/papers/smt-lib-reference-v2.7-r2025-02-05.pdf).
/// It is part of the language itself rather than a theory or logic.
///
/// The operation specifies the name prefixes (as an optional attribute) and
/// types (as the types of the block arguments of the regions) of bound
/// variables that may be used in the 'body' of the operation. If a 'patterns'
/// region is specified, the block arguments must match the ones of the 'body'
/// region and (other than there) must be used at least once in the 'patterns'
/// region. It may also not contain any operations that bind variables, such as
/// quantifiers. While the 'body' region must always yield exactly one
/// `!smt.bool`-typed value, the 'patterns' region can yield an arbitrary number
/// (but at least one) of SMT values.
///
/// The bound variables can be any SMT type except of functions, since SMT only
/// supports first-order logic.
///
/// The 'no_patterns' attribute is only allowed when no 'patterns' region is
/// specified and forbids the solver to generate and use patterns for this
/// quantifier.
///
/// The 'weight' attribute indicates the importance of this quantifier being
/// instantiated compared to other quantifiers that may be present. The default
/// value is zero.
///
/// Both the 'no_patterns' and 'weight' attributes are annotations to the
/// quantifiers body term. Annotations and attributes are described in the
/// standard in sections 3.4, and 3.6 (specifically 3.6.5). SMT-LIB allows
/// adding custom attributes to provide solvers with additional metadata, e.g.,
/// hints such as above mentioned attributes. They are not part of the standard
/// themselves, but supported by common SMT solvers (e.g., Z3).
#[mlir::op("smt.forall", format = "($boundVarNames^)? (`no_pattern` $noPattern^)? (`weight` $weight^)? attr-dict-with-keyword $body (`patterns` $patterns^)?", results(result), traits(ConditionallySpeculatable, HasRecursiveMemoryEffects, RecursivelySpeculatableImplTrait, SingleBlock, SingleBlockImplicitTerminator = YieldOp), ods("weight" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "noPattern" = C::Unit))]
pub struct ForallOp<'a> {
    #[attr(int = "i32", default = "0")]
    pub weight: Option<Attribute<'a>>,
    #[attr(name = "noPattern")]
    pub no_pattern: bool,
    #[attr(name = "boundVarNames")]
    pub bound_var_names: Option<Attribute<'a>>,
    pub body: RegionId,
    pub patterns: Vec<RegionId>,
    #[dtype(is = "!smt.bool")]
    pub result: Type<'a>,
}
