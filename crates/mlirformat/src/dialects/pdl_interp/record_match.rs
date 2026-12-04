#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.record_match`: Record the metadata for a successful pattern match
///
/// `pdl_interp.record_match` operations record a successful pattern match with
/// the interpreter and branch to the next part of the matcher. The metadata
/// recorded by these operations correspond to a specific `pdl.pattern`, as well
/// as what values were used during that match that should be propagated to the
/// rewriter.
///
/// Example:
///
/// ```mlir
/// pdl_interp.record_match @rewriters::myRewriter(%root : !pdl.operation) : benefit(1), loc([%root, %op1]), root("foo.op") -> ^nextDest
/// ```
#[mlir::op("pdl_interp.record_match", format = "$rewriter (`(` $inputs^ `:` type($inputs) `)`)? `:` `benefit` `(` $benefit `)` `,` (`generatedOps` `(` $generatedOps^ `)` `,`)? `loc` `(` `[` $matchedOps `]` `)` (`,` `root` `(` $rootKind^ `)`)? attr-dict `->` $dest", traits(AttrSizedOperandSegments, IsTerminator), ods("rewriter" = C::SymbolRef, "rootKind" = C::Str, "benefit" = C::Int { width: 16, sign: Sign::Signless, min: Some(0), cases: None }))]
pub struct RecordMatchOp<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[slot(matched_ops_ty, name = "matchedOps")]
    pub matched_ops: Vec<ValueId>,
    pub rewriter: Attribute<'a>,
    #[attr(name = "rootKind")]
    pub root_kind: Option<Attribute<'a>>,
    #[attr(name = "generatedOps")]
    pub generated_ops: Option<Attribute<'a>>,
    #[attr(int = "i16")]
    pub benefit: Attribute<'a>,
    #[successor]
    pub dest: BlockId,
    pub inputs_ty: Vec<Type<'a>>,
    #[dtype(is = "!pdl.operation")]
    pub matched_ops_ty: Type<'a>,
}
