use super::*;

use mlircontext::Attr;

#[mlir::op(
    "sparse_tensor.foreach",
    format = "`in` $tensor (`init` `(` $initArgs^ `)`)? attr-dict `:` type($tensor) (`,` type($initArgs)^)? (`->` type($results)^)? `do` $region",
    traits(AnyRankedTensor(tensor), AnyType(init_args, results)),
    verify(Foreach(tensor, init_args, order, region, results))
)]
pub struct ForeachOp {
    pub tensor: ValueId,
    #[name = "initArgs"]
    pub init_args: Vec<ValueId>,
    pub order: Option<Attr>,
    pub region: RegionId,
    pub results: Vec<Ty>,
}
