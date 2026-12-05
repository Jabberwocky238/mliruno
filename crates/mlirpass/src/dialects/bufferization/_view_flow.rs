//! What the buffer passes share (upstream `BufferViewFlowAnalysis`, `memref::findDealloc`,
//! `BufferUtils`): which values a buffer may flow into, the op freeing it, and the scopes and
//! loops it sits in

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Contains, EffectKind, EffectOn, Effects, OpId, RegionId, ValueId, SSA};
use mlirformat::{arith, func, memref, scf, Point};

/// The interfaces and ops the analyses read
pub(crate) trait ViewFlowRegistry<'a>:
    mlirformat::Registry<'a> + mlirformat::ViewLikeOpInterfaceOps<'a> + mlirformat::BranchOpInterfaceOps<'a> + mlirformat::RegionBranchOpInterfaceOps<'a> + mlirformat::RegionBranchTerminatorOpInterfaceOps<'a> + mlirformat::LoopLikeOpInterfaceOps<'a> + Contains<arith::Select<'a>> + Contains<func::Call<'a>> + Contains<func::FuncOp<'a>> + Contains<memref::ReallocOp<'a>> + Contains<scf::While<'a>>
{
}

impl<'a, O> ViewFlowRegistry<'a> for O where
    O: mlirformat::Registry<'a> + mlirformat::ViewLikeOpInterfaceOps<'a> + mlirformat::BranchOpInterfaceOps<'a> + mlirformat::RegionBranchOpInterfaceOps<'a> + mlirformat::RegionBranchTerminatorOpInterfaceOps<'a> + mlirformat::LoopLikeOpInterfaceOps<'a> + Contains<arith::Select<'a>> + Contains<func::Call<'a>> + Contains<func::FuncOp<'a>> + Contains<memref::ReallocOp<'a>> + Contains<scf::While<'a>>
{
}

/// Which values each value may flow into (its views, the block arguments and region inputs it
/// is passed to, a select's or call's results)
pub(crate) struct ViewFlow {
    deps: BTreeMap<ValueId, BTreeSet<ValueId>>,
    /// the reverse of `deps`
    rev: BTreeMap<ValueId, BTreeSet<ValueId>>,
    /// the buffers that may be where a value comes from (upstream's terminal buffers: results and
    /// region arguments of ops whose flow is not known, calls, reallocs)
    terminals: BTreeSet<ValueId>,
}

