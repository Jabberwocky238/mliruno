//! EliminateBarriers.cpp: a workgroup barrier is erased when the memory effects before it (up to
//! the barriers before) and after it (up to the barriers after) cannot conflict

use alloc::vec;
use alloc::vec::Vec;

use mlirformat::interfaces::cast_interfaces::CastOpInterface;
use mlirformat::interfaces::function_interfaces::FunctionOpInterface;
use mlirformat::interfaces::types::EffectInstance;
use mlirformat::interfaces::view_like_interface::ViewLikeOpInterface;
use mlirformat::{gpu, gpu_hand, memref, scf_hand, vector, Attribute, EffectKind, Trait, Type};

use crate::{Body, BodyCx, Def, OpId, ValueId};

/// The address spaces a barrier fences: `None` for all
type Fenced<'s, 'a> = Option<&'s [Attribute<'a>]>;

pub struct GpuBarrierElimination;

#[crate::patterns]
impl GpuBarrierElimination {
    /// `BarrierElimination`
    #[rewrite(gpu::BarrierOp)]
    fn barrier_elimination<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, barrier: gpu::BarrierOp<'a>) -> bool {
        if !barrier.named_barrier.is_empty() {
            return false;
        }
        if barrier.scope.as_ref().is_some_and(|s| alloc::format!("{s}") != "#gpu.barrier_scope<workgroup>") {
            return false;
        }
        let spaces: Option<Vec<Attribute<'a>>> = match &barrier.address_spaces {
            Some(Attribute::Array(xs)) => Some(xs.clone()),
            _ => None,
        };
        if spaces.as_ref().is_some_and(|s| s.is_empty()) {
            return false;
        }
        let b = &*rw.body;
        let fenced = spaces.as_deref();
        let x = Barriers { b, fenced };
        let mut before = Vec::new();
        x.before(op, &mut before, true);
        let mut after = Vec::new();
        x.after(op, &mut after, true);
        if x.conflicting(&before, &after) {
            return false;
        }
        rw.erase_op(op);
        true
    }
}

/// Every effect, on no value
fn all_effects(effects: &mut Vec<EffectInstance>) {
    for k in [EffectKind::Read, EffectKind::Write, EffectKind::Allocate, EffectKind::Free] {
        effects.push(EffectInstance::on(k, None));
    }
}

struct Barriers<'s, 'b, 'a> {
    b: &'b Body<'a>,
    fenced: Fenced<'s, 'a>,
}

impl<'a> Barriers<'_, '_, 'a> {
    /// `isParallelRegionBoundary`
    fn boundary(&self, op: OpId) -> bool {
        self.b[op].get("__parallel_region_boundary_for_test").is_some() || self.b[op].is::<gpu_hand::Func>() || self.b[op].is::<gpu_hand::LaunchOp>()
    }

    /// `hasSingleExecutionBody`
    fn single_execution(&self, op: OpId) -> bool {
        self.b.implements::<dyn FunctionOpInterface<'static, BodyCx>>(op) || self.b[op].is::<scf_hand::If>() || self.b[op].is::<memref::AllocaScopeOp>()
    }

    /// `isAddressSpacePotentiallyFenced`
    fn potentially_fenced(&self, space: Option<&Attribute<'a>>) -> bool {
        let Some(fenced) = self.fenced else { return true };
        match space {
            Some(s) if alloc::format!("{s}").starts_with("#gpu.address_space<") => fenced.contains(s),
            _ => true,
        }
    }

    fn might_match(&self, v: ValueId) -> bool {
        match &self.b[v].ty {
            Type::Shaped(s) if s.kind == mlirformat::ShapedKind::MemRef => self.potentially_fenced(s.memory_space()),
            _ => true,
        }
    }

