//! 行为：按 op 不同而不同的做法（副作用、折叠……），在这里定义和实现。
//!
//! - 每个行为是一个 Rust trait，按具体 op 结构体实现（op 结构体来自 mlirformat，它不知道自己有哪些行为）。
//! - 每个行为一张注册表（op 名 → 该 op 的实现），由**用到它的 pass 结构体自己保存**；外部扩展往 pass 实例的表里登记更多 op。
//! - 上游方言的实现按方言分文件，各有一个登记函数；表的 `upstream()` 把它们都登记进去。
//! - trait 位（`traits(..)`）只回答"有没有"，例如 `NoMemoryEffect`：带这个位的 op 不必再写实现。

mod bits;
mod branch;
mod bufferize;
mod combine;
mod effects;
mod fold;
mod int_range;
mod machine;
mod partition;
mod promote;
mod region_branch;
mod rewrite;
pub(crate) use rewrite::{rule_export_after, rule_export_before, rule_export_sink};
mod select;
mod speculation;
mod widen;

pub use branch::{Branch, BranchTable};
pub(crate) use bits::BitsTable;
pub(crate) use machine::{fixed_register, same_kind, MachineOp, Roles};
pub(crate) use effects::MemEffects;
pub(crate) use bufferize::{ArgAttrs, ViewTypes};
pub use bufferize::{Alias, BufferizeError, AliasingOperand, BufferAnalysis, Bufferize, BufferizeOptions, BufferizeTable, Bufferizer, FuncState, Heuristic, LayoutMap, MemorySpace, OneShotState, Relation, Slice, SliceDim, Traversal};
pub use region_branch::{BranchCx, Point, RegionBranch, RegionBranchTable, RegionTerminator, Successor};
pub use fold::{Fold, FoldOutcome, FoldTable, Folded, Materialize};
pub(crate) use fold::strides_and_offset;
pub use combine::{Combine, CombineTable, Combiner};
pub use partition::{IteratorType, Partition, PartitionTable, Partitioner, Shared, Sharding, trivially_shardable};
pub use promote::{Access, Allocation, PromotableRegion, PromoteTable, SlotAccess};
pub(crate) use rewrite::{BufferOrigin, Change, DomFacts, DomMemo, ExtractStridedMetadataConstants, concat_maps, groups_attr, inverse_permutation, register_mask_folds, tosa_const_shape, tosa_equalize_ranks, tosa_storage, uniform_block_args, vector_combine, vector_masking, CfCase, cf_case_bits, cf_cases, make_cf_switch};
pub(crate) use rewrite::op_rule;
pub use rewrite::{Rewriter, Rule, RuleTable};
pub use speculation::{SpecCx, Speculatability, Speculate, SpeculateTable};
pub(crate) use speculation::Speculation;
pub use widen::{Lanes, Reduction, Widen, WidenTable};
pub use select::{ReduceKind, VecOp};
pub(crate) use select::{FRound, KnownBits, hi_zero, wide_result, cmpxchg_users, deliver_cmpxchg, fused_mul, branch, pass_args, jump, switch_prepare, switch_clusters, switch_compare, Case, split_root, logic_of, from_read, in_logic_tree, icmp, int_cond, IntCmp, int_compare, cond_branch_condition, unsigned_predicate, Features, AsmReg, AsmTemplate, AnyExt, HighBits, SignExt, SignExtW, Dest, FBin, FCond, FISel, Funnel, ISel, ISelTarget, Ret, Test, FpWidth, register_ctrl, register_cf, field0_source, landing_info, register_atomic, register_mem, WEIGHTS, register_float, register_arith_float, register_int, register_arith, register_intr, register_rotate, saturating_cast, saturating_inner, splat_scalar, swap_bits, three_way_part, IntForm, Full, Word};
#[cfg(any(feature = "dialect-x86", feature = "dialect-aarch64"))]
pub(crate) use select::register_overflow;
pub use int_range::{CmpPred, ConstantIntRanges, InferIntRange, IntRangeTable};
pub(crate) use int_range::{sge, sgt, slt, ugt, ult};
pub(crate) use mlirformat::{Entry, Table, Typed};

/// 一个 pass 用到的全部行为表：由 pass 保存一份，外部扩展往里登记；改写时整份交给 [`Rewriter`]
#[derive(Default)]
pub struct Behaviors {
    fold: FoldTable,
    branch: BranchTable,
    region: RegionBranchTable,
    combine: CombineTable,
    speculate: SpeculateTable,
}

impl Behaviors {
    /// 空表
    pub fn new() -> Self {
        Self::default()
    }

    /// 登记了上游方言全部实现的各表
    pub fn upstream() -> Self {
        Self {
            fold: FoldTable::upstream(),
            branch: BranchTable::upstream(),
            region: RegionBranchTable::upstream(),
            combine: CombineTable::upstream(),
            speculate: SpeculateTable::upstream(),
        }
    }

    /// 能否推测执行、是否纯（上游 `isSpeculatable` / `isPure`）
    pub(crate) fn speculation(&self) -> Speculation<'_> {
        Speculation::new(self)
    }



    /// 可推测执行（条件可推测的 op 各自的判断）
    pub fn speculate(&self) -> &SpeculateTable {
        &self.speculate
    }

    pub fn speculate_mut(&mut self) -> &mut SpeculateTable {
        &mut self.speculate
    }

    /// 组合运算（可归约的二元运算）
    pub fn combine(&self) -> &CombineTable {
        &self.combine
    }

    pub fn combine_mut(&mut self) -> &mut CombineTable {
        &mut self.combine
    }

    pub fn fold(&self) -> &FoldTable {
        &self.fold
    }

    pub fn fold_mut(&mut self) -> &mut FoldTable {
        &mut self.fold
    }

    pub fn branch(&self) -> &BranchTable {
        &self.branch
    }

    pub fn branch_mut(&mut self) -> &mut BranchTable {
        &mut self.branch
    }

    pub fn region(&self) -> &RegionBranchTable {
        &self.region
    }

    pub fn region_mut(&mut self) -> &mut RegionBranchTable {
        &mut self.region
    }
}
