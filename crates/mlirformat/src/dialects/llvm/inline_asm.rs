use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.inline_asm",
    format = "(`has_side_effects` $has_side_effects^)? (`is_align_stack` $is_align_stack^)? (`tail_call_kind` `=` $tail_call_kind^)? (`asm_dialect` `=` $asm_dialect^)? (`operand_attrs` `=` $operand_attrs^)? attr-dict $asm_string `,` $constraints $operands `:` functional-type($operands, $res)",
    traits(ReadsAny(has_side_effects), WritesAny(has_side_effects), StrAttr(asm_string), StrAttr(constraints), ArrayAttr(operand_attrs))
)]
pub struct InlineAsmOp {
    pub operands: Vec<ValueId>,
    pub asm_string: Attr,
    pub constraints: Attr,
    pub has_side_effects: bool,
    pub is_align_stack: bool,
    #[attr(dialect = "llvm.tailcallkind", default = "<none>")]
    pub tail_call_kind: Option<Attr>,
    pub asm_dialect: Option<AsmDialect>,
    pub operand_attrs: Option<Attr>,
    pub res: Vec<Ty>,
}