    fn view_source(&self, v: ValueId) -> Option<ValueId> {
        let d = self.b.def_op(v)?;
        Some(self.b.iface::<dyn ViewLikeOpInterface<'static, BodyCx>>(d)?.get_view_source(self.b, d))
    }

    /// `effectMightAffectAddressSpaces`
    fn might_affect(&self, e: &EffectInstance) -> bool {
        if self.fenced.is_none() {
            return true;
        }
        let Some(mut v) = e.value else { return true };
        if !self.might_match(v) {
            return false;
        }
        while let Some(s) = self.view_source(v) {
            v = s;
            if !self.might_match(v) {
                return false;
            }
        }
        true
    }

    /// `isBarrierWithCommonFencedMemory`
    fn common_barrier(&self, op: OpId) -> bool {
        let Some(barrier) = self.b[op].typed::<gpu::BarrierOp>() else { return false };
        let other = match &barrier.address_spaces {
            Some(Attribute::Array(xs)) => xs,
            _ => return true,
        };
        if other.is_empty() {
            return false;
        }
        match self.fenced {
            None => true,
            Some(f) => other.iter().any(|a| f.contains(a)),
        }
    }

    /// `collectEffects` (barriers ignored)
    fn collect(&self, op: OpId, effects: &mut Vec<EffectInstance>) -> bool {
        if self.b[op].is::<gpu::BarrierOp>() {
            return true;
        }
        if let Some(local) = self.b.effects_of(op) {
            effects.extend(local.into_iter().filter(|e| self.might_affect(e)));
            return true;
        }
        if self.b.has(op, Trait::HasRecursiveMemoryEffects) {
            for r in self.b[op].regions() {
                for blk in self.b[r].blocks.clone() {
                    for inner in self.b.block_ops(blk) {
                        if !self.collect(inner, effects) {
                            return false;
                        }
                    }
                }
            }
            return true;
        }
        all_effects(effects);
        false
    }

    fn walk_parent(&self, parent: OpId, effects: &mut Vec<EffectInstance>) -> bool {
        if self.single_execution(parent) {
            return true;
        }
        let mut ops = Vec::new();
        self.b.walk_post(parent, &mut |o| ops.push(o));
        for o in ops {
            if !self.collect(o, effects) {
                return false;
            }
        }
        true
    }

    /// `getEffectsBeforeInBlock`
    fn before_in_block(&self, op: OpId, effects: &mut Vec<EffectInstance>, stop: bool) -> bool {
        let mut it = self.b.prev_op(op);
        while let Some(o) = it {
            if self.common_barrier(o) {
                if stop {
                    return true;
                }
            } else if !self.collect(o, effects) {
                return false;
            }
            it = self.b.prev_op(o);
        }
        true
    }

    /// `getEffectsBefore`
    fn before(&self, op: OpId, effects: &mut Vec<EffectInstance>, stop: bool) -> bool {
        let Some(blk) = self.b[op].parent else { return true };
        if let Some(r) = self.b[blk].parent
            && self.b[r].blocks.len() != 1
        {
            all_effects(effects);
            return false;
        }
        self.before_in_block(op, effects, stop);
        let Some(parent) = self.b.parent_op(op) else { return true };
        if self.boundary(parent) {
            return true;
        }
        if !self.b.has(parent, Trait::IsIsolatedFromAbove) && !self.before(parent, effects, stop) {
            return false;
        }
        if self.b[parent].is::<scf_hand::For>() {
            let Some(t) = self.b.last_op(blk) else { return true };
            return self.before_in_block(t, effects, true);
        }
        self.walk_parent(parent, effects)
    }

    /// `getEffectsAfterInBlock`
    fn after_in_block(&self, op: OpId, effects: &mut Vec<EffectInstance>, stop: bool) -> bool {
        let mut it = self.b.next_op(op);
        while let Some(o) = it {
            if self.common_barrier(o) {
                if stop {
                    return true;
                }
            } else if !self.collect(o, effects) {
                return false;
            }
            it = self.b.next_op(o);
        }
        true
    }

    /// `getEffectsAfter`
    fn after(&self, op: OpId, effects: &mut Vec<EffectInstance>, stop: bool) -> bool {
        let Some(blk) = self.b[op].parent else { return true };
        if let Some(r) = self.b[blk].parent
            && self.b[r].blocks.len() != 1
        {
            all_effects(effects);
            return false;
        }
        self.after_in_block(op, effects, stop);
        let Some(parent) = self.b.parent_op(op) else { return true };
        if self.boundary(parent) {
            return true;
        }
        if !self.b.has(parent, Trait::IsIsolatedFromAbove) && !self.after(parent, effects, stop) {
            return false;
        }
        if self.b[parent].is::<scf_hand::For>() {
            let Some(front) = self.b.block_ops(blk).first().copied() else { return true };
            if self.common_barrier(front) {
                return true;
            }
            let exact = self.collect(front, effects);
            return self.after_in_block(front, effects, true) && exact;
        }
        self.walk_parent(parent, effects)
    }

    /// `getBase`
    fn base(&self, mut v: ValueId) -> ValueId {
        while let Some(d) = self.b.def_op(v) {
            if let Some(i) = self.b.iface::<dyn ViewLikeOpInterface<'static, BodyCx>>(d) {
                v = i.get_view_source(self.b, d);
                continue;
            }
            if let Some(t) = self.b[d].typed::<memref::TransposeOp>() {
                v = t.in_;
                continue;
            }
            break;
        }
        v
    }

    fn function_arg(&self, v: ValueId) -> Option<(OpId, usize)> {
        let Def::Arg(blk, i) = self.b[v].def else { return None };
        let f = self.b.block_owner(blk)?;
        self.b.implements::<dyn FunctionOpInterface<'static, BodyCx>>(f).then_some((f, i as usize))
    }

