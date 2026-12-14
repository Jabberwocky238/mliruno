use super::*;

#[mlir::op(
    "transform.apply_patterns.vector.transfer_to_scf",
    format = "oilist ( `max_transfer_rank` `=` $max_transfer_rank | `full_unroll` `=` $full_unroll ) attr-dict",
    traits(I64Attr(max_transfer_rank), BoolAttr(full_unroll))
)]
pub struct ApplyTransferToScfPatternsOp {
    #[attr(int = "i64", default = "1")]
    pub max_transfer_rank: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub full_unroll: Option<Attribute<'static>>,
}
