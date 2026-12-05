//! `ownership-based-buffer-deallocation` (upstream `OwnershipBasedBufferDeallocation.cpp` and
//! `BufferDeallocationOpInterface.cpp`'s `DeallocationState`): each buffer a func.func allocates
//! gets an ownership indicator (an i1); at each return the buffers the block owns are freed by a
//! `bufferization.dealloc` of their base buffers and indicators, the returned ones retained (a
//! returned buffer of no guaranteed ownership cloned); option `private-function-dynamic-ownership`.
//!
//! The ops with regions of the RegionBranchOpInterface (scf.if / for / while / execute_region /
//! index_switch) get an i1 operand per memref they forward in and an i1 result per memref result
//! (the op remade with its parts), their region entry blocks an i1 argument per memref argument,
//! their terminators a dealloc and an i1 operand per memref they yield. Branches (cf.br, a block's
//! memref arguments given an i1 argument each) deallocate and retain what the successor keeps;
//! back edges are refused. The dialects' BufferDeallocationOpInterface implementations (cf.cond_br,
//! arith.select, gpu.terminator, scf.forall.in_parallel, scf.reduce.return) are the ops' own cases
//! here until the interface is dispatched

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Attribute, BlockId, Contains, Def, EffectKind, EffectOn, Effects, Error, FunctionType, OpId, Shaped, ShapedKind, Type, ValueId, SSA};
use mlirformat::Visibility;
use mlirformat::{arith, bufferization, cf, func, gpu, memref, scf, Point};
use moremath::Executor;

use super::_liveness::{value_block, Liveness};
use super::_view_flow::frees;
use crate::pass::{Options, Pass};
use crate::rewrite::Rewriter;
use crate::symbols::{find_symbol, is_symbol_table, visibility};

/// The ops the pass looks at or makes
pub(crate) trait OwnershipRegistry<'a>:
    mlirformat::Registry<'a> + mlirformat::RegionBranchOpInterfaceOps<'a> + mlirformat::BranchOpInterfaceOps<'a> + mlirformat::RegionBranchTerminatorOpInterfaceOps<'a> + mlirformat::CallOpInterfaceOps<'a> + Contains<scf::For<'a>> + Contains<scf::While<'a>> + Contains<scf::ExecuteRegion<'a>> + Contains<scf::IndexSwitch<'a>> + Contains<scf::ConditionOp<'a>> + Contains<cf::Br<'a>> + Contains<cf::CondBr<'a>> + Contains<arith::AndI<'a>> + Contains<arith::Select<'a>> + Contains<gpu::TerminatorOp<'a>> + Contains<scf::InParallelOp<'a>> + Contains<scf::ReduceReturnOp<'a>> + Contains<memref::ReinterpretCastOp<'a>> + Contains<func::FuncOp<'a>> + Contains<func::Return<'a>> + Contains<func::Call<'a>> + Contains<arith::Constant<'a>> + Contains<arith::XOrI<'a>> + Contains<bufferization::DeallocOp<'a>> + Contains<bufferization::CloneOp<'a>> + Contains<memref::ExtractStridedMetadataOp<'a>> + Contains<cf::Assert<'a>> + Contains<scf::If<'a>> + Contains<scf::YieldOp<'a>>
{
}

impl<'a, O> OwnershipRegistry<'a> for O where
    O: mlirformat::Registry<'a> + mlirformat::RegionBranchOpInterfaceOps<'a> + mlirformat::BranchOpInterfaceOps<'a> + mlirformat::RegionBranchTerminatorOpInterfaceOps<'a> + mlirformat::CallOpInterfaceOps<'a> + Contains<scf::For<'a>> + Contains<scf::While<'a>> + Contains<scf::ExecuteRegion<'a>> + Contains<scf::IndexSwitch<'a>> + Contains<scf::ConditionOp<'a>> + Contains<cf::Br<'a>> + Contains<cf::CondBr<'a>> + Contains<arith::AndI<'a>> + Contains<arith::Select<'a>> + Contains<gpu::TerminatorOp<'a>> + Contains<scf::InParallelOp<'a>> + Contains<scf::ReduceReturnOp<'a>> + Contains<memref::ReinterpretCastOp<'a>> + Contains<func::FuncOp<'a>> + Contains<func::Return<'a>> + Contains<func::Call<'a>> + Contains<arith::Constant<'a>> + Contains<arith::XOrI<'a>> + Contains<bufferization::DeallocOp<'a>> + Contains<bufferization::CloneOp<'a>> + Contains<memref::ExtractStridedMetadataOp<'a>> + Contains<cf::Assert<'a>> + Contains<scf::If<'a>> + Contains<scf::YieldOp<'a>>
{
}

/// upstream's `BufferizationDialect::kManualDeallocation`
const MANUAL_DEALLOCATION: &str = "bufferization.manual_deallocation";

fn is_memref(t: &Type<'_>) -> bool {
    matches!(t, Type::Shaped(s) if s.kind == ShapedKind::MemRef)
}

/// upstream's `Ownership`
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Ownership {
    Uninitialized,
    Unique(ValueId),
    Unknown,
}

/// upstream's `DeallocationState`
struct State {
    liveness: Liveness,
    ownership: BTreeMap<(ValueId, BlockId), Ownership>,
    to_dealloc: BTreeMap<BlockId, Vec<ValueId>>,
    mapping: BTreeMap<ValueId, ValueId>,
    /// the position of each op of the function (upstream's `ValueComparator` orders values by it)
    position: BTreeMap<OpId, usize>,
    private_dynamic: bool,
}

/// The integer value of `v` where an arith.constant makes it
fn constant_int<'a, O: OwnershipRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> Option<i128> {
    let d = ssa.defining_op(v)?;
    match &ssa.get::<arith::Constant<'a>>(d)?.value {
        Attribute::Bool(b) => Some(i128::from(*b)),
        a => a.int().ok(),
    }
}