    fn noalias_arg(&self, v: ValueId) -> bool {
        let Some((f, i)) = self.function_arg(v) else { return false };
        let Some(iface) = self.b.iface::<dyn FunctionOpInterface<'static, BodyCx>>(f) else { return false };
        match iface.get_arg_attrs_attr(self.b, f) {
            Attribute::Array(ds) => matches!(ds.get(i), Some(Attribute::Dict(d)) if d.iter().any(|a| a.name == "llvm.noalias")),
            _ => false,
        }
    }

    fn global_name(&self, v: ValueId) -> Option<&Attribute<'a>> {
        let d = self.b.def_of::<memref::GetGlobalOp>(v)?;
        Some(&self.b[d].typed::<memref::GetGlobalOp>()?.name)
    }

    /// `producesDistinctBase`
    fn distinct(&self, v: ValueId) -> bool {
        self.b.def_op(v).is_some_and(|d| self.b[d].is::<memref::AllocOp>() || self.b[d].is::<memref::AllocaOp>())
    }

    /// `propagatesCapture`
    fn propagates(&self, op: OpId) -> Option<ValueId> {
        if let Some(i) = self.b.iface::<dyn ViewLikeOpInterface<'static, BodyCx>>(op) {
            return Some(i.get_view_source(self.b, op));
        }
        if self.b.implements::<dyn CastOpInterface<'static, BodyCx>>(op) {
            return self.b[op].operands().first().copied();
        }
        self.b[op].typed::<memref::TransposeOp>().map(|t| t.in_)
    }

    /// `getKnownCapturingStatus`
    fn capturing(&self, op: OpId, v: ValueId) -> Option<bool> {
        if let Some(s) = self.b[op].typed::<memref::StoreOp>() {
            return Some(s.value == v);
        }
        if let Some(s) = self.b[op].typed::<vector::TransferWriteOp>() {
            return Some(s.value_to_store == v);
        }
        if let Some(s) = self.b[op].typed::<vector::StoreOp>() {
            return Some(s.value_to_store == v);
        }
        if let Some(s) = self.b[op].typed::<vector::MaskedStoreOp>() {
            return Some(s.value_to_store == v);
        }
        if self.b[op].is::<memref::DeallocOp>() {
            return Some(false);
        }
        None
    }

    /// `maybeCaptured`
    fn maybe_captured(&self, v: ValueId) -> bool {
        let mut todo = vec![v];
        while let Some(v) = todo.pop() {
            for u in self.b[v].uses.iter().map(|u| u.op) {
                if let Some(effects) = self.b.effects_of(u)
                    && effects.iter().all(|e| e.kind == EffectKind::Read)
                {
                    continue;
                }
                if let Some(p) = self.propagates(u) {
                    todo.push(p);
                    continue;
                }
                if self.capturing(u, v) != Some(false) {
                    return true;
                }
            }
        }
        false
    }

    /// `mayAlias` of two values
    fn may_alias_values(&self, first: ValueId, second: ValueId) -> bool {
        let (first, second) = (self.base(first), self.base(second));
        if first == second {
            return true;
        }
        if let (Some(a), Some(b)) = (self.global_name(first), self.global_name(second)) {
            return a == b;
        }
        if self.noalias_arg(first) && self.noalias_arg(second) {
            return false;
        }
        let distinct = [self.distinct(first), self.distinct(second)];
        let global = [self.global_name(first).is_some(), self.global_name(second).is_some()];
        if (distinct[0] || global[0]) && (distinct[1] || global[1]) {
            return false;
        }
        let arg = [self.function_arg(first).is_some(), self.function_arg(second).is_some()];
        if (distinct[0] && arg[1]) || (distinct[1] && arg[0]) {
            return false;
        }
        if distinct[0] && !self.maybe_captured(first) {
            return false;
        }
        if distinct[1] && !self.maybe_captured(second) {
            return false;
        }
        true
    }

    /// `mayAlias` of two effects
    fn may_alias(&self, a: &EffectInstance, b: &EffectInstance) -> bool {
        if a.resource != b.resource {
            return false;
        }
        match (a.value, b.value) {
            (Some(x), Some(y)) => self.may_alias_values(x, y),
            _ => true,
        }
    }

    /// `haveConflictingEffects`
    fn conflicting(&self, before: &[EffectInstance], after: &[EffectInstance]) -> bool {
        for x in before {
            for y in after {
                if !self.may_alias(x, y) {
                    continue;
                }
                if x.kind == EffectKind::Read && y.kind == EffectKind::Read {
                    continue;
                }
                if x.kind == EffectKind::Allocate || y.kind == EffectKind::Allocate {
                    continue;
                }
                if x.kind == EffectKind::Free {
                    continue;
                }
                return true;
            }
        }
        false
    }
}
