use super::*;

/// 结果只在 `dest` 是张量时存在
#[mlir::op(
    "bufferization.materialize_in_destination",
    format = "$source `in` (`restrict` $restrict^)? (`writable` $writable^)? $dest attr-dict `:` functional-type(operands, results)",
    results(result)
)]
pub struct MaterializeInDestinationOp {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(dest_ty)]
    pub dest: ValueId,
    #[attr]
    pub restrict: bool,
    #[attr]
    pub writable: bool,
    pub source_ty: Type<'static>,
    pub dest_ty: Type<'static>,
    pub result: Option<Type<'static>>,
}
