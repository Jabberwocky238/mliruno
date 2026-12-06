use super::*;

#[mlir::op(
    "gpu.barrier",
    format = "oilist(`named` `(` $named_barrier `:` type($named_barrier) `)` | `memfence` $address_spaces | `scope` $scope) attr-dict"
)]
pub struct BarrierOp {
    #[slot(named_barrier_ty)]
    pub named_barrier: Vec<ValueId>,
    pub address_spaces: Option<Attribute<'static>>,
    #[attr(dialect = "gpu.barrier_scope", default = "<workgroup>")]
    pub scope: Option<Attribute<'static>>,
    pub named_barrier_ty: Vec<Type<'static>>,
}
