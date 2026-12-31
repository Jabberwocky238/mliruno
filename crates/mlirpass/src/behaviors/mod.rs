//! 行为：按 op 不同而不同的做法（副作用、折叠……），在这里定义和实现。
//!
//! - 每个行为是一个 Rust trait，按具体 op 结构体实现（op 结构体来自 mlirformat，它不知道自己有哪些行为）。
//! - 全部行为合成一张表 [`Behaviors`]：行是 op，列是行为，整条流水线共用一份，pass 只借用；外部扩展往这一份上登记更多 op
//!   （[`Behaviors::op`]）。每一列的查询方法在各自模块的视图上（如 [`Folds`]）。
//! - 上游方言的实现按方言分文件，每一列一个登记函数；[`Behaviors::upstream`] 把它们都登记进去。
//! - 改写规则不在这张表里：[`RuleTable`] 由用规则的 pass 自带。
//! - trait 位（`traits(..)`）只回答"有没有"，例如 `NoMemoryEffect`：带这个位的 op 不必再写实现。

mod affine_apply;
mod affine_validity;
mod bits;
mod branch;
mod bufferize;
mod combine;
mod effects;
mod fold;
mod generalize;
mod int_range;
mod machine;
mod memref_view;
mod partition;
mod promote;
mod region_branch;
mod reify;
mod rewrite;
pub(crate) use rewrite::{rule_export_after, rule_export_before, rule_export_sink};
mod select;
mod speculation;
mod tracked;
mod widen;

pub(crate) use affine_apply::{AffineForLoop, ComposedApply, MapComposer, Ofr, minor_identity};
pub(crate) use affine_validity::AffineValidity;
pub(crate) use memref_view::{AliasFolder, Reassociation, StridedMetadata, SubViewParts};
pub(crate) use reify::Reifier;
pub use branch::{Branch, Branches};
pub(crate) use bits::MachineBits;
#[cfg(feature = "dialect-riscv")]
pub(crate) use machine::riscv_const_of;
pub(crate) use machine::{fixed_register, same_kind, Roles};
pub(crate) use effects::MemEffects;
pub(crate) use bufferize::{ArgAttrs, ViewTypes};
pub use bufferize::{Alias, BufferizeError, AliasingOperand, BufferAnalysis, Bufferize, BufferizeOptions, Bufferizer, Bufferizes, FuncState, Heuristic, LayoutMap, MemorySpace, OneShotState, Relation, Slice, SliceDim, Traversal};
pub use region_branch::{BranchCx, Point, RegionBranch, RegionBranches, RegionTerminator, Successor};
pub use fold::{Fold, FoldOutcome, Folded, Folds, Materialize};
pub(crate) use fold::strides_and_offset;
pub use combine::{Combine, Combiner, Combines};
pub use partition::{IteratorType, Partition, Partitioner, Partitions, SharedPartition, Sharding, trivially_shardable};
pub use promote::{Access, Allocation, PromotableRegion, Promotes, SlotAccess};
pub(crate) use rewrite::{BufferOrigin, DomFacts, DomMemo, ExtractStridedMetadataConstants, concat_maps, groups_attr, inverse_permutation, register_mask_folds, tosa_const_shape, tosa_equalize_ranks, tosa_storage, uniform_block_args, vector_combine, vector_masking, CfCase, cf_case_bits, cf_cases, make_cf_switch};
pub(crate) use rewrite::op_rule;
pub use rewrite::{Rule, RuleTable};
pub use tracked::{RuleRewriter, WithBehaviors};
pub use speculation::{SpecCx, Speculatability, Speculate, Speculates};
pub use widen::{Lanes, Reduction, Widen, Widens};
pub use select::{ReduceKind, VecOp};
pub(crate) use select::{FRound, LlvmTy, KnownBits, hi_zero, wide_result, cmpxchg_users, deliver_cmpxchg, fused_mul, branch, pass_args, jump, switch_prepare, switch_clusters, switch_compare, Case, split_root, logic_of, from_read, in_logic_tree, icmp, int_cond, IntCmp, int_compare, cond_branch_condition, unsigned_predicate, Features, AsmReg, AsmTemplate, AnyExt, HighBits, SignExt, SignExtW, Dest, FBin, FCond, FISel, Funnel, ISel, ISelTarget, Ret, Test, FpWidth, register_ctrl, register_cf, field0_source, landing_info, register_atomic, register_mem, WEIGHTS, register_float, register_arith_float, register_int, register_arith, register_intr, register_rotate, saturating_cast, saturating_inner, splat_scalar, swap_bits, three_way_part, IntForm, Full, Word};
#[cfg(any(feature = "dialect-x86", feature = "dialect-aarch64"))]
pub(crate) use select::register_overflow;
pub use int_range::{CmpPred, ConstantIntRanges, InferIntRange, InferRanges};
pub(crate) use int_range::{sge, sgt, slt, ugt, ult};
pub use generalize::Generalizes;
pub(crate) use mlirformat::{Table, Typed};

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::marker::PhantomData;

use mlircontext::{Context, IdMap, Op, OpId, Operation, StaticSingleAssignment};
use mlirformat::Dialects;

