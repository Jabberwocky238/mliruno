//! `PromoteBuffersToStack`：小的堆分配改成栈分配（MLIR 的 `-promote-buffers-to-stack`，`BufferOptimizations.cpp` 的
//! `BufferPlacementPromotion`）。
//!
//! 一个 `memref.alloc` 换成同操作数、同属性的 `memref.alloca`，要同时满足：
//! - 够小（上游 `defaultIsSmallAlloc`）：静态形状时元素个数 × 元素位宽不超过 `max-alloc-size-in-bytes`（缺省 1024）；
//!   元素位宽取数据布局（`index` 看最近的 `dlti.dl_spec`，缺省 64），没有布局的元素类型（嵌套 memref 等）不算小；
//!   动态形状时秩不超过 `max-rank-of-allocated-memref`（缺省 1），且各动态大小都由 `memref.rank` 给出；
//! - 没有对应的 `memref.dealloc`；
//! - 有自动分配作用域（上游 `hasAllocationScope`）：从所在 region 往外走，遇到 `AutomaticAllocationScope` 的 op 且别名
//!   不经这个 region 的终结符传出去时成立；途中越过循环、或不认识的 region op 时不成立。
//!
//! 别名沿视图类 op 与 region 分支的传值传播，同 `buffer-loop-hoisting`。

use mlirformat::Shaped;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{OpId, ShapedKind, Traits, Ty, TypeData, ValueId, Context};
use mlirformat::dialects::{memref, scf};
use mlircontext::StaticSingleAssignment;

use crate::analysis::BufferAliases;
use crate::passes::LlvmTypes;
use crate::{Behaviors, Pass, PassCx, PassError};

/// 小的堆分配改成栈分配
pub struct PromoteBuffersToStack {
    max_bytes: u64,
    max_rank: usize,
    behaviors: Behaviors,
}

impl Default for PromoteBuffersToStack {
    fn default() -> Self {
        Self { max_bytes: 1024, max_rank: 1, behaviors: Behaviors::upstream() }
    }
}

impl PromoteBuffersToStack {
    pub fn new() -> Self {
        Self::default()
    }

    /// `max-alloc-size-in-bytes`：静态形状的分配不超过这么多字节才改
    pub fn max_alloc_size_in_bytes(mut self, bytes: u64) -> Self {
        self.max_bytes = bytes;
        self
    }

    /// `max-rank-of-allocated-memref`：动态形状的分配秩不超过它才改
    pub fn max_rank_of_allocated_memref(mut self, rank: usize) -> Self {
        self.max_rank = rank;
        self
    }

    /// 元素在数据布局里的位宽；没有布局（嵌套 memref 等）为 `None`
    fn element_bits(ctx: &Context, ty: Ty, index_bits: u64) -> Option<u64> {
        match ctx.ty_data(ty) {
            &TypeData::Index => Some(index_bits),
            TypeData::Integer { .. } | TypeData::Float(_) => ctx.bit_width(ty).map(u64::from),
            TypeData::Complex(e) => Some(2 * Self::element_bits(ctx, *e, index_bits)?),
            // 同上游缺省布局：元素个数 × 元素位宽，向上取到 2 的幂
            _ if let Some(s) = Shaped::of(ty, ctx) && s.kind == ShapedKind::Vector => {
                let n = u64::try_from(ctx.element_count(ty)?).ok()?;
                Some(n.checked_mul(Self::element_bits(ctx, ctx.elem(ty), index_bits)?)?.next_power_of_two())
            }
            _ => None,
        }
    }

