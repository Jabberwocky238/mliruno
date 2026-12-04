use alloc::string::ToString;

use crate::{DialectRules, Invalid, Operation, Verifier};

/// The checks of MLIR's scf op verifiers that read only operand counts
pub(crate) struct Scf;

impl DialectRules for Scf {
    #[inline]
    fn namespace(&self) -> &str {
        "scf"
    }

    fn op(&self, _v: &Verifier<'_>, op: &Operation<'_>) -> Result<(), Invalid> {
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
