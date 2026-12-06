use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "linalg.pooling_nhwc_max_unsigned",
    results(result_tensors)
)]
pub struct PoolingNhwcMaxUnsigned {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[slot(outputs_ty)]
    pub outputs: Vec<ValueId>,
    #[attr(name = "strides")]
    pub strides: Option<Attribute<'static>>,
    #[attr(name = "dilations")]
    pub dilations: Option<Attribute<'static>>,
    pub region: RegionId,
    pub inputs_ty: Vec<Type<'static>>,
    pub outputs_ty: Vec<Type<'static>>,
    pub result_tensors: Vec<Type<'static>>,
}
