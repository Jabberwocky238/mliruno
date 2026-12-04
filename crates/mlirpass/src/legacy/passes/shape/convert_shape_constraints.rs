use mlirformat::Error;

use crate::{Body, GreedyConfig, OpId, Run, ShapeConstraints};

/// ConvertShapeConstraints (ConvertShapeConstraints.cpp): shape constraints eager error
/// handling, applied greedily
#[crate::pass("convert-shape-constraints")]
pub struct ConvertShapeConstraints;

impl Run for ConvertShapeConstraints {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &crate::Exec<'_>) -> Result<(), Error> {
        let patterns = ShapeConstraints::patterns();
        for r in body[op].regions() {
            body.apply_greedily(r, &patterns, &GreedyConfig::default());
        }
        Ok(())
    }
}
