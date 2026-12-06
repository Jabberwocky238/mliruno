use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "vector.transfer_read",
    results(vector),
    traits(AttrSizedOperandSegments, ConditionallySpeculatable)
)]
pub struct TransferReadOp {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[slot(padding_ty)]
    pub padding: ValueId,
    #[slot(mask_ty)]
    pub mask: Vec<ValueId>,
    pub permutation_map: Attribute<'static>,
    pub in_bounds: Attribute<'static>,
    pub base_ty: Type<'static>,
    #[dtype(is = index)]
    pub indices_ty: Type<'static>,
    pub padding_ty: Type<'static>,
    pub mask_ty: Vec<Type<'static>>,
    pub vector: Type<'static>,
}