impl State {
    /// upstream's `Ownership::getCombined` (`isEqualConstantIntOrValue`)
    fn combine<'a, O: OwnershipRegistry<'a>>(ssa: &SSA<'a, O>, a: Ownership, b: Ownership) -> Ownership {
        match (a, b) {
            (x, Ownership::Uninitialized) | (Ownership::Uninitialized, x) => x,
            (Ownership::Unique(x), Ownership::Unique(y)) if x == y || constant_int(ssa, x).is_some_and(|v| constant_int(ssa, y) == Some(v)) => a,
            _ => Ownership::Unknown,
        }
    }

    fn update<'a, O: OwnershipRegistry<'a>>(&mut self, ssa: &SSA<'a, O>, memref: ValueId, o: Ownership, block: Option<BlockId>) {
        let Some(b) = block.or_else(|| value_block(ssa, memref)) else { return };
        let old = self.ownership.get(&(memref, b)).copied().unwrap_or(Ownership::Uninitialized);
        self.ownership.insert((memref, b), Self::combine(ssa, old, o));
    }

    fn reset(&mut self, memrefs: &[ValueId], block: BlockId) {
        for m in memrefs {
            self.ownership.insert((*m, block), Ownership::Uninitialized);
        }
    }

    fn get(&self, memref: ValueId, block: Option<BlockId>) -> Ownership {
        block.and_then(|b| self.ownership.get(&(memref, b)).copied()).unwrap_or(Ownership::Uninitialized)
    }

    fn add(&mut self, memref: ValueId, block: Option<BlockId>) {
        if let Some(b) = block {
            self.to_dealloc.entry(b).or_default().push(memref);
        }
    }

    fn translate(&self, v: ValueId) -> ValueId {
        self.mapping.get(&v).copied().unwrap_or(v)
    }

    /// upstream's `ValueComparator`, as a sort key: arguments first by number, then results by
    /// their op's position and number
    fn key<'a, O: OwnershipRegistry<'a>>(&self, ssa: &SSA<'a, O>, v: ValueId) -> (u8, usize, u32) {
        match ssa.def(v) {
            Def::Arg(_, n) => (0, n as usize, 0),
            Def::Result(op, n) => (1, self.position.get(&op).copied().unwrap_or(usize::MAX), n),
            Def::Forward => (2, 0, 0),
        }
    }

    /// upstream's `getLiveMemrefsIn`
    fn live_memrefs_in<'a, O: OwnershipRegistry<'a>>(&self, ssa: &SSA<'a, O>, block: BlockId) -> Vec<ValueId> {
        let mut out: Vec<ValueId> = self.liveness.live_in(block).map(|v| self.translate(v)).filter(|v| is_memref(ssa.value_type(*v))).collect();
        out.sort_by_key(|v| self.key(ssa, *v));
        out
    }

    /// upstream's `getMemrefsToRetain` (no successor block: the live-out ones alone)
    fn to_retain<'a, O: OwnershipRegistry<'a>>(&self, ssa: &SSA<'a, O>, from: BlockId, to: Option<BlockId>, operands: &[ValueId]) -> Vec<ValueId> {
        let mut out: Vec<ValueId> = operands.iter().copied().filter(|v| is_memref(ssa.value_type(*v))).collect();
        let mut live: Vec<ValueId> = self.liveness.live_out(from).map(|v| self.translate(v)).filter(|v| is_memref(ssa.value_type(*v))).collect();
        if let Some(t) = to {
            let ins: Vec<ValueId> = self.liveness.live_in(t).map(|v| self.translate(v)).collect();
            live.retain(|v| ins.contains(v));
        }
        live.sort_by_key(|v| self.key(ssa, *v));
        live.dedup();
        out.extend(live);
        out
    }
}

/// `arith.constant true / false` at the insertion point
fn bool_value<'a, O: OwnershipRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, b: bool) -> ValueId {
    rw.put(arith::Constant { value: Attribute::Bool(b) }, arith::Constant::state(arith::ConstantParts { result: Type::I1 }, Vec::new(), None))
}

/// The same, at the start of `block` (upstream's builder at the block's beginning)
fn bool_at_start<'a, O: OwnershipRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, block: BlockId, b: bool) -> ValueId {
    rw.set_start(block);
    bool_value(rw, b)
}

/// The deallocation of one function
struct Dealloc<'s> {
    state: &'s mut State,
}

