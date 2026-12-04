#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// The InlineAsmOp mirrors the underlying LLVM semantics with a notable
/// exception: the embedded `asm_string` is not allowed to define or reference
/// any symbol or any global variable: only the operands of the op may be read,
/// written, or referenced.
/// Attempting to define or reference any symbol or any global behavior is
/// considered undefined behavior at this time.
/// If `tail_call_kind` is used, the operation behaves like the specified
/// tail call kind. The `musttail` kind it's not available for this operation,
/// since it isn't supported by LLVM's inline asm.
#[mlir::op("llvm.inline_asm", format = "(`has_side_effects` $has_side_effects^)? (`is_align_stack` $is_align_stack^)? (`tail_call_kind` `=` $tail_call_kind^)? (`asm_dialect` `=` $asm_dialect^)? (`operand_attrs` `=` $operand_attrs^)? attr-dict $asm_string `,` $constraints $operands `:` functional-type($operands, $res)", results(res), effects(custom), ods("asm_string" = C::Str, "constraints" = C::Str, "has_side_effects" = C::Unit, "is_align_stack" = C::Unit, "asm_dialect" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: Some(&[0, 1]) }))]
pub struct InlineAsmOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub asm_string: Attribute<'a>,
    pub constraints: Attribute<'a>,
    pub has_side_effects: bool,
    pub is_align_stack: bool,
    #[attr(dialect = "llvm.tailcallkind", default = "<none>")]
    pub tail_call_kind: Option<Attribute<'a>>,
    #[attr(int = "i64")]
    pub asm_dialect: Option<AsmDialect>,
    pub operand_attrs: Option<Attribute<'a>>,
    pub operands_ty: Vec<Type<'a>>,
    pub res: Vec<Type<'a>>,
}
