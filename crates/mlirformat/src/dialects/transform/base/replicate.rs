use super::*;

#[mlir::op(
    "transform.replicate",
    format = "`num` `(` $pattern `)` $handles attr-dict `:` type($pattern) `,` type($handles)",
    results(replicated)
)]
pub struct ReplicateOp {
    #[slot(pattern_ty)]
    pub pattern: ValueId,
    #[slot(handles_ty)]
    pub handles: Vec<ValueId>,
    pub pattern_ty: Type<'static>,
    pub handles_ty: Vec<Type<'static>>,
    #[dtype(eq = handles_ty)]
    pub replicated: Vec<Type<'static>>,
}
