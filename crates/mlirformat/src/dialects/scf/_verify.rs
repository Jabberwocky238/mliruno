use alloc::string::ToString;

use crate::{DialectRules, Invalid, Operation, VerifyCx};

/// The checks of MLIR's scf op verifiers that read only operand counts
pub(crate) struct Scf;

impl DialectRules for Scf {
    #[inline]
    fn namespace(&self) -> &str {
        "scf"
    }

    fn op(&self, v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), Invalid> {
        let fail = |why: alloc::string::String| Err(Invalid::DialectOp { op: op.name.to_string(), why });
        // `scf.for`: as many inits as results
        if op.name == "scf.for" && op.operands.len() >= 3 && op.operands.len() - 3 != op.results.len() {
            return fail("mismatch in number of loop-carried values and defined values".into());
        }
        // `scf.parallel`: as many results as reductions (its `scf.reduce`'s regions) and inits
        if op.name == "scf.parallel"
            && let Some(sizes) = crate::op::operand_segments(op)
            && let Some(inits) = sizes.get(3)
        {
            let results = op.results.len();
            if let (Some(ir), Some(r)) = (v.ir(), op.regions.first())
                && let Some(reduce) = ir.blocks(*r).first().and_then(|b| ir.node(*b).ops.last()).filter(|o| o.name == "scf.reduce")
                && reduce.regions.len() != results
            {
                return fail(alloc::format!("expects number of results: {results} to be the same as number of reductions: {}", reduce.regions.len()));
            }
            if *inits != results {
                return fail(alloc::format!("expects number of results: {results} to be the same as number of initial values: {inits}"));
            }
        }
        // `scf.parallel`'s `ParallelOp::verify`: one step or more
        if op.name == "scf.parallel"
            && let Some(sizes) = crate::op::operand_segments(op)
            && sizes.get(2) == Some(&0)
        {
            return Err(Invalid::DialectOp { op: op.name.to_string(), why: "needs at least one tuple element for lowerBound, upperBound and step".into() });
        }
        Ok(())
    }
}
