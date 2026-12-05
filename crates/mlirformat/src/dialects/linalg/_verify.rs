use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::{Invalid, Type, VerifyCx};
use crate::ShapedKind;

/// The checks of MLIR's `verifyStructuredOpInterface` and `linalg.yield`'s verifier that need no
/// indexing maps, on the ops whose block arguments are their inputs' and outputs' elements
pub(crate) struct Linalg;

/// The structured ops whose block arguments are not one per input and output, or that have none

impl Linalg {
    /// The type of the block argument of an operand of type `t`: its element where it is a memref
    /// or a ranked tensor, `t` otherwise
    pub(super) fn element<'t, 'a>(t: &'t Type<'a>) -> &'t Type<'a> {
        match t {
            Type::Shaped(s) if s.shape.is_some() && s.kind != ShapedKind::Vector => &s.elem,
            t => t,
        }
    }

    

    

    

    
}

/// The checks of linalg's ops, each called by its op's `VerifyOp`, on the SSA
impl Linalg {
    pub(super) fn types_of<'a, O: crate::Registry<'a>>(ssa: &mlircontext::SSA<'a, O>, vs: &[mlircontext::ValueId]) -> Vec<Type<'a>> {
        vs.iter().map(|v| ssa.value_type(*v).clone()).collect()
    }

    /// `linalg.yield`'s verifier, on the yield ending `op`'s body: one value of each of `inits`'
    /// elements
    pub(super) fn yields_of<'a, O: crate::Registry<'a>>(ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId, inits: &[Type<'_>]) -> Result<(), String> {
        let Some(&block) = ssa.regions(op).first().and_then(|r| ssa.blocks(*r).first()) else { return Ok(()) };
        let Some(y) = ssa.last_op(block).filter(|y| ssa.name(*y) == "linalg.yield") else { return Ok(()) };
        let got = Self::types_of(ssa, ssa.operands(y));
        if got.len() != inits.len() {
            return Err(format!("'linalg.yield' op expected number of yield values ({}) to match the number of inits / outs operands of the enclosing LinalgOp ({})", got.len(), inits.len()));
        }
        for (k, (got, init)) in got.iter().zip(inits).enumerate() {
            let want = Self::element(init);
            if got.to_string() != want.to_string() {
                return Err(format!("'linalg.yield' op type of yield operand {} ({got}) doesn't match the element type of the enclosing linalg.generic op ({want})", k + 1));
            }
        }
        Ok(())
    }

    /// A structured op's checks (`ins` / `outs` its first two operand groups): tensor or buffer
    /// semantics, as many maps as operands (`maps_required`: none is an error; `maps_default`: its
    /// maps default to none, the custom form writing them out), one block of an argument of each
    /// operand's element, the yield
    pub(super) fn structured<'a, O: crate::Registry<'a>>(ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId, maps_required: bool, maps_default: bool) -> Result<(), String> {
        let (ins, outs) = (ssa.operand_group(op, 0).len(), ssa.operand_group(op, 1).len());
        let tys = Self::types_of(ssa, ssa.operands(op));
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
        match ssa.op(op).prop("indexing_maps") {
            Some(crate::Attribute::Array(maps)) if maps.len() != tys.len() => {
                return Err(format!("expected the number of indexing_map ({}) to be equal to the number of input/output operands ({})", maps.len(), tys.len()));
            }
            None if maps_required => return Err("requires attribute 'indexing_maps'".into()),
            None if maps_default && !tys.is_empty() => {
                return Err(format!("expected the number of indexing_map (0) to be equal to the number of input/output operands ({})", tys.len()));
            }
            _ => {}
        }
        let blocks = ssa.regions(op).first().map(|r| ssa.blocks(*r));
        let (1, Some(&[b])) = (ssa.regions(op).len(), blocks) else { return Err("expects to have 1 region with 1 block".into()) };
        let args = Self::types_of(ssa, ssa.args(b));
        if args.len() != tys.len() {
            return Err("expected as many non-induction variable region arguments as the number of input/output operands".into());
        }
        for (k, (t, a)) in tys.iter().zip(&args).enumerate() {
            let want = Self::element(t);
            if want.to_string() != a.to_string() {
                return Err(format!("expected type of bb argument #{k} ({a}) to match element or self type of the corresponding operand ({want})"));
            }
        }
        Self::yields_of(ssa, op, &tys[ins..])
    }
}
