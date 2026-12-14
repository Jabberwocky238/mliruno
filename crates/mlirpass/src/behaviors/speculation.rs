//! 可推测执行与纯（上游 `isSpeculatable` / `isPure`，`SideEffectInterfaces.cpp` 及各 op 的 `getSpeculatability`）。

use mlircontext::{Attribute, Const, Context, MemRefType, OpId, Traits, ValueId};
use mlirformat::{Dialects, SsaCfg};

use crate::alias::MemEffects;

use super::Behaviors;

/// 借用一份行为表判断 op 能否推测执行
pub(crate) struct Speculation<'b> {
    behaviors: &'b Behaviors,
}

impl<'b> Speculation<'b> {
    pub(super) fn new(behaviors: &'b Behaviors) -> Self {
        Self { behaviors }
    }

    /// 上游 `isPure`：可推测执行且没有内存副作用
    pub(crate) fn pure(&self, ctx: &Context, dialects: &Dialects, ssa: &SsaCfg<'_>, o: OpId) -> bool {
        self.speculatable(ctx, ssa, o) && dialects.is_free(ctx, ssa, o)
    }

    /// 上游 `isSpeculatable`
    pub(crate) fn speculatable(&self, ctx: &Context, ssa: &SsaCfg<'_>, o: OpId) -> bool {
        let op = ssa.op(o).data();
        if ctx.has_trait(op, Traits::ALWAYS_SPECULATABLE_IMPL_TRAIT) {
            return true;
        }
        if ctx.has_trait(op, Traits::RECURSIVELY_SPECULATABLE_IMPL_TRAIT) {
            return self.region_speculatable(ctx, ssa, o);
        }
        let constant = |i: usize| ssa.op(o).operands().get(i).and_then(|&v| ssa.value(v).defining_op()).and_then(|d| self.behaviors.fold().constant_value(ctx, ssa, d)).and_then(|k| int_of(&k));
        match &**op.name() {
            // 除数（第二个操作数）是非零常量；有符号除法还不能是 -1（上游用整数范围分析，这里只认常量）
            "arith.divui" | "arith.ceildivui" | "arith.remui" | "llvm.udiv" => constant(1).is_some_and(|n| n != 0),
            "arith.divsi" | "arith.ceildivsi" | "llvm.sdiv" => constant(1).is_some_and(|n| n != 0 && n != -1),
            "arith.remsi" => constant(1).is_some_and(|n| n != 0),
            // 步长为 1 的循环一定会结束：可递归推测
            "affine.for" => op.prop("step").and_then(|a| a.value.as_ref()).and_then(int_of) == Some(1) && self.region_speculatable(ctx, ssa, o),
            "scf.for" => constant(2) == Some(1) && self.region_speculatable(ctx, ssa, o),
            // 下标是常量且小于有秩源的秩
            "memref.dim" | "tensor.dim" => {
                let rank = ssa.op(o).operands().first().and_then(|&v| ssa.value(v).ty().shape().map(<[_]>::len));
                matches!((constant(1), rank), (Some(i), Some(r)) if i >= 0 && (i as usize) < r)
            }
            // 纯张量语义（不涉及 memref）的 vector 读写可推测
            "vector.transfer_read" | "vector.transfer_write" => tensor_semantics(ssa, o),
            // pack / unpack：纯张量语义，且分块都是常量、相关维静态（这里要求没有动态分块、形状全静态）；
            // pack 带填充值时直接可推测
            "linalg.pack" => tensor_semantics(ssa, o) && (op.operand_group(2).len() == 1 || (op.operand_group(3).is_empty() && all_static(ssa, o))),
            "linalg.unpack" => tensor_semantics(ssa, o) && op.operand_group(2).is_empty() && all_static(ssa, o),
            // first_active_lane 依赖活跃 lane，跨控制流挪动会变；specific_lane 可推测
            "gpu.subgroup_broadcast" => ssa.op(o).get::<mlirformat::dialects::gpu::SubgroupBroadcastOp>().is_some_and(|b| alloc::format!("{}", b.broadcast_type).contains("specific_lane")),
            "linalg.index" | "linalg.yield" => false,
            // 其余 linalg 结构化 op：纯张量语义时可递归推测
            n if n.starts_with("linalg.") => tensor_semantics(ssa, o) && self.region_speculatable(ctx, ssa, o),
            _ => false,
        }
    }

    /// 各 region 顶层的 op 都可推测
    fn region_speculatable(&self, ctx: &Context, ssa: &SsaCfg<'_>, o: OpId) -> bool {
        ssa.op(o).regions().iter().all(|&r| ssa.region(r).blocks().iter().all(|&b| ssa.block(b).ops().all(|x| self.speculatable(ctx, ssa, x))))
    }
}

/// 操作数、结果里都没有 memref（上游 `hasPureTensorSemantics`）
fn tensor_semantics(ssa: &SsaCfg<'_>, o: OpId) -> bool {
    let memref = |v: &ValueId| MemRefType::try_from(ssa.value(*v).ty()).is_ok();
    !ssa.op(o).operands().iter().any(memref) && !ssa.op(o).results().iter().any(memref)
}

/// 张量操作数、结果的形状都是静态的
fn all_static(ssa: &SsaCfg<'_>, o: OpId) -> bool {
    ssa.op(o).operands().iter().chain(ssa.op(o).results()).all(|&v| {
        let ty = ssa.value(v).ty();
        ty.shaped().is_none() || ty.shape().is_some_and(|d| d.iter().all(|x| matches!(x, mlircontext::Dim::Static(_))))
    })
}

/// 整数常量（标量或 splat）的有符号值
fn int_of(a: &Attribute<'_>) -> Option<i128> {
    let k = Const::try_from(a).ok()?;
    let v = *k.values.first()?;
    if k.values.iter().any(|x| *x != v) {
        return None;
    }
    Some(v.int()?.signed())
}
