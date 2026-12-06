use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "vector.transfer_write",
    results(result),
    traits(AttrSizedOperandSegments, ConditionallySpeculatable)
)]
pub struct TransferWriteOp {
    #[slot(value_to_store_ty, name = "valueToStore")]
    pub value_to_store: ValueId,
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[slot(mask_ty)]
    pub mask: Vec<ValueId>,
    pub permutation_map: Attribute<'static>,
    pub in_bounds: Attribute<'static>,
    pub value_to_store_ty: Type<'static>,
    pub base_ty: Type<'static>,
    #[dtype(is = index)]
    pub indices_ty: Type<'static>,
    pub mask_ty: Vec<Type<'static>>,
    pub result: Vec<Type<'static>>,
}
