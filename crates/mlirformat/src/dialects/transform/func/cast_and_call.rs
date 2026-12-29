use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.func.cast_and_call",
    format = "($function_name^)? ($function^)? ( `(` $inputs^ `)` )? ( `->` $outputs^ )? (`after` $insert_after^):(`before`)? $insertion_point ($conversions^)? attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, HasOnlyGraphRegion, NoTerminator, SingleBlock, SymbolRefAttr(function_name))
)]
pub struct CastAndCallOp {
    pub insertion_point: ValueId,
    pub insert_after: bool,
    pub inputs: Option<ValueId>,
    pub outputs: Option<ValueId>,
    pub function_name: Option<Attr>,
    pub function: Option<ValueId>,
    pub conversions: RegionId,
    pub result: Ty,
}
