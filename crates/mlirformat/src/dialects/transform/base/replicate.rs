use super::*;

#[mlir::op(
    "transform.replicate",
    format = "`num` `(` $pattern `)` $handles attr-dict `:` type($pattern) `,` type($handles)",
    traits(TransformOpInterface, TransformHandleTypeInterface(pattern))
)]
pub struct ReplicateOp {
    pub pattern: ValueId,
    pub handles: Vec<ValueId>,
    #[dtype(eq = handles)]
    pub replicated: Vec<Type<'static>>,
}
