use super::*;

#[mlir::op(
    "transform.replicate",
    format = "`num` `(` $pattern `)` $handles attr-dict `:` type($pattern) `,` type($handles)",
    traits(TransformOpInterface, TransformHandleTypeInterface(pattern), AllTypesMatch(handles, replicated))
)]
pub struct ReplicateOp {
    pub pattern: ValueId,
    pub handles: Vec<ValueId>,
    pub replicated: Vec<Ty>,
}
