//! `convert-spirv-cf-to-cf`: `spirv.mlir.selection` / `spirv.mlir.loop` flattened into their
//! parent's blocks and `spirv.Branch` / `spirv.BranchConditional` / `spirv.mlir.merge` made `cf`
//! branches, so `mem2reg` and `lift-cf-to-scf` work on a plain CFG

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use mlircontext::{Contains, Error, OpId, SSA};
use mlirformat::{cf, spirv};
use moremath::Executor;

use crate::pass::{Options, Pass};
use crate::rewrite::Rewriter;

/// The ops the pass looks at or makes
pub(crate) trait SpirvCfRegistry<'a>: mlirformat::Registry<'a> + Contains<spirv::SelectionOp<'a>> + Contains<spirv::LoopOp<'a>> + Contains<spirv::MergeOp<'a>> + Contains<spirv::BranchOp<'a>> + Contains<spirv::BranchConditionalOp<'a>> + Contains<cf::Br<'a>> + Contains<cf::CondBr<'a>> {}

impl<'a, O> SpirvCfRegistry<'a> for O where O: mlirformat::Registry<'a> + Contains<spirv::SelectionOp<'a>> + Contains<spirv::LoopOp<'a>> + Contains<spirv::MergeOp<'a>> + Contains<spirv::BranchOp<'a>> + Contains<spirv::BranchConditionalOp<'a>> + Contains<cf::Br<'a>> + Contains<cf::CondBr<'a>> {}

fn structured<'a, O: SpirvCfRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> bool {
    ssa.get::<spirv::SelectionOp<'a>>(op).is_some() || ssa.get::<spirv::LoopOp<'a>>(op).is_some()
}

fn br<'a, O: SpirvCfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, dest: mlircontext::BlockId) {
    rw.create(cf::Br::default(), cf::Br::state(cf::BrParts { dest, dest_operands: Vec::new(), dest_types: Vec::new() }, Vec::new(), None));
}

/// The region of structured op `op` moved into the parent region between `op`'s block and what
/// followed `op`, its merges branching to what followed
fn flatten<'a, O: SpirvCfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> Result<(), Error> {
    let ssa = rw.ssa();
    if !ssa.results(op).is_empty() {
        return Err(Error(format!("convert-spirv-cf-to-cf: {} with results", ssa.name(op))));
    }
    let block = ssa.parent_block(op).ok_or_else(|| Error(String::from("convert-spirv-cf-to-cf: a detached op")))?;
    let parent = ssa.block_parent(block).ok_or_else(|| Error(String::from("convert-spirv-cf-to-cf: a detached block")))?;
    let region = ssa.regions(op)[0];
    let blocks: Vec<_> = ssa.blocks(region).to_vec();
    let entry = *blocks.first().ok_or_else(|| Error(String::from("convert-spirv-cf-to-cf: an empty region")))?;
    let rest = rw.split_block(op);
    for b in &blocks {
        if let Some(t) = rw.ssa().last_op(*b).filter(|t| rw.ssa().get::<spirv::MergeOp<'a>>(*t).is_some()) {
            rw.set_before(t);
            br(rw, rest);
            rw.erase_op(t);
        }
    }
    let at = rw.ssa().blocks(parent).iter().position(|b| *b == rest).unwrap_or(0);
    rw.inline_region(region, parent, at);
    rw.set_end(block);
    br(rw, entry);
    rw.erase_op(op);
    Ok(())
}

/// A spirv branch made the `cf` branch of the same successors and operands
fn branch<'a, O: SpirvCfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) {
    let ssa = rw.ssa();
    if ssa.get::<spirv::BranchOp<'a>>(op).is_some() {
        let b = spirv::BranchOp::parts(ssa, op);
        let parts = cf::BrParts { dest: b.target, dest_operands: b.target_operands, dest_types: b.target_operands_ty };
        rw.replace_with(op, cf::Br::default(), cf::Br::state(parts, Vec::new(), None));
    } else if ssa.get::<spirv::BranchConditionalOp<'a>>(op).is_some() {
        let b = spirv::BranchConditionalOp::parts(ssa, op);
        let parts = cf::CondBrParts {
            condition: b.condition,
            true_dest: b.true_target,
            true_dest_operands: b.true_target_operands,
            false_dest: b.false_target,
            false_dest_operands: b.false_target_operands,
            condition_ty: b.condition_ty,
            true_types: b.true_target_operands_ty,
            false_types: b.false_target_operands_ty,
        };
        rw.replace_with(op, cf::CondBr::default(), cf::CondBr::state(parts, Vec::new(), None));
    }
}

/// `convert-spirv-cf-to-cf`, on any op
pub struct ConvertSpirvCfToCf;

impl<'a, O: SpirvCfRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ConvertSpirvCfToCf {
    const NAME: &'static str = "convert-spirv-cf-to-cf";

    fn run(ssa: &mut SSA<'a, O>, root: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let mut rw = Rewriter::new(ssa);
        while let Some(s) = rw.ssa().preorder(root).into_iter().find(|o| *o != root && structured(rw.ssa(), *o)) {
            flatten(&mut rw, s)?;
        }
        let branches: Vec<OpId> = rw.ssa().preorder(root).into_iter().filter(|o| rw.ssa().get::<spirv::BranchOp<'a>>(*o).is_some()).collect();
        let conds: Vec<OpId> = rw.ssa().preorder(root).into_iter().filter(|o| rw.ssa().get::<spirv::BranchConditionalOp<'a>>(*o).is_some()).collect();
        for b in branches.into_iter().chain(conds) {
            branch(&mut rw, b);
        }
        Ok(())
    }
}
