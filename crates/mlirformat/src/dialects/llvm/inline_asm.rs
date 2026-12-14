use super::*;

#[mlir::op(
    "llvm.inline_asm",
    format = "(`has_side_effects` $has_side_effects^)? (`is_align_stack` $is_align_stack^)? (`tail_call_kind` `=` $tail_call_kind^)? (`asm_dialect` `=` $asm_dialect^)? (`operand_attrs` `=` $operand_attrs^)? attr-dict $asm_string `,` $constraints $operands `:` functional-type($operands, $res)",
    traits(ReadsAny(has_side_effects), WritesAny(has_side_effects), StrAttr(asm_string), StrAttr(constraints), ArrayAttr(operand_attrs))
)]
pub struct InlineAsmOp {
    pub operands: Vec<ValueId>,
    pub asm_string: Attribute<'static>,
    pub constraints: Attribute<'static>,
    pub has_side_effects: bool,
    pub is_align_stack: bool,
    #[attr(dialect = "llvm.tailcallkind", default = "<none>")]
    pub tail_call_kind: Option<Attribute<'static>>,
    pub asm_dialect: Option<AsmDialect>,
    pub operand_attrs: Option<Attribute<'static>>,
    pub res: Vec<Type<'static>>,
}
