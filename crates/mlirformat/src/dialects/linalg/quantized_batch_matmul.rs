use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "linalg.quantized_batch_matmul",
    results(result_tensors)
)]
pub struct QuantizedBatchMatmul {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[slot(outputs_ty)]
    pub outputs: Vec<ValueId>,
    pub region: RegionId,
    pub inputs_ty: Vec<Type<'static>>,
    pub outputs_ty: Vec<Type<'static>>,
    pub result_tensors: Vec<Type<'static>>,
}
