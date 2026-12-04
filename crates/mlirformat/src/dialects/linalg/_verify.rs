use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::{Invalid, Type, VerifyCx};
use crate::ShapedKind;

/// The checks of MLIR's `verifyStructuredOpInterface` and `linalg.yield`'s verifier that need no
/// indexing maps, on the ops whose block arguments are their inputs' and outputs' elements
pub(crate) struct Linalg;

/// The structured ops whose block arguments are not one per input and output, or that have none
const OTHER: &[&str] = &["broadcast", "index", "map", "pack", "reduce", "softmax", "transpose", "unpack", "winograd_filter_transform", "winograd_input_transform", "winograd_output_transform", "yield"];

impl Linalg {
    /// The type of the block argument of an operand of type `t`: its element where it is a memref
    /// or a ranked tensor, `t` otherwise
    pub(super) fn element<'t, 'a>(t: &'t Type<'a>) -> &'t Type<'a> {
        match t {
            Type::Shaped(s) if s.shape.is_some() && s.kind != ShapedKind::Vector => &s.elem,
            t => t,
        }
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn structured(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        let Some([ins, outs]) = crate::op::operand_segments(op).as_deref().map(|s| <[usize; 2]>::try_from(s).ok()).flatten() else { return Ok(()) };
        let tys = &op.ty.inputs;
        if tys.len() != ins + outs {
            return Ok(());
        }
        // `DestinationStyleOpInterface`'s: no memref and a tensor, or no tensor and a memref
        let any = |kind| tys.iter().any(|t| matches!(t, Type::Shaped(s) if s.kind == kind));
        let (tensor, memref) = (any(ShapedKind::Tensor), any(ShapedKind::MemRef));
        let (tensors, buffers) = (tensor && !memref, memref && !tensor);
        if !tensors && !buffers && !tys.is_empty() {
            return Err("expected to have pure tensor or buffer semantics".into());
        }
        match crate::op::prop(op, "indexing_maps") {
            Some(crate::Attribute::Array(maps)) if maps.len() != tys.len() => {
                return Err(format!("expected the number of indexing_map ({}) to be equal to the number of input/output operands ({})", maps.len(), tys.len()));
            }
            None if op.name == "linalg.contract" => return Err("requires attribute 'indexing_maps'".into()),
            // its maps default to none: the custom form writes the defaults out
            None if op.name == "linalg.elementwise" && !tys.is_empty() => {
                return Err(format!("expected the number of indexing_map (0) to be equal to the number of input/output operands ({})", tys.len()));
            }
            _ => {}
        }
        let Some(ir) = v.ir() else { return Ok(()) };
        let blocks = op.regions.first().map(|r| ir.blocks(*r));
        let (1, Some([b])) = (op.regions.len(), blocks) else { return Err("expects to have 1 region with 1 block".into()) };
        let block = ir.node(*b);
        if block.args.len() != tys.len() {
            return Err("expected as many non-induction variable region arguments as the number of input/output operands".into());
        }
        for (k, (t, a)) in tys.iter().zip(&block.args).enumerate() {
            let want = Self::element(t);
            if want.to_string() != a.ty.to_string() {
                return Err(format!("expected type of bb argument #{k} ({}) to match element or self type of the corresponding operand ({want})", a.ty));
            }
        }
        Self::yields(v, op, &tys[ins..])
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    /// `linalg.yield`'s verifier, on the yield ending `op`'s body: one value of each of `inits`'
    /// elements
    pub(super) fn yields(v: &VerifyCx<'_, '_>, op: &Operation<'_>, inits: &[Type<'_>]) -> Result<(), String> {
        let Some(ir) = v.ir() else { return Ok(()) };
        let Some(block) = op.regions.first().and_then(|r| ir.blocks(*r).first()) else { return Ok(()) };
        let Some(y) = ir.node(*block).ops.last().filter(|y| y.name == "linalg.yield") else { return Ok(()) };
        if y.ty.inputs.len() != inits.len() {
            return Err(format!("'linalg.yield' op expected number of yield values ({}) to match the number of inits / outs operands of the enclosing LinalgOp ({})", y.ty.inputs.len(), inits.len()));
        }
        for (k, (got, init)) in y.ty.inputs.iter().zip(inits).enumerate() {
            let want = Self::element(init);
            if got.to_string() != want.to_string() {
                return Err(format!("'linalg.yield' op type of yield operand {} ({got}) doesn't match the element type of the enclosing linalg.generic op ({want})", k + 1));
            }
        }
        Ok(())
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    /// `linalg.map`: its last operand its init
    pub(super) fn map(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        match op.ty.inputs.split_last() {
            Some((init, _)) if op.ty.inputs.len() == op.operands.len() => Self::yields(v, op, core::slice::from_ref(init)),
            _ => Ok(()),
        }
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    /// `linalg.reduce` (`SameVariadicOperandSize`): its inputs, then as many inits
    pub(super) fn reduce(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        let tys = &op.ty.inputs;
        if tys.len() != op.operands.len() {
            return Ok(());
        }
        if tys.len() % 2 == 1 {
            return Err(format!("expected equal number of inputs and outputs (required by SameVariadicOperandSize), got {} input(s) and {} output(s)", tys.len() / 2 + 1, tys.len() / 2));
        }
        if tys.is_empty() {
            return Err("expected at least one input".into());
        }
        Self::yields(v, op, &tys[tys.len() / 2..])
    }
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl DialectRules for Linalg {
    #[inline]
    fn namespace(&self) -> &str {
        "linalg"
    }

    fn op(&self, v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), Invalid> {
        match op.name.strip_prefix("linalg.") {
            Some("map") => Self::map(v, op),
            Some("reduce") => Self::reduce(v, op),
            Some(m) if !OTHER.contains(&m) => Self::structured(v, op),
            _ => Ok(()),
        }
        .map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }
}
