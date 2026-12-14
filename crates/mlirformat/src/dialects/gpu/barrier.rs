use super::*;

#[mlir::op(
    "gpu.barrier",
    format = "oilist(`named` `(` $named_barrier `:` type($named_barrier) `)` | `memfence` $address_spaces | `scope` $scope) attr-dict",
    traits(AnyTypeOf<GPU_NamedBarrier>(named_barrier), NamedBarrierScope(named_barrier, scope))
)]
pub struct BarrierOp {
    pub named_barrier: Vec<ValueId>,
    pub address_spaces: Option<Attribute<'static>>,
    #[attr(dialect = "gpu.barrier_scope", default = "<workgroup>")]
    pub scope: Option<Attribute<'static>>,
}