impl Dealloc<'_> {
    /// upstream's `getMemrefWithUniqueOwnership`
    fn unique_ownership<'a, O: OwnershipRegistry<'a>>(&mut self, rw: &mut Rewriter<'_, 'a, O>, memref: ValueId, block: BlockId) -> Result<(ValueId, ValueId), Error> {
        match self.state.ownership.get(&(memref, block)) {
            Some(Ownership::Unique(i)) => return Ok((memref, *i)),
            Some(_) => {}
            None => return Err(Error(String::from("Value must already have been registered in the ownership map"))),
        }
        let t = rw.ssa().value_type(memref).clone();
        let clone = rw.put(bufferization::CloneOp::default(), bufferization::CloneOp::state(bufferization::CloneOpParts { input: memref, input_ty: t.clone(), output: t }, Vec::new(), None));
        let cond = bool_value(rw, true);
        self.state.update(rw.ssa(), clone, Ownership::Unique(cond), None);
        let b = value_block(rw.ssa(), clone);
        self.state.add(clone, b);
        Ok((clone, cond))
    }

    /// upstream's `materializeUniqueOwnership` (no op of a BufferDeallocationOpInterface yet)
    fn materialize_unique<'a, O: OwnershipRegistry<'a>>(&mut self, rw: &mut Rewriter<'_, 'a, O>, memref: ValueId, block: BlockId) -> Result<(ValueId, ValueId), Error> {
        // arith.select's materializeUniqueOwnershipForMemref: a select of its operands' indicators
        let ssa = rw.ssa();
        if value_block(ssa, memref) == Some(block)
            && let Some(d) = ssa.defining_op(memref)
            && ssa.is::<arith::Select<'a>>(d)
        {
            let (c, t, f) = (ssa.operand(d, 0), ssa.operand(d, 1), ssa.operand(d, 2));
            if let (Ownership::Unique(ti), Ownership::Unique(fi)) = (self.state.get(t, Some(block)), self.state.get(f, Some(block))) {
                let ind = rw.put(arith::Select::default(), arith::Select::state(arith::SelectParts { condition: c, true_value: ti, false_value: fi, condition_ty: Type::I1, result: Type::I1 }, Vec::new(), None));
                return Ok((memref, ind));
            }
        }
        self.unique_ownership(rw, memref, block)
    }

    /// upstream's `materializeMemrefWithGuaranteedOwnership`: the memref, else a clone of it where
    /// its indicator is not known true
    fn guaranteed<'a, O: OwnershipRegistry<'a>>(&mut self, rw: &mut Rewriter<'_, 'a, O>, memref: ValueId, block: BlockId) -> Result<ValueId, Error> {
        let (m, cond) = self.materialize_unique(rw, memref, block)?;
        if constant_int(rw.ssa(), cond) == Some(1) {
            return Ok(m);
        }
        let t = rw.ssa().value_type(m).clone();
        let at = rw.ssa().defining_op(memref);
        let _ = at;
        // scf.if cond { yield m } else { yield clone(m) }
        let (then_r, else_r) = rw.modify(m_owner(rw.ssa(), m), |s| (s.create_region(), s.create_region()));
        let iff = rw.create(scf::If::default(), scf::If::state(scf::IfParts { condition: cond, then_region: then_r, else_region: else_r, condition_ty: Type::I1, results: vec![t.clone()] }, Vec::new(), None));
        let saved = iff;
        let tb = rw.create_block(then_r, &[]);
        rw.set_end(tb);
        rw.create(scf::YieldOp::default(), scf::YieldOp::state(scf::YieldOpParts { results: vec![m], results_ty: vec![t.clone()] }, Vec::new(), None));
        let eb = rw.create_block(else_r, &[]);
        rw.set_end(eb);
        let clone = rw.put(bufferization::CloneOp::default(), bufferization::CloneOp::state(bufferization::CloneOpParts { input: m, input_ty: t.clone(), output: t.clone() }, Vec::new(), None));
        rw.create(scf::YieldOp::default(), scf::YieldOp::state(scf::YieldOpParts { results: vec![clone], results_ty: vec![t] }, Vec::new(), None));
        rw.set_after(saved);
        let r = rw.ssa().result(iff, 0);
        let tv = bool_value(rw, true);
        self.state.update(rw.ssa(), r, Ownership::Unique(tv), None);
        let b = value_block(rw.ssa(), r);
        self.state.add(r, b);
        Ok(r)
    }

    /// upstream's `getMemrefsAndConditionsToDeallocate`: the base buffers and indicators of the
    /// buffers `block` owns, at the insertion point
    fn to_deallocate<'a, O: OwnershipRegistry<'a>>(&mut self, rw: &mut Rewriter<'_, 'a, O>, block: BlockId) -> Result<(Vec<ValueId>, Vec<ValueId>), Error> {
        let (mut memrefs, mut conds) = (Vec::new(), Vec::new());
        for m in self.state.to_dealloc.get(&block).cloned().unwrap_or_default() {
            let Ownership::Unique(ind) = self.state.get(m, Some(block)) else {
                return Err(Error(String::from("MemRef value does not have valid ownership")));
            };
            let t = rw.ssa().value_type(m).clone();
            let Type::Shaped(s) = &t else { continue };
            let mut m = m;
            let mut t = t.clone();
            if s.shape.is_none() {
                // an unranked one through a rank-0 reinterpret_cast (offset 0)
                let ranked = Type::Shaped(alloc::boxed::Box::new(Shaped { kind: ShapedKind::MemRef, shape: Some(Vec::new()), elem: s.elem.clone(), extras: s.memory_space().into_iter().cloned().collect() }));
                let parts = memref::ReinterpretCastOpParts { source: m, offsets: Vec::new(), sizes: Vec::new(), strides: Vec::new(), source_ty: t.clone(), offsets_ty: Type::Index, sizes_ty: Type::Index, strides_ty: Type::Index, result: ranked.clone() };
                let props = memref::ReinterpretCastOp { static_offsets: Attribute::dense_i64(&[0]), static_sizes: Attribute::dense_i64(&[]), static_strides: Attribute::dense_i64(&[]) };
                m = rw.put(props, memref::ReinterpretCastOp::state(parts, Vec::new(), None));
                t = ranked;
            }
            let Type::Shaped(s) = &t else { continue };
            let rank = s.shape.as_ref().map_or(0, |d| d.len());
            let mut extras = Vec::new();
            if let Some(space) = s.memory_space() {
                extras.push(space.clone());
            }
            let base = Type::Shaped(alloc::boxed::Box::new(Shaped { kind: ShapedKind::MemRef, shape: Some(Vec::new()), elem: s.elem.clone(), extras }));
            let parts = memref::ExtractStridedMetadataOpParts { source: m, source_ty: t.clone(), base_buffer: base, offset: Type::Index, sizes: vec![Type::Index; rank], strides: vec![Type::Index; rank] };
            memrefs.push(rw.put(memref::ExtractStridedMetadataOp::default(), memref::ExtractStridedMetadataOp::state(parts, Vec::new(), None)));
            conds.push(ind);
        }
        Ok((memrefs, conds))
    }

    /// upstream's `insertDeallocOpForReturnLike`: a dealloc before terminator `op`; the updated
    /// conditions of its memref operands
    fn dealloc_for_return<'a, O: OwnershipRegistry<'a>>(&mut self, rw: &mut Rewriter<'_, 'a, O>, op: OpId, operands: &[ValueId]) -> Result<Vec<ValueId>, Error> {
        let Some(block) = rw.ssa().parent_block(op) else { return Ok(Vec::new()) };
        rw.set_before(op);
        let (memrefs, conditions) = self.to_deallocate(rw, block)?;
        let retained = self.state.to_retain(rw.ssa(), block, None, operands);
        if memrefs.is_empty() && retained.is_empty() {
            return Ok(Vec::new());
        }
        rw.set_before(op);
        let memrefs_ty = memrefs.iter().map(|v| rw.ssa().value_type(*v).clone()).collect();
        let retained_ty = retained.iter().map(|v| rw.ssa().value_type(*v).clone()).collect();
        let n = retained.len();
        let parts = bufferization::DeallocOpParts { memrefs, conditions, retained: retained.clone(), memrefs_ty, conditions_ty: Type::I1, retained_ty, updated_conditions: vec![Type::I1; n] };
        let d = rw.create(bufferization::DeallocOp::default(), bufferization::DeallocOp::state(parts, Vec::new(), None));
        let updated: Vec<ValueId> = rw.ssa().results(d).to_vec();
        self.state.reset(&retained, block);
        for (r, u) in retained.iter().zip(&updated) {
            self.state.update(rw.ssa(), *r, Ownership::Unique(*u), Some(block));
        }
        let k = operands.iter().filter(|v| is_memref(rw.ssa().value_type(**v))).count();
        Ok(updated[..k].to_vec())
    }

    /// upstream's `deallocate(Block *)`
    fn block<'a, O: OwnershipRegistry<'a>>(&mut self, rw: &mut Rewriter<'_, 'a, O>, func_op: OpId, block: BlockId) -> Result<(), Error> {
        let region = rw.ssa().block_parent(block);
        for li in self.state.live_memrefs_in(rw.ssa(), block) {
            let lb = value_block(rw.ssa(), li);
            let lr = lb.and_then(|b| rw.ssa().block_parent(b));
            if lr == region {
                let o = self.state.get(li, lb);
                self.state.update(rw.ssa(), li, o, Some(block));
                self.state.add(li, Some(block));
            } else {
                let f = bool_at_start(rw, block, false);
                self.state.update(rw.ssa(), li, Ownership::Unique(f), Some(block));
            }
        }
        let entry = rw.ssa().region_parent(region.unwrap_or_default()) == Some(func_op) && rw.ssa().blocks(region.unwrap_or_default()).first() == Some(&block);
        let args: Vec<ValueId> = rw.ssa().args(block).to_vec();
        for a in args {
            if !is_memref(rw.ssa().value_type(a)) {
                continue;
            }
            if entry {
                let f = bool_at_start(rw, block, false);
                self.state.update(rw.ssa(), a, Ownership::Unique(f), None);
            } else {
                // an ownership argument of the block's own
                let i = rw.add_arg(block, Type::I1, None);
                self.state.update(rw.ssa(), a, Ownership::Unique(i), None);
            }
            self.state.add(a, Some(block));
        }
        let ops: Vec<OpId> = rw.ssa().block_ops(block).collect();
        for op in ops {
            let op = self.op(rw, func_op, block, op)?;
            self.remaining(rw, op);
        }
        Ok(())
    }

    /// upstream's `verifyOperationPreconditions` and `handleAllInterfaces` (part 1's ops)
    fn op<'a, O: OwnershipRegistry<'a>>(&mut self, rw: &mut Rewriter<'_, 'a, O>, func_op: OpId, block: BlockId, op: OpId) -> Result<OpId, Error> {
        // the dialects' BufferDeallocationOpInterface (process)
        if let Some(done) = self.interface_op(rw, op)? {
            return Ok(done);
        }
        let ssa = rw.ssa();
        let name = ssa.name(op);
        let memref_operands: Vec<ValueId> = ssa.operands(op).iter().copied().filter(|v| is_memref(ssa.value_type(*v))).collect();
        let memref_results: Vec<ValueId> = ssa.results(op).iter().copied().filter(|v| is_memref(ssa.value_type(*v))).collect();
        let effects = crate::effects(ssa, op);
        let alloc_or_free = effects.as_ref().is_none_or(|e| e.iter().any(|x| matches!(x.kind, EffectKind::Allocate | EffectKind::Free)));
        let memref_region_args = ssa.regions(op).iter().any(|r| ssa.blocks(*r).first().is_some_and(|b| ssa.args(*b).iter().any(|a| is_memref(ssa.value_type(*a)))));
        if memref_operands.is_empty() && memref_results.is_empty() && !memref_region_args && !alloc_or_free {
            return Ok(op);
        }
        if ssa.is::<bufferization::DeallocOp<'a>>(op) {
            return Err(Error(String::from("No deallocation operations must be present when running this pass!")));
        }
        let call = mlirformat::call(ssa, op).is_some();
        // upstream's hasUnknownEffects: neither the memory effect interface nor recursive effects
        let traits = &ssa.spec(op).traits;
        let unknown = !matches!(traits.effects, Effects::Known(_)) && mlirformat::op_effects(ssa, op).is_none() && !traits.set.has_recursive_memory_effects;
        if unknown && !call {
            return Err(Error(format!("'{name}' op: ops with unknown memory side effects are not supported")));
        }
        let region_branch = mlirformat::is_region_branch_op(ssa, op);
        let nregions = ssa.regions(op).len();
        if ((nregions == 1 && !ssa.results(op).is_empty()) || nregions > 1) && !region_branch {
            return Err(Error(format!("'{name}' op: All operations with attached regions need to implement the RegionBranchOpInterface.")));
        }
        if nregions > 0 && !region_branch {
            return Err(Error(format!("ownership-based-buffer-deallocation: '{name}' (a region op without the RegionBranchOpInterface) is not supported yet")));
        }
        let ret = ssa.is::<func::Return<'a>>(op);
        let region_terminator = !ret && mlirformat::is_region_branch_terminator(ssa, op);
        let br = ssa.is::<cf::Br<'a>>(op);
        if ssa.spec(op).traits.set.is_terminator && !ret && !region_terminator && !br {
            return Err(Error(format!("'{name}' op: Terminators must implement either BranchOpInterface or RegionBranchTerminatorOpInterface (but not both)!")));
        }
        // MemoryEffectOpInterface: frees of memrefs (manual deallocation alone), allocations
        let manual = ssa.attrs(op).iter().any(|a| &*a.name == MANUAL_DEALLOCATION);
        for m in &memref_operands {
            if frees(rw.ssa(), op, Some(*m)) {
                if !manual {
                    return Err(Error(format!("'{name}' op: memory free side-effect on MemRef value not supported!")));
                }
                if let Ownership::Unique(ind) = self.state.get(*m, Some(block)) {
                    rw.set_before(op);
                    let t = bool_value(rw, true);
                    let inv = rw.put(arith::XOrI::default(), arith::XOrI::state(arith::XOrIParts { lhs: ind, rhs: t, result: Type::I1 }, Vec::new(), None));
                    rw.create(cf::Assert { msg: String::from("expected that the block does not have ownership"), ..Default::default() }, cf::Assert::state(cf::AssertParts { arg: inv, arg_ty: Type::I1 }, Vec::new(), None));
                }
            }
        }
        let allocs: Vec<(ValueId, bool)> = match &effects {
            Some(es) => es
                .iter()
                .filter(|e| e.kind == EffectKind::Allocate)
                .filter_map(|e| match e.on {
                    EffectOn::Result(i) => rw.ssa().results(op).get(i as usize).map(|r| (*r, e.resource == "AutomaticAllocationScopeResource")),
                    _ => None,
                })
                .filter(|(r, _)| is_memref(rw.ssa().value_type(*r)))
                .collect(),
            None => Vec::new(),
        };
        for (r, automatic) in allocs {
            if automatic || manual {
                self.state.reset(&[r], block);
                let f = bool_at_start(rw, block, false);
                self.state.update(rw.ssa(), r, Ownership::Unique(f), None);
            } else {
                let t = bool_at_start(rw, block, true);
                self.state.update(rw.ssa(), r, Ownership::Unique(t), None);
                self.state.add(r, Some(block));
            }
        }
        // RegionBranchOpInterface: an i1 operand per forwarded memref, an i1 result per memref result
        let mut op = op;
        if region_branch {
            let ssa = rw.ssa();
            let first = mlirformat::successor_regions(ssa, op, Point::Parent).unwrap_or_default().into_iter().next();
            let entry = first.and_then(|s| mlirformat::entry_successor_operands(ssa, op, s)).unwrap_or_default();
            let n_in = entry.iter().filter(|v| is_memref(ssa.value_type(**v))).count();
            for _ in 0..n_in {
                let f = bool_at_start(rw, block, false);
                rw.append_operand(op, f);
            }
            let k = rw.ssa().results(op).len();
            let n_out = memref_results.len();
            op = self.append_results(rw, op, n_out)?;
            let results: Vec<ValueId> = rw.ssa().results(op).to_vec();
            let mut counter = k;
            for r in results[..k].iter().copied().filter(|r| is_memref(rw.ssa().value_type(*r))).collect::<Vec<_>>() {
                self.state.update(rw.ssa(), r, Ownership::Unique(results[counter]), None);
                counter += 1;
                self.state.add(r, Some(block));
            }
        }
        // CallOpInterface
        if call {
            let callee = rw.ssa().get::<func::Call<'a>>(op).and_then(|c| match &c.callee {
                Attribute::SymbolRef(p) => p.last().map(|s| String::from(&**s)),
                _ => None,
            });
            let ssa = rw.ssa();
            let mut table = ssa.parent_op(op);
            while let Some(t) = table {
                if is_symbol_table(ssa, t) {
                    break;
                }
                table = ssa.parent_op(t);
            }
            let target = table.zip(callee).and_then(|(t, c)| find_symbol(ssa, t, &c));
            let private = target.is_some_and(|f| visibility(ssa, f) == Visibility::Private && ssa.regions(f).first().is_some_and(|r| !ssa.blocks(*r).is_empty()));
            if self.state.private_dynamic && private {
                // the callee gives the ownerships: an i1 result per memref result
                let k = rw.ssa().results(op).len();
                op = self.append_results(rw, op, memref_results.len())?;
                let results: Vec<ValueId> = rw.ssa().results(op).to_vec();
                let mut counter = k;
                for r in results[..k].iter().copied().filter(|r| is_memref(rw.ssa().value_type(*r))).collect::<Vec<_>>() {
                    self.state.update(rw.ssa(), r, Ownership::Unique(results[counter]), None);
                    counter += 1;
                    let b = value_block(rw.ssa(), r);
                    self.state.add(r, b);
                }
                return Ok(op);
            }
            for r in memref_results.clone() {
                rw.set_before(op);
                let t = bool_value(rw, true);
                self.state.update(rw.ssa(), r, Ownership::Unique(t), None);
                let b = value_block(rw.ssa(), r);
                self.state.add(r, b);
            }
        }
        // RegionBranchTerminatorOpInterface: the function's return
        if ret {
            let op = op;
            let ssa = rw.ssa();
            let private = visibility(ssa, func_op) == Visibility::Private;
            let external = ssa.regions(func_op).first().is_none_or(|r| ssa.blocks(*r).is_empty());
            let without_dynamic = !self.state.private_dynamic || !private || external;
            let mut operands: Vec<ValueId> = ssa.operands(op).to_vec();
            if without_dynamic {
                for i in 0..operands.len() {
                    if is_memref(rw.ssa().value_type(operands[i])) {
                        rw.set_before(op);
                        operands[i] = self.guaranteed(rw, operands[i], block)?;
                    }
                }
                rw.modify(op, |s| s.set_operand_group(op, 0, &operands));
            }
            let updated = self.dealloc_for_return(rw, op, &operands)?;
            if !without_dynamic {
                let mut all = operands.clone();
                all.extend(updated);
                rw.modify(op, |s| s.set_operand_group(op, 0, &all));
            }
        }
        // BranchOpInterface: cf.br
        if br {
            let ssa = rw.ssa();
            let succ = ssa.successors(op)[0];
            let forwarded: Vec<ValueId> = ssa.operands(op).to_vec();
            let updated = self.dealloc_for_branch(rw, op, block, Some(succ), &forwarded, None)?.1;
            let mut all = forwarded.clone();
            let k = forwarded.iter().filter(|v| is_memref(rw.ssa().value_type(**v))).count();
            all.extend(updated[..k].iter().copied());
            rw.modify(op, |s| s.set_operand_group(op, 0, &all));
        }
        // RegionBranchTerminatorOpInterface in a region op: the operands it gives its parent
        // retained, their ownerships appended
        if region_terminator {
            let ssa = rw.ssa();
            let all: Vec<ValueId> = ssa.operands(op).to_vec();
            let operands = if ssa.is::<scf::ConditionOp<'a>>(op) { all[1..].to_vec() } else { all };
            let updated = self.dealloc_for_return(rw, op, &operands)?;
            for u in updated {
                rw.append_operand(op, u);
            }
        }
        Ok(op)
    }

    /// A dealloc before branch `op` toward `to` of the owned buffers (their conditions made by
    /// `modify` where given), retaining `operands` and what `to` keeps live; the retained values
    /// and their updated conditions
    fn dealloc_for_branch<'a, O: OwnershipRegistry<'a>>(&mut self, rw: &mut Rewriter<'_, 'a, O>, op: OpId, block: BlockId, to: Option<BlockId>, operands: &[ValueId], modify: Option<(ValueId, bool)>) -> Result<(Vec<ValueId>, Vec<ValueId>), Error> {
        rw.set_before(op);
        let (memrefs, conditions) = self.to_deallocate(rw, block)?;
        let conditions: Vec<ValueId> = match modify {
            None => conditions,
            Some((c, taken)) => conditions
                .into_iter()
                .map(|x| {
                    let cond = if taken {
                        c
                    } else {
                        let t = bool_value(rw, true);
                        rw.put(arith::XOrI::default(), arith::XOrI::state(arith::XOrIParts { lhs: t, rhs: c, result: Type::I1 }, Vec::new(), None))
                    };
                    rw.put(arith::AndI::default(), arith::AndI::state(arith::AndIParts { lhs: x, rhs: cond, result: Type::I1 }, Vec::new(), None))
                })
                .collect(),
        };
        let retained = self.state.to_retain(rw.ssa(), block, to, operands);
        let memrefs_ty = memrefs.iter().map(|v| rw.ssa().value_type(*v).clone()).collect();
        let retained_ty = retained.iter().map(|v| rw.ssa().value_type(*v).clone()).collect();
        let n = retained.len();
        let parts = bufferization::DeallocOpParts { memrefs, conditions, retained: retained.clone(), memrefs_ty, conditions_ty: Type::I1, retained_ty, updated_conditions: vec![Type::I1; n] };
        let d = rw.create(bufferization::DeallocOp::default(), bufferization::DeallocOp::state(parts, Vec::new(), None));
        let updated: Vec<ValueId> = rw.ssa().results(d).to_vec();
        self.state.reset(&retained, block);
        for (r, u) in retained.iter().zip(&updated) {
            self.state.update(rw.ssa(), *r, Ownership::Unique(*u), Some(block));
        }
        // the updated condition of each operand, in operand order
        let mut by_operand = Vec::new();
        for v in operands.iter().filter(|v| is_memref(rw.ssa().value_type(**v))) {
            let i = retained.iter().position(|r| r == v).unwrap_or(0);
            by_operand.push(updated[i]);
        }
        by_operand.extend(updated[by_operand.len().min(updated.len())..].iter().copied());
        Ok((retained, by_operand))
    }

    /// The dialects' BufferDeallocationOpInterface `process` (cf.cond_br; gpu.terminator,
    /// scf.forall.in_parallel, scf.reduce.return as return-likes of no operands): the op where it
    /// is one of them
    fn interface_op<'a, O: OwnershipRegistry<'a>>(&mut self, rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> Result<Option<OpId>, Error> {
        let ssa = rw.ssa();
        let Some(block) = ssa.parent_block(op) else { return Ok(None) };
        if ssa.is::<gpu::TerminatorOp<'a>>(op) || ssa.is::<scf::InParallelOp<'a>>(op) || ssa.is::<scf::ReduceReturnOp<'a>>(op) {
            if ssa.is::<scf::ReduceReturnOp<'a>>(op) && ssa.operands(op).iter().any(|v| is_memref(ssa.value_type(*v))) {
                return Err(Error(String::from("'scf.reduce.return' op only supported when operand is not a MemRef")));
            }
            self.dealloc_for_return(rw, op, &[])?;
            return Ok(Some(op));
        }
        if ssa.is::<cf::CondBr<'a>>(op) {
            let cond = ssa.operand(op, 0);
            let (t_dest, f_dest) = (ssa.successors(op)[0], ssa.successors(op)[1]);
            let t_ops: Vec<ValueId> = ssa.operand_group(op, 1).to_vec();
            let f_ops: Vec<ValueId> = ssa.operand_group(op, 2).to_vec();
            let (t_ret, t_upd) = self.dealloc_for_branch(rw, op, block, Some(t_dest), &t_ops, Some((cond, true)))?;
            let t_map: Vec<(ValueId, ValueId)> = t_ret.iter().copied().zip(t_upd.iter().copied()).collect();
            let k = t_ops.iter().filter(|v| is_memref(rw.ssa().value_type(**v))).count();
            let mut nt = t_ops.clone();
            nt.extend(t_upd[..k].iter().copied());
            // the false branch sees the conditions before the true one's dealloc
            let (f_ret, f_upd) = self.dealloc_for_branch(rw, op, block, Some(f_dest), &f_ops, Some((cond, false)))?;
            let k = f_ops.iter().filter(|v| is_memref(rw.ssa().value_type(**v))).count();
            let mut nf = f_ops.clone();
            nf.extend(f_upd[..k].iter().copied());
            rw.modify(op, |s| {
                s.set_operand_group(op, 1, &nt);
                s.set_operand_group(op, 2, &nf);
            });
            // what both retain: the ownership of the branch taken
            for (r, fu) in f_ret.iter().zip(&f_upd) {
                if let Some((_, tu)) = t_map.iter().find(|(tr, _)| tr == r) {
                    self.state.reset(&[*r], block);
                    rw.set_before(op);
                    let sel = rw.put(arith::Select::default(), arith::Select::state(arith::SelectParts { condition: cond, true_value: *tu, false_value: *fu, condition_ty: Type::I1, result: Type::I1 }, Vec::new(), None));
                    self.state.update(rw.ssa(), *r, Ownership::Unique(sel), Some(block));
                }
            }
            return Ok(Some(op));
        }
        Ok(None)
    }

    /// upstream's `appendOpResults`: region op `op` remade with `n` more i1 results (its parts, its
    /// regions moved), its old results replaced and mapped to the new ones
    fn append_results<'a, O: OwnershipRegistry<'a>>(&mut self, rw: &mut Rewriter<'_, 'a, O>, op: OpId, n: usize) -> Result<OpId, Error> {
        if n == 0 {
            return Ok(op);
        }
        let ssa = rw.ssa();
        let attrs = ssa.attrs(op).to_vec();
        let old_regions: Vec<mlircontext::RegionId> = ssa.regions(op).to_vec();
        let i1s = vec![Type::I1; n];
        rw.set_before(op);
        let fresh: Vec<mlircontext::RegionId> = old_regions.iter().map(|_| rw.modify(op, |s| s.create_region())).collect();
        let new = if let Some(props) = rw.ssa().get::<scf::If<'a>>(op).cloned() {
            let mut p = scf::If::parts(rw.ssa(), op);
            p.results.extend(i1s);
            p.then_region = fresh[0];
            p.else_region = fresh[1];
            rw.create(props, scf::If::state(p, attrs, None))
        } else if let Some(props) = rw.ssa().get::<scf::For<'a>>(op).cloned() {
            let mut p = scf::For::parts(rw.ssa(), op);
            p.results.extend(i1s);
            p.region = fresh[0];
            rw.create(props, scf::For::state(p, attrs, None))
        } else if let Some(props) = rw.ssa().get::<scf::While<'a>>(op).cloned() {
            let mut p = scf::While::parts(rw.ssa(), op);
            p.results.extend(i1s);
            p.before = fresh[0];
            p.after = fresh[1];
            rw.create(props, scf::While::state(p, attrs, None))
        } else if let Some(props) = rw.ssa().get::<scf::ExecuteRegion<'a>>(op).cloned() {
            let mut p = scf::ExecuteRegion::parts(rw.ssa(), op);
            p.result.extend(i1s);
            p.region = fresh[0];
            rw.create(props, scf::ExecuteRegion::state(p, attrs, None))
        } else if let Some(props) = rw.ssa().get::<func::Call<'a>>(op).cloned() {
            let mut p = func::Call::parts(rw.ssa(), op);
            p.results.extend(i1s);
            rw.create(props, func::Call::state(p, attrs, None))
        } else if let Some(props) = rw.ssa().get::<scf::IndexSwitch<'a>>(op).cloned() {
            let mut p = scf::IndexSwitch::parts(rw.ssa(), op);
            p.results.extend(i1s);
            p.default_region = fresh[0];
            p.case_regions = fresh[1..].to_vec();
            rw.create(props, scf::IndexSwitch::state(p, attrs, None))
        } else {
            return Err(Error(format!("ownership-based-buffer-deallocation: results of '{}' cannot be appended yet", rw.ssa().name(op))));
        };
        for (old, new_r) in old_regions.iter().zip(&fresh) {
            rw.inline_region(*old, *new_r, 0);
        }
        let olds: Vec<ValueId> = rw.ssa().results(op).to_vec();
        let news: Vec<ValueId> = rw.ssa().results(new).to_vec();
        for (o, nw) in olds.iter().zip(&news) {
            rw.replace_all_uses(*o, *nw);
            self.state.mapping.insert(*o, *nw);
        }
        rw.erase_op(op);
        Ok(new)
    }

    /// upstream's `populateRemainingOwnerships`
    fn remaining<'a, O: OwnershipRegistry<'a>>(&mut self, rw: &mut Rewriter<'_, 'a, O>, op: OpId) {
        if !rw.ssa().contains(op) {
            return;
        }
        let block = rw.ssa().parent_block(op);
        let results: Vec<ValueId> = rw.ssa().results(op).to_vec();
        let operands: Vec<ValueId> = rw.ssa().operands(op).to_vec();
        for r in results {
            if !is_memref(rw.ssa().value_type(r)) || self.state.get(r, block) != Ownership::Uninitialized {
                continue;
            }
            for o in &operands {
                if !is_memref(rw.ssa().value_type(*o)) {
                    continue;
                }
                let ob = value_block(rw.ssa(), *o);
                let ow = self.state.get(*o, ob);
                self.state.update(rw.ssa(), r, ow, block);
            }
            if self.state.get(r, block) == Ownership::Uninitialized {
                rw.set_before(op);
                let f = bool_value(rw, false);
                self.state.update(rw.ssa(), r, Ownership::Unique(f), block);
            }
        }
    }
}

