use alloc::string::{String, ToString};

use crate::{Invalid, VerifyCx};

/// The checks of arm_sme's `PredOpTrait`s that read optional operands and element widths
pub(crate) struct ArmSme;

impl ArmSme {
    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn why(op: &Operation<'_>) -> Result<(), String> {
        let name = op.name.strip_prefix("arm_sme.").unwrap_or("");
        // `outerproduct`, `*_2way`, `*_4way`: lhs, rhs, lhsMask, rhsMask, acc
        let ways = match name {
            "outerproduct" => None,
            n if n.ends_with("_2way") => Some(2),
            n if n.ends_with("_4way") => Some(4),
            _ => return Ok(()),
        };
        if let Some(sizes) = crate::op::operand_segments(op) {
            if sizes.len() == 5 && (sizes[2] == 0) != (sizes[3] == 0) {
                return Err("failed to verify that both `lhsMask` and `rhsMask` should be provided or neither".to_string());
            }
        }
        if let Some(n) = ways {
            let width = |t: Option<&crate::Type<'_>>| t.and_then(|t| t.element_type().bit_width());
            if let (Some(tile), Some(lhs)) = (width(op.ty.results.first()), width(op.ty.inputs.first())) {
                if tile != lhs * n {
                    return Err(alloc::format!("failed to verify that tile element size equals input element size * {n}"));
                }
            }
        }
        Ok(())
    }
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl DialectRules for ArmSme {
    #[inline]
    fn namespace(&self) -> &str {
        "arm_sme"
    }

    fn op(&self, _: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::why(op).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }
}
