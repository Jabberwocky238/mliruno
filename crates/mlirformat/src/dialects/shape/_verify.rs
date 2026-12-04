use alloc::format;
use alloc::string::{String, ToString};

use crate::{Attribute, DialectRules, Invalid, Operation, VerifyCx};

/// The checks of MLIR's shape op verifiers that read operand counts and their regions
pub(crate) struct Shape;

impl Shape {
    fn why(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        match &*op.name {
            "shape.assuming_all" if op.operands.is_empty() => return Err("no operands specified".into()),
            "shape.cstr_broadcastable" if op.operands.len() < 2 => return Err("required at least 2 input shapes".into()),
            "shape.yield" => {
                let Some(parent) = v.parents().last() else { return Ok(()) };
                if parent.results.len() != op.operands.len() {
                    return Err("number of operands does not match number of results of its parent".into());
                }
                if parent.ty.results.len() == op.ty.inputs.len() && parent.ty.results.iter().zip(&op.ty.inputs).any(|(a, b)| a != b) {
                    return Err("types mismatch between yield op and its parent".into());
                }
            }
            "shape.reduce" => {
                let (Some(ir), Some(r)) = (v.ir(), op.regions.first()) else { return Ok(()) };
                let n = op.operands.len() + 1;
                if let Some(b) = ir.blocks(*r).first()
                    && ir.node(*b).args.len() != n
                {
                    return Err(format!("ReduceOp body is expected to have {n} arguments"));
                }
            }
            "shape.assuming" => {
                // the region's `shape.assuming_yield` gives the op's results
                let (Some(ir), Some(r)) = (v.ir(), op.regions.first()) else { return Ok(()) };
                if let Some(b) = ir.blocks(*r).first()
                    && let Some(y) = ir.node(*b).ops.last()
                    && y.name == "shape.assuming_yield"
                    && y.operands.len() != op.results.len()
                {
                    return Err(format!(
                        "along control flow edge from Operation shape.assuming_yield to Operation shape.assuming: region branch point has {} operands, but region successor needs {} inputs",
                        y.operands.len(),
                        op.results.len()
                    ));
                }
            }
            _ => {}
        }
        Ok(())
    }
}

impl DialectRules for Shape {
    #[inline]
    fn namespace(&self) -> &str {
        "shape"
    }

    fn op(&self, v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::why(v, op).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }
}
