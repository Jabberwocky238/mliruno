use crate::{pass, Body, GreedyConfig, OpId, PatternSet, Quiet, Rewriter, VectorToGpu};

/// ConvertVectorToGPUPass (VectorToGPU.cpp)
#[pass("convert-vector-to-gpu")]
pub struct ConvertVectorToGpu {
    #[opt("use-nvgpu")]
    use_nvgpu: bool,
}

impl crate::Run for ConvertVectorToGpu {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &crate::Exec<'_>) -> Result<(), mlirformat::Error> {
        let mut set = PatternSet::default();
        VectorToGpu::prepare(&mut set, self.use_nvgpu);
        for r in body[op].regions() {
            body.apply_greedily(r, &set, &GreedyConfig::default());
        }
        let mut quiet = Quiet;
        let mut rw = Rewriter::new(body, &mut quiet);
        if self.use_nvgpu {
            crate::convert_vector_to_mma_sync(&mut rw, op).map_err(mlirformat::Error)?;
            return Ok(());
        }
        crate::convert_vector_to_mma(&mut rw, op);
        Ok(())
    }
}
