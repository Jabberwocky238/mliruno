use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "memref.prefetch"
)]
pub struct PrefetchOp {
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[attr(name = "isWrite")]
    pub is_write: Attribute<'static>,
    #[attr(name = "localityHint", int = "i32")]
    pub locality_hint: Attribute<'static>,
    #[attr(name = "isDataCache")]
    pub is_data_cache: Attribute<'static>,
    pub memref_ty: Type<'static>,
    #[dtype(is = index)]
    pub indices_ty: Type<'static>,
}