    /// 上游 `defaultIsSmallAlloc`
    fn small(&self, ssa: &StaticSingleAssignment<'_>, a: OpId, alloc: &memref::AllocOp) -> bool {
        let ctx = ssa.ctx();
        let ty = alloc.memref;
        let Some(dims) = Shaped::dims_of(ty, ctx) else { return false };
        if dims.contains(&Shaped::DYNAMIC) {
            return dims.len() <= self.max_rank && ssa.op(a).operands().iter().all(|&v| ssa.value(v).defining_op().is_some_and(|d| ssa.op(d).is::<memref::RankOp>()));
        }
        let index_bits = u64::from(LlvmTypes::new(0).data_layout(ssa, a).index_bits());
        let Some(bits) = Self::element_bits(ctx, ctx.elem(ty), index_bits) else { return false };
        let Some(n) = dims.iter().try_fold(1u64, |n, &d| n.checked_mul(u64::try_from(d).ok()?)) else { return false };
        n.checked_mul(bits).is_some_and(|total| total <= self.max_bytes * 8)
    }
}

impl Pass for PromoteBuffersToStack {
    fn name(&self) -> &str {
        "promote-buffers-to-stack"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let allocs: Vec<OpId> = ssa.op(op).preorder().filter(|&o| ssa.op(o).is::<memref::AllocOp>()).collect();
        for a in allocs {
            let Some(alloc) = ssa.op(a).get::<memref::AllocOp>() else { continue };
            if !self.small(ssa, a, &alloc) {
                continue;
            }
            let h = BufferAliases::new(ssa, &self.behaviors, cx.ctx());
            let v = ssa.op(a).results()[0];
            if ssa.value(v).uses().iter().any(|u| ssa.op(u.op).is::<memref::DeallocOp>()) || !self.has_scope(ssa, cx.ctx(), &h, a, v) {
                continue;
            }
            // 同操作数、同属性的 alloca 换掉原分配
            let alloca = memref::AllocaOp {
                dynamic_sizes: alloc.dynamic_sizes.clone(),
                symbol_operands: alloc.symbol_operands.clone(),
                alignment: alloc.alignment.clone(),
                memref: alloc.memref.clone(),
                ..Default::default()
            };
            let attrs = ssa.op(a).data().attrs().to_vec();
            let loc = ssa.op(a).data().loc();
            let Ok(new) = ssa.op_mut(a).rewrite(&alloca, cx.dialects().kind_of("memref.alloca")) else { continue };
            ssa.op_mut(new).edit(|o, _| *o.attrs_mut() = attrs);
            ssa.op_mut(new).edit(|o, _| o.set_loc(loc));
        }
        Ok(())
    }
}

impl PromoteBuffersToStack {
    /// 上游 `hasAllocationScope`
    fn has_scope(&self, ssa: &StaticSingleAssignment<'_>, ctx: &mlircontext::Context, h: &BufferAliases<'_, '_>, a: OpId, v: ValueId) -> bool {
        let aliases = h.aliases(v);
        let mut block = ssa.op(a).parent_block();
        while let Some(b) = block {
            let Some(region) = ssa.block(b).parent() else { return false };
            let Some(parent) = ssa.region(region).parent() else { return false };
            if ctx.has_trait(ssa.op(parent).data(), Traits::AUTOMATIC_ALLOCATION_SCOPE) && !Self::leaves(ssa, ctx, region, &aliases) {
                return true;
            }
            if h.sequential_loop(parent) || ssa.op(parent).is::<scf::ParallelOp>() || ssa.op(parent).is::<scf::ForallOp>() || !h.known_control_flow(parent) {
                return false;
            }
            block = ssa.op(parent).parent_block();
        }
        false
    }

    /// 别名经 `region` 里的 region 终结符（返回一类、`scf.condition`）传出去（上游 `leavesAllocationScope`）
    fn leaves(ssa: &StaticSingleAssignment<'_>, ctx: &mlircontext::Context, region: mlircontext::RegionId, aliases: &[ValueId]) -> bool {
        aliases.iter().any(|&x| {
            ssa.value(x).uses().iter().any(|u| {
                let user = ssa.op(u.op);
                let terminator = ctx.has_trait(user.data(), Traits::RETURN_LIKE) || user.is::<scf::ConditionOp>();
                terminator && user.parent_block().and_then(|b| ssa.block(b).parent()) == Some(region)
            })
        })
    }
}
