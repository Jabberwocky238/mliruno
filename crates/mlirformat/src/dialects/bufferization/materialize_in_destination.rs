use super::*;

/// 结果只在 `dest` 是张量时存在
#[mlir::op(
    "bufferization.materialize_in_destination",
    format = "$source `in` (`restrict` $restrict^)? (`writable` $writable^)? $dest attr-dict `:` functional-type(operands, results)",
    traits(Writes(dest))
)]
pub struct MaterializeInDestinationOp {
    pub source: ValueId,
    pub dest: ValueId,
    pub restrict: bool,
    pub writable: bool,
    pub result: Option<Type<'static>>,
}
