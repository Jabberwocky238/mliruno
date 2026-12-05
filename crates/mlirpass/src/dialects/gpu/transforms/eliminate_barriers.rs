//! `gpu-eliminate-barriers` (upstream `EliminateBarriers.cpp`): a workgroup `gpu.barrier` goes
//! where the memory effects before it (up to the barriers before) and after it (up to the
//! barriers after) cannot conflict
//!
//! Views and casts are seen through mlirformat's `ViewLikeOpInterface` / `CastOpInterface`; a
//! function is an op with a `function_type` (FunctionOpInterface is not dispatched yet), its
//! argument attributes its `arg_attrs`.

use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, Def, EffectKind, EffectOn, Effects, Error, OpId, ShapedKind, Type, ValueId, SSA};
use mlirformat::{gpu, memref, scf, vector};
use moremath::Executor;

use crate::pass::{Options, Pass};
use crate::rewrite::{apply_greedily, Folding, GreedyConfig, Pattern, Rewriter, Rewrites, Selection};

/// The ops the pattern looks at
pub(crate) trait BarrierRegistry<'a>:
    mlirformat::Registry<'a> + mlirformat::ViewLikeOpInterfaceOps<'a> + mlirformat::CastOpInterfaceOps<'a> + Contains<gpu::BarrierOp<'a>> + Contains<gpu::Func<'a>> + Contains<gpu::LaunchOp<'a>> + Contains<scf::If<'a>> + Contains<scf::For<'a>> + Contains<memref::AllocaScopeOp<'a>> + Contains<memref::TransposeOp<'a>> + Contains<memref::GetGlobalOp<'a>> + Contains<memref::AllocOp<'a>> + Contains<memref::AllocaOp<'a>> + Contains<memref::StoreOp<'a>> + Contains<memref::DeallocOp<'a>> + Contains<vector::TransferWriteOp<'a>> + Contains<vector::StoreOp<'a>> + Contains<vector::MaskedStoreOp<'a>>
{
}

impl<'a, O> BarrierRegistry<'a> for O where
    O: mlirformat::Registry<'a> + mlirformat::ViewLikeOpInterfaceOps<'a> + mlirformat::CastOpInterfaceOps<'a> + Contains<gpu::BarrierOp<'a>> + Contains<gpu::Func<'a>> + Contains<gpu::LaunchOp<'a>> + Contains<scf::If<'a>> + Contains<scf::For<'a>> + Contains<memref::AllocaScopeOp<'a>> + Contains<memref::TransposeOp<'a>> + Contains<memref::GetGlobalOp<'a>> + Contains<memref::AllocOp<'a>> + Contains<memref::AllocaOp<'a>> + Contains<memref::StoreOp<'a>> + Contains<memref::DeallocOp<'a>> + Contains<vector::TransferWriteOp<'a>> + Contains<vector::StoreOp<'a>> + Contains<vector::MaskedStoreOp<'a>>
{
}

/// An effect, on a value where it says one
#[derive(Clone, Copy)]
struct Instance {
    kind: EffectKind,
    value: Option<ValueId>,
    resource: &'static str,
}

/// Every effect, on no value
fn all_effects(effects: &mut Vec<Instance>) {
    for kind in [EffectKind::Read, EffectKind::Write, EffectKind::Allocate, EffectKind::Free] {
        effects.push(Instance { kind, value: None, resource: "" });
    }
}

struct Barriers<'s, 'b, 'a, O> {
    b: &'b SSA<'a, O>,
    fenced: Option<&'s [Attribute<'a>]>,
}