impl ViewFlow {
    pub(crate) fn new<'a, O: ViewFlowRegistry<'a>>(ssa: &SSA<'a, O>, root: OpId) -> Self {
        let mut f = Self { deps: BTreeMap::new(), rev: BTreeMap::new(), terminals: BTreeSet::new() };
        for op in ssa.preorder(root) {
            if ssa.get::<arith::Select<'a>>(op).is_some() {
                let r = ssa.result(op, 0);
                f.add(ssa.operand(op, 1), r);
                f.add(ssa.operand(op, 2), r);
            } else if let Some(s) = mlirformat::view_source(ssa, op) {
                if let Some(&r) = ssa.results(op).first() {
                    f.add(s, r);
                }
            } else if !ssa.successors(op).is_empty() {
                for (i, succ) in ssa.successors(op).iter().enumerate() {
                    let Some(so) = mlirformat::successor_operands(ssa, op, i as u32) else { continue };
                    let vals = ssa.operands(op).get(so.operands.clone()).unwrap_or_default();
                    for (v, a) in vals.iter().zip(ssa.args(*succ).iter().skip(so.produced)) {
                        f.add(*v, *a);
                    }
                }
            } else if mlirformat::is_region_branch_op(ssa, op) {
                let mut points = vec![Point::Parent];
                for r in ssa.regions(op) {
                    for b in ssa.blocks(*r) {
                        if let Some(t) = ssa.last_op(*b).filter(|t| mlirformat::is_region_branch_terminator(ssa, *t)) {
                            points.push(Point::Terminator(t));
                        }
                    }
                }
                for point in points {
                    for succ in mlirformat::successor_regions(ssa, op, point).unwrap_or_default() {
                        let inputs = mlirformat::successor_inputs(ssa, op, succ).unwrap_or_default();
                        let operands: Vec<ValueId> = match point {
                            Point::Parent => mlirformat::entry_successor_operands(ssa, op, succ).unwrap_or_default(),
                            Point::Terminator(t) => mlirformat::terminator_successor_operands(ssa, t, succ).unwrap_or_default().into_iter().map(|(o, i)| ssa.operand(o, i)).collect(),
                        };
                        for (v, i) in operands.into_iter().zip(inputs) {
                            f.add(v, i);
                        }
                    }
                }
            } else if ssa.get::<memref::ReallocOp<'a>>(op).is_some() {
                let r = ssa.result(op, 0);
                f.add(ssa.operand(op, 0), r);
                f.terminals.insert(r);
            } else if mlirformat::is_region_branch_terminator(ssa, op) {
            } else if ssa.get::<func::Call<'a>>(op).is_some() {
                f.terminal_values(ssa, op);
                for v in ssa.operands(op) {
                    for r in ssa.results(op) {
                        f.add(*v, *r);
                    }
                }
            } else {
                f.terminal_values(ssa, op);
            }
        }
        f
    }

    fn add(&mut self, from: ValueId, to: ValueId) {
        self.deps.entry(from).or_default().insert(to);
        self.rev.entry(to).or_default().insert(from);
    }

    /// upstream's `populateTerminalValues`: `op`'s memref results and region arguments
    fn terminal_values<'a, O: ViewFlowRegistry<'a>>(&mut self, ssa: &SSA<'a, O>, op: OpId) {
        let memref = |v: &ValueId| matches!(ssa.value_type(*v), mlircontext::Type::Shaped(s) if s.kind == mlircontext::ShapedKind::MemRef);
        self.terminals.extend(ssa.results(op).iter().filter(|v| memref(v)));
        for r in ssa.regions(op) {
            for b in ssa.blocks(*r) {
                self.terminals.extend(ssa.args(*b).iter().filter(|v| memref(v)));
            }
        }
    }

    /// `v` and every value that may flow into it (upstream's `resolveReverse`)
    pub(crate) fn resolve_reverse(&self, v: ValueId) -> BTreeSet<ValueId> {
        let mut out = BTreeSet::new();
        let mut queue = vec![v];
        while let Some(x) = queue.pop() {
            if out.insert(x)
                && let Some(ds) = self.rev.get(&x)
            {
                queue.extend(ds.iter().copied());
            }
        }
        out
    }

    /// upstream's `mayBeTerminalBuffer`
    pub(crate) fn may_be_terminal(&self, v: ValueId) -> bool {
        self.terminals.contains(&v)
    }

    /// `v` and every value it may flow into
    pub(crate) fn resolve(&self, v: ValueId) -> BTreeSet<ValueId> {
        let mut out = BTreeSet::new();
        let mut queue = vec![v];
        while let Some(x) = queue.pop() {
            if out.insert(x)
                && let Some(ds) = self.deps.get(&x)
            {
                queue.extend(ds.iter().copied());
            }
        }
        out
    }
}

/// The values `op` allocates on the heap (an allocate effect on a result, of a resource other
/// than the automatic allocation scope's)
pub(crate) fn heap_allocations<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Vec<ValueId> {
    let Effects::Known(es) = ssa.spec(op).traits.effects else { return Vec::new() };
    es.iter()
        .filter(|e| e.kind == EffectKind::Allocate && e.resource != "AutomaticAllocationScopeResource")
        .filter_map(|e| match e.on {
            EffectOn::Result(i) => ssa.results(op).get(i as usize).copied(),
            _ => None,
        })
        .collect()
}

/// Whether `op` frees `v` (an effect of kind free on it; `None`: anything)
pub(crate) fn frees<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId, v: Option<ValueId>) -> bool {
    let Effects::Known(es) = ssa.spec(op).traits.effects else { return false };
    es.iter().any(|e| {
        e.kind == EffectKind::Free
            && match (v, e.on) {
                (None, _) => true,
                (Some(v), EffectOn::Operand(i)) => ssa.operands(op).get(i as usize) == Some(&v),
                (Some(v), EffectOn::Result(i)) => ssa.results(op).get(i as usize) == Some(&v),
                (Some(_), EffectOn::Op) => true,
            }
    })
}

