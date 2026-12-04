use alloc::format;
use alloc::string::{String, ToString};

use crate::{Invalid, VerifyCx};

/// The checks of `ml_program.output` / `ml_program.return` against their function
pub(crate) struct MlProgram;

impl MlProgram {
    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn why(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        if !matches!(&*op.name, "ml_program.output" | "ml_program.return") {
            return Ok(());
        }
        let Some(f) = v.parents().last() else { return Ok(()) };
        let Some(crate::Attribute::Type(crate::Type::Function(ft))) = crate::op::prop(f, "function_type") else { return Ok(()) };
        if ft.results.len() != op.operands.len() {
            let name = match crate::op::prop(f, "sym_name") {
                Some(crate::Attribute::Str { lit, .. }) => String::from(lit.trim_matches('"')),
                _ => String::new(),
            };
            return Err(format!("has {} operands, but enclosing function (@{name}) outputs {}", op.operands.len(), ft.results.len()));
        }
        Ok(())
    }
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl DialectRules for MlProgram {
    #[inline]
    fn namespace(&self) -> &str {
        "ml_program"
    }

    fn op(&self, v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::why(v, op).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }
}
