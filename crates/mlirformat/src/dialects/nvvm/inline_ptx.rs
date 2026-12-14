use super::*;

/// Inline PTX Op
#[mlir::op(
    "nvvm.inline_ptx",
    format = "$ptxCode ( `ro` `(` $readOnlyArgs^ `:` type($readOnlyArgs) `)` )? ( `rw` `(` $readWriteArgs^ `:` type($readWriteArgs) `)` )? (`,` `predicate` `=` $predicate^)? attr-dict ( `->` type($writeOnlyArgs)^ )?",
    traits(I1(predicate), AttrSizedOperandSegments)
)]
pub struct InlinePtxOp {
    #[name = "readOnlyArgs"]
    pub read_only_args: Vec<ValueId>,
    #[name = "readWriteArgs"]
    pub read_write_args: Vec<ValueId>,
    #[name = "ptxCode"]
    pub ptx_code: String,
    #[dtype(is = i1)]
    pub predicate: Option<ValueId>,
    #[name = "writeOnlyArgs"]
    pub write_only_args: Vec<Type<'static>>,
}