/// The one op freeing `v` (`Some(None)`: none; `None`: several, or a realloc) (upstream
/// `memref::findDealloc`)
pub(crate) fn find_dealloc<'a, O: mlirformat::Registry<'a> + Contains<memref::ReallocOp<'a>>>(ssa: &SSA<'a, O>, v: ValueId) -> Option<Option<OpId>> {
    let mut dealloc = None;
    for u in ssa.uses(v) {
        if !frees(ssa, u.op, Some(v)) {
            continue;
        }
        if ssa.get::<memref::ReallocOp<'a>>(u.op).is_some() || dealloc.is_some() {
            return None;
        }
        dealloc = Some(u.op);
    }
    Some(dealloc)
}

/// Whether `op` is a loop: a `LoopLikeOpInterface` op or an `scf.while`
pub(crate) fn is_loop<'a, O: ViewFlowRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> bool {
    mlirformat::loop_like(ssa, op).is_some() || ssa.get::<scf::While<'a>>(op).is_some()
}

/// Whether control flow through `op` is known: a loop or a region branch op
pub(crate) fn known_control_flow<'a, O: ViewFlowRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> bool {
    mlirformat::loop_like(ssa, op).is_some() || mlirformat::is_region_branch_op(ssa, op)
}

/// The region `op` is in
pub(crate) fn region_of<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<RegionId> {
    ssa.parent_block(op).and_then(|b| ssa.block_parent(b))
}

/// upstream's `getViewBase`: the source of the views `value` is the destination of
pub(crate) fn view_base<'a, O: ViewFlowRegistry<'a>>(ssa: &SSA<'a, O>, mut value: ValueId) -> ValueId {
    while let Some(d) = ssa.defining_op(value) {
        let Some(src) = mlirformat::view_source(ssa, d) else { break };
        if ssa.results(d).first() != Some(&value) {
            break;
        }
        value = src;
    }
    value
}

/// Whether `v`'s defining op allocates it (an allocate effect on it, of any resource)
fn allocates<'a, O: ViewFlowRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> bool {
    let Some(op) = ssa.defining_op(v) else { return false };
    let Some(es) = crate::effects(ssa, op) else { return false };
    es.iter().any(|e| e.kind == EffectKind::Allocate && matches!(e.on, EffectOn::Result(i) if ssa.results(op).get(i as usize) == Some(&v)))
}

/// Whether `v` is an argument of a function's entry block
fn function_argument<'a, O: ViewFlowRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> bool {
    let mlircontext::Def::Arg(b, _) = ssa.def(v) else { return false };
    let Some(r) = ssa.block_parent(b) else { return false };
    let Some(parent) = ssa.region_parent(r) else { return false };
    ssa.get::<func::FuncOp<'a>>(parent).is_some() && ssa.blocks(r).first() == Some(&b)
}

/// upstream's `BufferOriginAnalysis::isSameAllocation`: whether `v1` and `v2` come from the same
/// allocation (`None`: not known)
pub(crate) fn same_allocation<'a, O: ViewFlowRegistry<'a>>(ssa: &SSA<'a, O>, flow: &ViewFlow, v1: ValueId, v2: ValueId) -> Option<bool> {
    let (v1, v2) = (view_base(ssa, v1), view_base(ssa, v2));
    if v1 == v2 {
        return Some(true);
    }
    let gather = |v: ValueId| {
        let mut terminal = BTreeSet::new();
        let (mut all_allocs, mut all_allocs_or_args) = (true, true);
        for o in flow.resolve_reverse(v) {
            let memref = matches!(ssa.value_type(o), mlircontext::Type::Shaped(s) if s.kind == mlircontext::ShapedKind::MemRef);
            if memref && flow.may_be_terminal(o) {
                terminal.insert(o);
                all_allocs &= allocates(ssa, o);
                all_allocs_or_args &= function_argument(ssa, o) || allocates(ssa, o);
            }
        }
        (terminal, all_allocs, all_allocs_or_args)
    };
    let (t1, a1, aa1) = gather(v1);
    let (t2, a2, aa2) = gather(v2);
    if t1.len() == 1 && t2.len() == 1 && t1 == t2 {
        return Some(true);
    }
    if t1.iter().any(|v| t2.contains(v)) {
        return None;
    }
    if (a1 && (a2 || aa2)) || ((a1 || aa1) && a2) {
        return Some(false);
    }
    None
}