/// The op holding `v` (its defining op, else its block's parent op): where new regions are made
fn m_owner<'a, O: OwnershipRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> OpId {
    match ssa.def(v) {
        Def::Result(op, _) => op,
        Def::Arg(b, _) => ssa.block_parent(b).and_then(|r| ssa.region_parent(r)).unwrap_or_default(),
        Def::Forward => OpId::default(),
    }
}

/// upstream's `Backedges`: whether a walk of the blocks from `op` (branches' successors, regions'
/// entries) comes back to a block on its path
fn has_back_edge<'a, O: OwnershipRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> bool {
    fn ops<'a, O: OwnershipRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, path: &mut Vec<BlockId>) -> bool {
        if mlirformat::is_branch_op(ssa, op) {
            for s in ssa.successors(op).to_vec() {
                if block(ssa, s, path) {
                    return true;
                }
            }
        }
        for r in ssa.regions(op) {
            if let Some(&e) = ssa.blocks(*r).first()
                && block(ssa, e, path)
            {
                return true;
            }
        }
        false
    }
    fn block<'a, O: OwnershipRegistry<'a>>(ssa: &SSA<'a, O>, b: BlockId, path: &mut Vec<BlockId>) -> bool {
        if path.contains(&b) {
            return true;
        }
        path.push(b);
        let found = ssa.block_ops(b).collect::<Vec<_>>().into_iter().any(|o| ops(ssa, o, path));
        path.pop();
        found
    }
    ops(ssa, op, &mut Vec::new())
}

