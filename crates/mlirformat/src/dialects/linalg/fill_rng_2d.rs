use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "linalg.fill_rng_2d",
)]
pub struct FillRng2d {
    pub inputs: Vec<ValueId>,
    pub outputs: Vec<ValueId>,
    pub region: RegionId,
    pub result_tensors: Vec<Type<'static>>,
}