impl<'a, O: BarrierRegistry<'a>> Barriers<'_, '_, 'a, O> {
    fn prop(&self, op: OpId, name: &str) -> Option<Attribute<'a>> {
        mlirformat::Registry::prop(self.b.op(op), name)
    }

    fn is_function(&self, op: OpId) -> bool {
        self.prop(op, "function_type").is_some()
    }

    /// The effects `op` has itself, on values (`None`: not known)
    fn local_effects(&self, op: OpId) -> Option<Vec<Instance>> {
        let Effects::Known(es) = self.b.spec(op).traits.effects else { return None };
        Some(
            es.iter()
                .map(|e| Instance {
                    kind: e.kind,
                    value: match e.on {
                        EffectOn::Op => None,
                        EffectOn::Operand(i) => self.b.operands(op).get(i as usize).copied(),
                        EffectOn::Result(i) => self.b.results(op).get(i as usize).copied(),
                    },
                    resource: e.resource,
                })
                .collect(),
        )
    }

    /// `isParallelRegionBoundary`
    fn boundary(&self, op: OpId) -> bool {
        self.b.attrs(op).iter().any(|a| &*a.name == "__parallel_region_boundary_for_test") || self.b.get::<gpu::Func<'a>>(op).is_some() || self.b.get::<gpu::LaunchOp<'a>>(op).is_some()
    }

    /// `hasSingleExecutionBody`
    fn single_execution(&self, op: OpId) -> bool {
        self.is_function(op) || self.b.get::<scf::If<'a>>(op).is_some() || self.b.get::<memref::AllocaScopeOp<'a>>(op).is_some()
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
        match self.b.value_type(v) {
            Type::Shaped(s) if s.kind == ShapedKind::MemRef => self.potentially_fenced(s.memory_space()),
            _ => true,
        }
    }

    fn view_source(&self, v: ValueId) -> Option<ValueId> {
        mlirformat::view_source(self.b, self.b.defining_op(v)?)
    }

    /// `effectMightAffectAddressSpaces`
    fn might_affect(&self, e: &Instance) -> bool {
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
        let Some(barrier) = self.b.get::<gpu::BarrierOp<'a>>(op) else { return false };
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
    fn collect(&self, op: OpId, effects: &mut Vec<Instance>) -> bool {
        if self.b.get::<gpu::BarrierOp<'a>>(op).is_some() {
            return true;
        }
        let recursive = self.b.spec(op).traits.set.has_recursive_memory_effects;
        if !recursive && let Some(local) = self.local_effects(op) {
            effects.extend(local.into_iter().filter(|e| self.might_affect(e)));
            return true;
        }
        if recursive {
            if let Some(local) = self.local_effects(op) {
                effects.extend(local.into_iter().filter(|e| self.might_affect(e)));
            }
            for r in self.b.regions(op) {
                for blk in self.b.blocks(*r) {
                    for inner in self.b.block_ops(*blk) {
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

    fn walk_parent(&self, parent: OpId, effects: &mut Vec<Instance>) -> bool {
        if self.single_execution(parent) {
            return true;
        }
        for o in self.b.postorder(parent) {
            if !self.collect(o, effects) {
                return false;
            }
        }
        true
    }

    fn in_block(&self, op: OpId, effects: &mut Vec<Instance>, stop: bool, forward: bool) -> bool {
        let step = |o: OpId| if forward { self.b.next_op(o) } else { self.b.prev_op(o) };
        let mut it = step(op);
        while let Some(o) = it {
            if self.common_barrier(o) {
                if stop {
                    return true;
                }
            } else if !self.collect(o, effects) {
                return false;
            }
            it = step(o);
        }
        true
    }

    /// `getEffectsBefore` / `getEffectsAfter`
    fn around(&self, op: OpId, effects: &mut Vec<Instance>, stop: bool, forward: bool) -> bool {
        let Some(blk) = self.b.parent_block(op) else { return true };
        if let Some(r) = self.b.block_parent(blk)
            && self.b.blocks(r).len() != 1
        {
            all_effects(effects);
            return false;
        }
        self.in_block(op, effects, stop, forward);
        let Some(parent) = self.b.parent_op(op) else { return true };
        if self.boundary(parent) {
            return true;
        }
        if !self.b.spec(parent).traits.set.is_isolated_from_above && !self.around(parent, effects, stop, forward) {
            return false;
        }
        if self.b.get::<scf::For<'a>>(parent).is_some() {
            if !forward {
                let Some(t) = self.b.last_op(blk) else { return true };
                return self.in_block(t, effects, true, false);
            }
            let Some(front) = self.b.first_op(blk) else { return true };
            if self.common_barrier(front) {
                return true;
            }
            let exact = self.collect(front, effects);
            return self.in_block(front, effects, true, true) && exact;
        }
        self.walk_parent(parent, effects)
    }

    fn transpose_source(&self, op: OpId) -> Option<ValueId> {
        self.b.get::<memref::TransposeOp<'a>>(op).map(|_| self.b.operand(op, 0))
    }

    /// `getBase`
    fn base(&self, mut v: ValueId) -> ValueId {
        while let Some(d) = self.b.defining_op(v) {
            match mlirformat::view_source(self.b, d).or_else(|| self.transpose_source(d)) {
                Some(s) => v = s,
                None => break,
            }
        }
        v
    }

    fn function_arg(&self, v: ValueId) -> Option<(OpId, usize)> {
        let Def::Arg(blk, i) = self.b.def(v) else { return None };
        let f = self.b.block_parent_op(blk)?;
        self.is_function(f).then_some((f, i as usize))
    }

    fn noalias_arg(&self, v: ValueId) -> bool {
        let Some((f, i)) = self.function_arg(v) else { return false };
        match self.prop(f, "arg_attrs") {
            Some(Attribute::Array(ds)) => matches!(ds.get(i), Some(Attribute::Dict(d)) if d.iter().any(|a| &*a.name == "llvm.noalias")),
            _ => false,
        }
    }

    fn global_name(&self, v: ValueId) -> Option<Attribute<'a>> {
        let d = self.b.defining_op(v)?;
        self.b.get::<memref::GetGlobalOp<'a>>(d).map(|g| g.name.clone())
    }

    /// `producesDistinctBase`
    fn distinct(&self, v: ValueId) -> bool {
        self.b.defining_op(v).is_some_and(|d| self.b.get::<memref::AllocOp<'a>>(d).is_some() || self.b.get::<memref::AllocaOp<'a>>(d).is_some())
    }

    /// `propagatesCapture`
    fn propagates(&self, op: OpId) -> Option<ValueId> {
        if let Some(s) = mlirformat::view_source(self.b, op) {
            return Some(s);
        }
        if mlirformat::is_cast_op(self.b, op) {
            return self.b.operands(op).first().copied();
        }
        self.transpose_source(op)
    }

    /// `getKnownCapturingStatus`
    fn capturing(&self, op: OpId, v: ValueId) -> Option<bool> {
        if self.b.get::<memref::StoreOp<'a>>(op).is_some() {
            return Some(memref::StoreOp::parts(self.b, op).value == v);
        }
        if self.b.get::<vector::TransferWriteOp<'a>>(op).is_some() {
            return Some(vector::TransferWriteOp::parts(self.b, op).value_to_store == v);
        }
        if self.b.get::<vector::StoreOp<'a>>(op).is_some() {
            return Some(vector::StoreOp::parts(self.b, op).value_to_store == v);
        }
        if self.b.get::<vector::MaskedStoreOp<'a>>(op).is_some() {
            return Some(vector::MaskedStoreOp::parts(self.b, op).value_to_store == v);
        }
        if self.b.get::<memref::DeallocOp<'a>>(op).is_some() {
            return Some(false);
        }
        None
    }

    /// `maybeCaptured`
    fn maybe_captured(&self, v: ValueId) -> bool {
        let mut todo = vec![v];
        while let Some(v) = todo.pop() {
            for u in self.b.uses(v).iter().map(|u| u.op) {
                if self.local_effects(u).is_some_and(|es| es.iter().all(|e| e.kind == EffectKind::Read)) {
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
        let (g1, g2) = (self.global_name(first), self.global_name(second));
        if let (Some(a), Some(b)) = (&g1, &g2) {
            return a == b;
        }
        if self.noalias_arg(first) && self.noalias_arg(second) {
            return false;
        }
        let distinct = [self.distinct(first), self.distinct(second)];
        let global = [g1.is_some(), g2.is_some()];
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

    fn may_alias(&self, a: &Instance, b: &Instance) -> bool {
        if a.resource != b.resource && !a.resource.is_empty() && !b.resource.is_empty() {
            return false;
        }
        match (a.value, b.value) {
            (Some(x), Some(y)) => self.may_alias_values(x, y),
            _ => true,
        }
    }

    /// `haveConflictingEffects`
    fn conflicting(&self, before: &[Instance], after: &[Instance]) -> bool {
        for x in before {
            for y in after {
                if !self.may_alias(x, y) || (x.kind == EffectKind::Read && y.kind == EffectKind::Read) || x.kind == EffectKind::Allocate || y.kind == EffectKind::Allocate || x.kind == EffectKind::Free {
                    continue;
                }
                return true;
            }
        }
        false
    }
}

/// `BarrierElimination`
pub struct BarrierElimination;

impl<'a, O: BarrierRegistry<'a>> Pattern<'a, O> for BarrierElimination {
    const NAME: &'static str = "BarrierElimination";

    fn matches(op: &O) -> bool {
        Contains::<gpu::BarrierOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(barrier) = b.get::<gpu::BarrierOp<'a>>(op) else { return false };
        if !b.operands(op).is_empty() || barrier.scope.as_ref().is_some_and(|s| alloc::format!("{s}") != "#gpu.barrier_scope<workgroup>") {
            return false;
        }
        let spaces: Option<Vec<Attribute<'a>>> = match &barrier.address_spaces {
            Some(Attribute::Array(xs)) => Some(xs.clone()),
            _ => None,
        };
        if spaces.as_ref().is_some_and(Vec::is_empty) {
            return false;
        }
        let x = Barriers { b, fenced: spaces.as_deref() };
        let (mut before, mut after) = (Vec::new(), Vec::new());
        x.around(op, &mut before, true, false);
        x.around(op, &mut after, true, true);
        if x.conflicting(&before, &after) {
            return false;
        }
        rw.erase_op(op);
        true
    }
}

/// `gpu-eliminate-barriers`, on any op: the pattern greedily in its regions
pub struct GpuEliminateBarriers;

impl<'a, O: Rewrites<'a> + BarrierRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for GpuEliminateBarriers {
    const NAME: &'static str = "gpu-eliminate-barriers";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let patterns: Selection<'a, O, (BarrierElimination, ())> = Selection::all();
        let _ = apply_greedily::<O, _, Folding>(ssa, op, &patterns, &GreedyConfig::default());
        Ok(())
    }
}
