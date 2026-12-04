use alloc::format;
use alloc::string::{String, ToString};

use crate::{Attribute, DialectRules, Invalid, Operation, VerifyCx};

/// The checks of MLIR's transform op verifiers that count operands, block arguments and yields
pub(crate) struct Transform;

const YIELD_COUNT: &str = "expected terminator to have as many operands as the parent op has results";

impl Transform {
    /// The last op of region `r`'s first block, and that block's argument count
    fn body<'x>(v: &VerifyCx<'_, 'x>, op: &Operation<'_>, r: usize) -> Option<(Option<&'x Operation<'x>>, usize)> {
        let ir = v.ir()?;
        let b = *ir.blocks(*op.regions.get(r)?).first()?;
        let node = ir.node(b);
        Some((node.ops.last(), node.args.len()))
    }

    fn why(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        match &*op.name {
            "transform.include" => {
                let Some(Attribute::SymbolRef(t)) = crate::op::prop(op, "target") else { return Ok(()) };
                if t.len() != 1 || v.ir().is_none() {
                    return Ok(());
                }
                let Some(seq) = v.nearest_symbol(t[0].trim_matches('"')).filter(|s| s.name == "transform.named_sequence") else {
                    return Err("does not reference a named transform sequence".into());
                };
                if let Some(Attribute::Type(crate::Type::Function(ft))) = crate::op::prop(seq, "function_type")
                    && ft.inputs.len() != op.operands.len()
                {
                    return Err("incorrect number of operands for callee".into());
                }
            }
            "transform.affine.simplify_bounded_affine_ops" => {
                let n = op.operands.len().saturating_sub(1);
                for (prop, what) in [("lower_bounds", "lower"), ("upper_bounds", "upper")] {
                    let k = match crate::op::prop(op, prop) {
                        Some(Attribute::Array(xs)) => xs.len(),
                        Some(Attribute::DenseArray { values, .. }) => values.len(),
                        _ => continue,
                    };
                    if k != n {
                        return Err(format!("incorrect number of {what} bounds, expected {n} but found {k}"));
                    }
                }
            }
            "transform.foreach" => {
                if let Some((_, args)) = Self::body(v, op, 0)
                    && args != op.operands.len()
                {
                    return Err("expects the same number of targets as the body has block arguments".into());
                }
            }
            "transform.func.cast_and_call" => {
                let handle = crate::op::operand_group(v, op, "function").unwrap_or(0) > 0;
                let name = crate::op::prop(op, "function_name").is_some();
                if !handle && !name {
                    return Err("expected a function handle or name to call".into());
                }
                if handle && name {
                    return Err("function handle and name are mutually exclusive".into());
                }
            }
            "transform.named_sequence" => {
                let Some(Attribute::Type(crate::Type::Function(ft))) = crate::op::prop(op, "function_type") else { return Ok(()) };
                if let Some((Some(t), _)) = Self::body(v, op, 0)
                    && t.name == "transform.yield"
                    && t.operands.len() != ft.results.len()
                {
                    return Err(YIELD_COUNT.into());
                }
            }
            "transform.tune.alternatives" => {
                for r in 0..op.regions.len() {
                    if let Some((Some(t), _)) = Self::body(v, op, r)
                        && t.name == "transform.yield"
                        && t.operands.len() != op.results.len()
                    {
                        return Err(YIELD_COUNT.into());
                    }
                }
            }
            "transform.smt.constrain_params" => {
                if let Some((_, args)) = Self::body(v, op, 0)
                    && args != op.operands.len()
                {
                    return Err("must have the same number of block arguments as operands".into());
                }
            }
            "transform.replicate" => {
                let handles = op.ty.inputs.get(1..).unwrap_or(&[]);
                if op.ty.inputs.len() == op.operands.len() && handles != op.ty.results.as_slice() {
                    return Err("failed to verify that all of {handles, replicated} have same type".into());
                }
            }
            _ => {}
        }
        Ok(())
    }
}

impl DialectRules for Transform {
    #[inline]
    fn namespace(&self) -> &str {
        "transform"
    }

    fn op(&self, v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::why(v, op).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }
}
