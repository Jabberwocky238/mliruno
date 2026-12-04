use alloc::vec::Vec;
use mlirformat::{cf, spirv};

use mlirformat::Error;

use crate::{Body, OpId, Quiet, Rewriter, pass};

/// Flattens `spirv.mlir.selection` / `spirv.mlir.loop` into their parent's blocks and turns
/// `spirv.Branch` / `spirv.BranchConditional` / `spirv.mlir.merge` into `cf` branches, so
/// `mem2reg` and `lift-cf-to-scf` can work on a plain CFG.
#[pass("convert-spirv-cf-to-cf")]
pub struct ConvertSpirvCfToCf;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Spirv {
    Structured,
    Branch,
    BranchConditional,
    Merge,
}

impl Spirv {
    fn of(b: &Body<'_>, op: OpId) -> Option<Self> {
        let o = &b[op];
        if o.is::<spirv::SelectionOp>() || o.is::<spirv::LoopOp>() {
            Some(Spirv::Structured)
        } else if o.is::<spirv::BranchOp>() {
            Some(Spirv::Branch)
        } else if o.is::<spirv::BranchConditionalOp>() {
            Some(Spirv::BranchConditional)
        } else if o.is::<spirv::MergeOp>() {
            Some(Spirv::Merge)
        } else {
            None
        }
    }
}

impl ConvertSpirvCfToCf {
    fn ops(body: &Body<'_>, root: OpId, kind: Spirv) -> Vec<OpId> {
        let mut found = Vec::new();
        body.walk(root, &mut |o| found.push(o));
        found.retain(|&o| Spirv::of(body, o) == Some(kind));
        found
    }

    /// Moves the region of one structured op into the parent region, between the op's block and
    /// what followed the op; its merge branches to what followed.
    fn flatten(rw: &mut Rewriter<'_, '_>, op: OpId) -> Result<(), Error> {
        if !rw.body[op].results.is_empty() {
            return Err(Error(alloc::format!("convert-spirv-cf-to-cf: {} with results", rw.body[op].name())));
        }
        let block = rw.body[op].parent.ok_or_else(|| Error(alloc::string::String::from("convert-spirv-cf-to-cf: a detached op")))?;
        let parent = rw.body[block].parent.ok_or_else(|| Error(alloc::string::String::from("convert-spirv-cf-to-cf: a detached block")))?;
        let rest = rw.split_block(block, op);
        let region = rw.body[op].regions()[0];
        let blocks = rw.body[region].blocks.clone();
        let entry = *blocks.first().ok_or_else(|| Error(alloc::string::String::from("convert-spirv-cf-to-cf: an empty region")))?;
        for b in &blocks {
            if let Some(t) = rw.body.last_op(*b).filter(|t| Spirv::of(rw.body, *t) == Some(Spirv::Merge)) {
                rw.set_before(t);
                rw.emit(cf::Br { dest: rest, ..Default::default() });
                rw.erase_op(t);
            }
        }
        rw.inline_region_before(region, parent, Some(rest));
        rw.set_end(block);
        rw.emit(cf::Br { dest: entry, ..Default::default() });
        rw.erase_op(op);
        Ok(())
    }

    fn branch(rw: &mut Rewriter<'_, '_>, op: OpId) {
        let new: alloc::boxed::Box<dyn mlirformat::Op<'_> + '_> = if let Some(b) = rw.body[op].typed::<spirv::BranchOp>() {
            alloc::boxed::Box::new(cf::Br { dest: b.target, dest_operands: b.target_operands.clone(), dest_types: b.target_operands_ty.clone(), ..Default::default() })
        } else if let Some(b) = rw.body[op].typed::<spirv::BranchConditionalOp>() {
            alloc::boxed::Box::new(cf::CondBr { condition: b.condition, true_dest: b.true_target, true_dest_operands: b.true_target_operands.clone(), false_dest: b.false_target, false_dest_operands: b.false_target_operands.clone(), condition_ty: b.condition_ty.clone(), true_types: b.true_target_operands_ty.clone(), false_types: b.false_target_operands_ty.clone(), ..Default::default() })
        } else {
            return;
        };
        rw.set_before(op);
        rw.emit_box(new);
        rw.erase_op(op);
    }
}

impl crate::Run for ConvertSpirvCfToCf {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &crate::Exec<'_>) -> Result<(), Error> {
        let mut quiet = Quiet;
        let mut rw = Rewriter::new(body, &mut quiet);
        while let Some(&s) = Self::ops(rw.body, op, Spirv::Structured).first() {
            Self::flatten(&mut rw, s)?;
        }
        for kind in [Spirv::Branch, Spirv::BranchConditional] {
            for b in Self::ops(rw.body, op, kind) {
                Self::branch(&mut rw, b);
            }
        }
        Ok(())
    }
}
