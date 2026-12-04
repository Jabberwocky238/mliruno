use alloc::format;
use alloc::string::{String, ToString};

use crate::{Attribute, Invalid, VerifyCx};

/// The checks of MLIR's irdl op verifiers that compare their operands with their names
pub(crate) struct Irdl;

impl Irdl {
    /// The elements of an array attribute, or of `#irdl<variadicity_array[..]>`
    pub(super) fn count(a: Option<&Attribute<'_>>) -> usize {
        match a {
            None => 0,
            Some(Attribute::Array(xs)) => xs.len(),
            Some(a) => {
                let text = a.to_string();
                let inner = text.split_once('[').and_then(|(_, r)| r.rsplit_once(']')).map_or("", |(i, _)| i);
                inner.split(',').filter(|x| !x.trim().is_empty()).count()
            }
        }
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn why(_v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        let n = op.operands.len();
        let names = || Self::count(crate::op::prop(op, "names"));
        let kind = match &*op.name {
            "irdl.operands" => "operand",
            "irdl.results" => "result",
            "irdl.parameters" => "parameter",
            "irdl.regions" => "region",
            "irdl.attributes" => {
                let k = Self::count(crate::op::prop(op, "attributeValueNames"));
                if k != n {
                    return Err(format!("the number of attribute names and their constraints must be the same but got {k} and {n} respectively"));
                }
                return Ok(());
            }
            _ => return Ok(()),
        };
        if matches!(kind, "operand" | "result") {
            let k = Self::count(crate::op::prop(op, "variadicity"));
            if k != n {
                return Err(format!("the number of {kind}s and their variadicities must be the same, but got {n} and {k} respectively"));
            }
        }
        let k = names();
        if k != n {
            return Err(format!("the number of {kind}s and their names must be the same, but got {n} and {k} respectively"));
        }
        Ok(())
    }
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl DialectRules for Irdl {
    #[inline]
    fn namespace(&self) -> &str {
        "irdl"
    }

    fn op(&self, v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::why(v, op).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }
}
