use super::*;

#[mlir::op(
    "rocdl.ds.atomic.barrier.arrive.rtn.b64",
    format = "$barrierPtr `,` $val attr-dict `:` qualified(type($barrierPtr)) `,` type($val) `->` type($res)"
)]
pub struct DsAtomicBarrierArriveRtnOp {
    #[name = "barrierPtr"]
    pub barrier_ptr: ValueId,
    pub val: ValueId,
    pub alias_scopes: Option<Attribute<'static>>,
    pub noalias_scopes: Option<Attribute<'static>>,
    pub tbaa: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
