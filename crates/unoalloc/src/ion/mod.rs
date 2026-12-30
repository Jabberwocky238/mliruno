/*
 * This file was initially derived from the files
 * `js/src/jit/BacktrackingAllocator.h` and
 * `js/src/jit/BacktrackingAllocator.cpp` in Mozilla Firefox, and was
 * originally licensed under the Mozilla Public License 2.0. We
 * subsequently relicensed it to Apache-2.0 WITH LLVM-exception (see
 * https://github.com/bytecodealliance/regalloc2/issues/7).
 *
 * Since the initial port, the design has been substantially evolved
 * and optimized.
 */

//! Backtracking register allocator. See doc/DESIGN.md for details of
//! its design.

use crate::ssa::validate_ssa;
use crate::{Function, Machine, PReg, RegAllocError, RegClass, RegallocOptions, VecExt};
mod data_structures;
pub(crate) use data_structures::{u64_key, VRegIndex};
pub(crate) use data_structures::Ctx;
use data_structures::*;
mod reg_traversal;
use reg_traversal::*;
mod requirement;
use requirement::*;
mod redundant_moves;
use redundant_moves::*;
mod liveranges;
use liveranges::*;
mod merge;
mod process;
use process::*;
use smallvec::smallvec;
mod moves;
mod spill;
mod region_split;
#[cfg(test)]
mod swap_tests;

impl<'a, F: Function, M: Machine> Env<'a, F, M> {
    pub(crate) fn new(func: &'a F, env: &'a M, ctx: &'a mut Ctx) -> Self {
        let ninstrs = func.num_insts();
        let nblocks = func.num_blocks();

        ctx.liveins.preallocate(nblocks);
        ctx.liveouts.preallocate(nblocks);
        ctx.blockparam_ins.clear();
        ctx.blockparam_outs.clear();
        ctx.ranges.preallocate(4 * ninstrs);
        ctx.bundles.preallocate(ninstrs);
        ctx.spillsets.preallocate(ninstrs);
        ctx.vregs.preallocate(ninstrs);
        for preg in ctx.pregs.iter_mut() {
            preg.allocations.btree.clear();
        }
        ctx.allocation_queue.heap.clear();
        ctx.spilled_bundles.clear();
        ctx.scratch_spillset_pool
            .extend(ctx.spillslots.drain(..).map(|mut s| {
                s.ranges.btree.clear();
                s.ranges
            }));
        let classes = env.num_classes();
        ctx.slots_by_class.clear();
        ctx.slots_by_class.resize_with(classes, SpillSlotList::default);
        ctx.extra_spillslots_by_class.clear();
        ctx.extra_spillslots_by_class.resize_with(classes, || smallvec![]);
        ctx.preferred_victim_by_class.clear();
        ctx.preferred_victim_by_class.resize(classes, PReg::invalid());
        ctx.multi_fixed_reg_fixups.clear();
        ctx.allocated_bundle_count = 0;
        ctx.scratch_bump
            .get_mut()
            .expect("we dropped all refs to this")
            .reset();

        ctx.output.allocs.preallocate(4 * ninstrs);
        ctx.output.inst_alloc_offsets.clear();
        ctx.output.num_spillslots = 0;
        ctx.output.edits.clear();
        ctx.output.coalesce = [0; 8];
        ctx.output.coalesce_fails.clear();
        // 边捆按函数缓存：换函数时清掉
        ctx.edge_bundles = None;

        Self { func, env, ctx }
    }

    pub(crate) fn init(&mut self, coalesce_stats: bool) -> Result<(), RegAllocError> {
        self.create_pregs_and_vregs();
        self.compute_liveness()?;
        self.build_liveranges()?;
        self.fixup_multi_fixed_vregs();
        self.merge_vreg_bundles(coalesce_stats);
        self.queue_bundles();
        Ok(())
    }

    pub(crate) fn run(&mut self) -> Result<Edits, RegAllocError> {
        self.process_bundles()?;
        self.try_allocating_regs_for_spilled_bundles();
        self.rejoin_split_siblings();
        self.vacate_callee_saved();
        self.allocate_spillslots();
        let moves = self.apply_allocations_and_insert_moves();
        Ok(self.resolve_inserted_moves(moves))
    }
}

pub fn run<F: Function, M: Machine>(
    func: &F,
    mach_env: &M,
    ctx: &mut Ctx,
    options: &RegallocOptions,
) -> Result<(), RegAllocError> {
    ctx.cfginfo.init(func, &mut ctx.cfginfo_ctx)?;

    if options.validate_ssa {
        validate_ssa(func, &ctx.cfginfo)?;
    }

    let mut env = Env::new(func, mach_env, ctx);
    env.init(options.coalesce_stats)?;

    let mut edits = env.run()?;

    ctx.output.edits.extend(edits.drain_edits());

    Ok(())
}