/// 一个 op 登记的全部行为：每种行为一列，没登记的为空
#[derive(Default)]
struct OpBehaviors {
    fold: Option<Box<dyn fold::FoldHandler>>,
    branch: Option<Box<dyn branch::Handler>>,
    region: Option<Box<dyn region_branch::OpHandler>>,
    terminator: Option<Box<dyn region_branch::TerminatorHandler>>,
    combine: Option<Box<dyn combine::CombineHandler>>,
    speculate: Option<Box<dyn speculation::SpeculateHandler>>,
    int_range: Option<Box<dyn int_range::Handler>>,
    widen: Option<Box<dyn widen::WidenHandler>>,
    bufferize: Option<Box<dyn bufferize::Handler>>,
    partition: Option<Box<dyn partition::Handler>>,
    allocation: Option<Box<dyn promote::AllocHandler>>,
    slot_access: Option<Box<dyn promote::AccessHandler>>,
    promotable_region: Option<Box<dyn promote::RegionHandler>>,
    generalize: Option<Box<dyn generalize::Handler>>,
    bits: Option<Box<dyn bits::BitsHandler>>,
    role: Option<Box<dyn machine::Role>>,
}

/// 没有行的 op 在 [`Behaviors::index`] 里的值
const NO_ROW: u32 = u32::MAX;

/// 行为表：行是 op，列是行为。整条流水线共用一份，各 pass 借用；外部方言在建流水线时往这一份上登记（[`Self::op`]）。
///
/// 按 op 的注册编号（[`Operation::kind`]）查，编号由 [`Dialects`] 给，所以按某一份 `Dialects` 建、也只能配它用
/// （[`Self::matches`]，流水线入口查）；没有编号的 op 一律当没登记
pub struct Behaviors {
    /// op 编号 → 行号（[`NO_ROW`]：没登记行为）
    index: Vec<u32>,
    rows: Vec<OpBehaviors>,
    /// 方言 → 常量怎么物化，按登记次序试
    constants: Table<dyn fold::MaterializeHandler>,
    /// 建表用的那份 `Dialects` 里各编号的（方言, op 名）
    names: Vec<(&'static str, &'static str)>,
    /// 上一项反过来：登记时由 op 类型查编号
    kinds: IdMap<(&'static str, &'static str), u32>,
}

impl Behaviors {
    /// 空表，配 `dialects` 用
    pub fn new(dialects: &Dialects) -> Self {
        let names: Vec<_> = dialects.ops().map(|r| (r.dialect, r.name)).collect();
        let kinds = (0u32..).zip(&names).map(|(k, &n)| (n, k)).collect();
        Self { index: alloc::vec![NO_ROW; names.len()], rows: Vec::new(), constants: Table::default(), names, kinds }
    }

    /// 登记了上游方言与编进来的机器方言全部实现的表，配 `dialects` 用（`dialects` 里没有的 op 不占行）
    pub fn upstream(dialects: &Dialects) -> Self {
        let mut b = Self::new(dialects);
        fold::register(&mut b);
        branch::register(&mut b);
        region_branch::register(&mut b);
        combine::register(&mut b);
        speculation::register(&mut b);
        int_range::register(&mut b);
        widen::register(&mut b);
        bufferize::register(&mut b);
        partition::register(&mut b);
        promote::register(&mut b);
        generalize::register(&mut b);
        bits::register(&mut b);
        machine::register(&mut b);
        b
    }

    /// 登记 op `T` 的行为：`b.op::<arith::AddI>().fold().int_range()`；同一列再登记一次就替换。
    /// `T` 不在建表用的 `Dialects` 里时什么也不登记（IR 里不会有它的编号）
    pub fn op<T: Op>(&mut self) -> OpRow<'_, T> {
        let kind = self.kinds.get(&(<T as Op>::DIALECT, <T as Op>::NAME)).copied();
        let row = kind.map(|k| {
            let i = &mut self.index[k as usize];
            if *i == NO_ROW {
                *i = u32::try_from(self.rows.len()).expect("行数在 u32 之内");
                self.rows.push(OpBehaviors::default());
            }
            &mut self.rows[*i as usize]
        });
        OpRow { row, of: PhantomData }
    }

    /// 是按这一份 `dialects` 建的（各编号对应的 op 相同）
    pub fn matches(&self, dialects: &Dialects) -> bool {
        self.names.iter().copied().eq(dialects.ops().map(|r| (r.dialect, r.name)))
    }

    /// `op` 的那一行；没编号、没登记为 `None`
    #[inline]
    fn row(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<&OpBehaviors> {
        self.row_of(ssa.ctx(), ssa.op(op).data())
    }

    /// 见 [`Self::row`]
    #[inline]
    fn row_of(&self, ctx: &Context, op: &Operation) -> Option<&OpBehaviors> {
        debug_assert!(self.consistent(ctx, op), "op `{}` 的编号 {:?} 与行为表不符：没经 Dialects 建，或行为表配错了 Dialects", ctx.sym_str(op.name()), op.kind());
        self.rows.get(*self.index.get(op.kind()? as usize)? as usize)
    }

    /// `op` 的编号与建表用的 `Dialects` 一致；没编号的 op 应当是没注册的
    fn consistent(&self, ctx: &Context, op: &Operation) -> bool {
        let name = ctx.sym_str(op.name()).split_once('.');
        match op.kind() {
            Some(k) => self.names.get(k as usize).copied() == name,
            None => name.is_none_or(|n| {
                let kinds: &IdMap<(&str, &str), u32> = &self.kinds;
                !kinds.contains_key(&n)
            }),
        }
    }
}

/// [`Behaviors`] 里 op `T` 的一行，登记用：每种行为一个方法，定义在各自的模块里
pub struct OpRow<'b, T> {
    /// `T` 没注册时为空，登记什么都不做
    row: Option<&'b mut OpBehaviors>,
    of: PhantomData<fn() -> T>,
}

impl<T: Op> OpRow<'_, T> {
    /// 往这一行里写（`T` 没注册时不写）
    fn set(mut self, f: impl FnOnce(&mut OpBehaviors)) -> Self {
        if let Some(r) = self.row.as_deref_mut() {
            f(r);
        }
        self
    }
}
