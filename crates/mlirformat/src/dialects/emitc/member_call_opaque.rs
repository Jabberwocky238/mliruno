use super::*;

/// Opaque member call operation
#[mlir::op(
    "emitc.member_call_opaque",
    format = "$receiver $callee `(` $arg_operands `)` prop-dict attr-dict `:` type($receiver) `,` functional-type($arg_operands, results)"
)]
pub struct MemberCallOpaqueOp {
    pub receiver: ValueId,
    pub callee: String,
    pub args: Option<Attribute<'static>>,
    pub template_args: Option<Attribute<'static>>,
    pub arg_operands: Vec<ValueId>,
    pub result: Vec<Type<'static>>,
}
