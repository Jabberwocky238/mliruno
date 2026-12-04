use alloc::format;
use alloc::string::{String, ToString};

use crate::{Invalid, VerifyCx};

/// The `PredOpTrait`s of `arm_neon.2d.sdot` on its operands' shapes
pub(crate) struct ArmNeon;

impl ArmNeon {
    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn why(_v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        if op.name != "arm_neon.2d.sdot" || op.ty.inputs.len() != op.operands.len() {
            return Ok(());
        }
        let shape = |i: usize| match op.ty.inputs.get(i) {
            Some(crate::Type::Shaped(s)) => s.shape.clone(),
            _ => None,
        };
        let (Some(a), Some(b)) = (shape(0), shape(1)) else { return Ok(()) };
        let size = |d: &crate::Dim| match d {
            crate::Dim::Static(k) | crate::Dim::Scalable(k) => Some(*k),
            crate::Dim::Dynamic => None,
        };
        let why = if a.len() != 1 {
            "operand `a` should be 1-dimensional"
        } else if b.len() != 2 {
            "operand `b` should be 2-dimensional"
        } else if size(&b[1]) != Some(4) {
            "operand `b` should have 4 columns"
        } else if size(&b[0]) != size(&a[0]) {
            "operand `b` should have as many rows as the size of operand `a`"
        } else {
            return Ok(());
        };
        Err(format!("failed to verify that {why}"))
    }
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl DialectRules for ArmNeon {
    #[inline]
    fn namespace(&self) -> &str {
        "arm_neon"
    }

    fn op(&self, v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::why(v, op).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }
}