/// upstream's `deallocateBuffersOwnershipBased` of one func.func
fn deallocate<'a, O: OwnershipRegistry<'a>>(ssa: &mut SSA<'a, O>, func_op: OpId, private_dynamic: bool) -> Result<(), Error> {
    let region = ssa.regions(func_op)[0];
    // the blocks after the blocks nested in them (upstream's post-order walk)
    let mut blocks: Vec<BlockId> = Vec::new();
    fn post<'a, O: OwnershipRegistry<'a>>(ssa: &SSA<'a, O>, r: mlircontext::RegionId, out: &mut Vec<BlockId>) -> Result<(), Error> {
        for b in ssa.blocks(r).to_vec() {
            for o in ssa.block_ops(b).collect::<Vec<_>>() {
                for nr in ssa.regions(o).to_vec() {
                    post(ssa, nr, out)?;
                }
            }
            out.push(b);
        }
        Ok(())
    }
    post(ssa, region, &mut blocks)?;
    if has_back_edge(ssa, func_op) {
        return Err(Error(String::from("Only structured control-flow loops are supported.")));
    }
    let position = ssa.preorder(func_op).enumerate().map(|(i, o)| (o, i)).collect();
    let mut state = State { liveness: Liveness::new(ssa, func_op), ownership: BTreeMap::new(), to_dealloc: BTreeMap::new(), mapping: BTreeMap::new(), position, private_dynamic };
    let mut rw = Rewriter::new(ssa);
    let mut d = Dealloc { state: &mut state };
    for b in blocks {
        d.block(&mut rw, func_op, b)?;
    }
    // upstream's updateFunctionSignature: the results the returns now give
    let ssa = rw.ssa();
    let entry = ssa.blocks(region)[0];
    let inputs: Vec<Type<'a>> = ssa.args(entry).iter().map(|a| ssa.value_type(*a).clone()).collect();
    let mut result_types: Option<Vec<Type<'a>>> = None;
    for b in ssa.blocks(region).to_vec() {
        if let Some(t) = ssa.last_op(b).filter(|t| ssa.is::<func::Return<'a>>(*t)) {
            let tys: Vec<Type<'a>> = ssa.operands(t).iter().map(|v| ssa.value_type(*v).clone()).collect();
            if result_types.as_ref().is_some_and(|r| *r != tys) {
                return Err(Error(String::from("there are multiple return operations with different operand types")));
            }
            result_types = Some(tys);
        }
    }
    let Some(results) = result_types else { return Ok(()) };
    let ty = Type::Function(alloc::boxed::Box::new(FunctionType { inputs, results }));
    rw.modify(func_op, |s| {
        if let Some(f) = s.get_mut::<func::FuncOp<'a>>(func_op) {
            f.function_type = ty;
        }
    });
    Ok(())
}

/// `ownership-based-buffer-deallocation`, on a builtin.module: option
/// `private-function-dynamic-ownership`
pub struct OwnershipBasedBufferDeallocation;

impl<'a, O: OwnershipRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for OwnershipBasedBufferDeallocation {
    const NAME: &'static str = "ownership-based-buffer-deallocation";
    const OPTIONS: &'static [&'static str] = &["private-function-dynamic-ownership"];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, options: &Options<'_>, _: &X) -> Result<(), Error> {
        let private_dynamic = options.flag("private-function-dynamic-ownership", false)?;
        let funcs: Vec<OpId> = ssa.preorder(op).filter(|o| ssa.is::<func::FuncOp<'a>>(*o)).collect();
        for f in funcs {
            if ssa.regions(f).first().is_none_or(|r| ssa.blocks(*r).is_empty()) {
                continue;
            }
            deallocate(ssa, f, private_dynamic)?;
        }
        Ok(())
    }
}
