//! `convert-scf-to-cf` (upstream `SCFToControlFlow.cpp`): scf's structured ops as blocks and cf
//! branches: `scf.for` a header comparing the induction variable, `scf.if` / `scf.index_switch`
//! / `scf.execute_region` branches to their regions and a continuation, `scf.while` (a do-while
//! where the after region only forwards) a loop of its regions, `scf.parallel` nested `scf.for`s,
//! `scf.forall` without outputs an `scf.parallel`; the loops' `llvm.*` attributes on the latch

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{ApInt, At, Attribute, BlockId, Const, Contains, Dim, Error, NamedAttr, OpId, RegionId, Scalar, Shaped, ShapedKind, Type, ValueId, SSA};
use mlirformat::{arith, cf, scf};
use moremath::Executor;

use crate::pass::{Options, Pass};
use crate::rewrite::{apply_partial_conversion, IsOp, Pattern, Rewriter, Selection};

/// The ops the patterns look at or make
pub(crate) trait ScfCfRegistry<'a>:
    mlirformat::Registry<'a> + Contains<scf::For<'a>> + Contains<scf::If<'a>> + Contains<scf::ExecuteRegion<'a>> + Contains<scf::While<'a>> + Contains<scf::IndexSwitch<'a>> + Contains<scf::ParallelOp<'a>> + Contains<scf::ForallOp<'a>> + Contains<scf::YieldOp<'a>> + Contains<scf::ConditionOp<'a>> + Contains<scf::ReduceOp<'a>> + Contains<scf::ReduceReturnOp<'a>> + Contains<cf::Br<'a>> + Contains<cf::CondBr<'a>> + Contains<cf::Switch<'a>> + Contains<arith::AddI<'a>> + Contains<arith::CmpI<'a>> + Contains<arith::IndexCast<'a>> + Contains<arith::Constant<'a>>
{
}

impl<'a, O> ScfCfRegistry<'a> for O where
    O: mlirformat::Registry<'a> + Contains<scf::For<'a>> + Contains<scf::If<'a>> + Contains<scf::ExecuteRegion<'a>> + Contains<scf::While<'a>> + Contains<scf::IndexSwitch<'a>> + Contains<scf::ParallelOp<'a>> + Contains<scf::ForallOp<'a>> + Contains<scf::YieldOp<'a>> + Contains<scf::ConditionOp<'a>> + Contains<scf::ReduceOp<'a>> + Contains<scf::ReduceReturnOp<'a>> + Contains<cf::Br<'a>> + Contains<cf::CondBr<'a>> + Contains<cf::Switch<'a>> + Contains<arith::AddI<'a>> + Contains<arith::CmpI<'a>> + Contains<arith::IndexCast<'a>> + Contains<arith::Constant<'a>>
{
}

fn types<'a, O: ScfCfRegistry<'a>>(ssa: &SSA<'a, O>, vs: &[ValueId]) -> Vec<Type<'a>> {
    vs.iter().map(|v| ssa.value_type(*v).clone()).collect()
}

fn br<'a, O: ScfCfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, dest: BlockId, args: &[ValueId]) -> OpId {
    let dest_types = types(rw.ssa(), args);
    rw.create(cf::Br::default(), cf::Br::state(cf::BrParts { dest, dest_operands: args.to_vec(), dest_types }, Vec::new(), None))
}

fn cond_br<'a, O: ScfCfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, condition: ValueId, t: BlockId, ta: &[ValueId], f: BlockId, fa: &[ValueId]) -> OpId {
    let (true_types, false_types) = (types(rw.ssa(), ta), types(rw.ssa(), fa));
    let parts = cf::CondBrParts { condition, true_dest: t, true_dest_operands: ta.to_vec(), false_dest: f, false_dest_operands: fa.to_vec(), condition_ty: Type::int(1), true_types, false_types };
    rw.create(cf::CondBr::default(), cf::CondBr::state(parts, Vec::new(), None))
}

/// `from`'s `llvm.*` loop annotations on the latch `to`
fn loop_attrs<'a, O: ScfCfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, from: OpId, to: OpId) {
    let attrs: Vec<NamedAttr<'a>> = rw.ssa().attrs(from).iter().filter(|a| matches!(&a.value, Some(Attribute::Extended { ext, .. }) if ext.name.starts_with("llvm."))).cloned().collect();
    if attrs.is_empty() {
        return;
    }
    rw.modify(to, |s| *s.attrs_mut(to) = attrs);
}

/// `op`'s block split before it: (the block, the block `op` and what follows went to)
fn split<'a, O: ScfCfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> Option<(BlockId, BlockId)> {
    let block = rw.ssa().parent_block(op)?;
    Some((block, rw.split_block(op)))
}

/// The blocks of `region` moved into `op`'s region before block `before`
fn inline_before<'a, O: ScfCfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, region: RegionId, before: BlockId) {
    let Some(parent) = rw.ssa().block_parent(before) else { return };
    let at = rw.ssa().blocks(parent).iter().position(|b| *b == before).unwrap_or(rw.ssa().blocks(parent).len());
    rw.inline_region(region, parent, at);
}

/// A new block of `types` in `before`'s region, right before it
fn block_before<'a, O: ScfCfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, anchor: OpId, before: BlockId, tys: &[Type<'a>]) -> BlockId {
    let Some(parent) = rw.ssa().block_parent(before) else { return before };
    let at = rw.ssa().blocks(parent).iter().position(|b| *b == before).unwrap_or(0);
    rw.modify(anchor, |s| {
        let b = s.insert_block(parent, at);
        for t in tys {
            s.add_arg(b, t.clone(), None);
        }
        b
    })
}

/// `block`'s terminator (a yield) made a branch to `to` with its operands
fn yield_to<'a, O: ScfCfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, block: BlockId, to: BlockId) {
    let Some(term) = rw.ssa().last_op(block) else { return };
    let ops: Vec<ValueId> = rw.ssa().operands(term).to_vec();
    rw.set_before(term);
    br(rw, to, &ops);
    rw.erase_op(term);
}

fn for_op<'a, O: ScfCfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let unsigned = rw.ssa().get::<scf::For<'a>>(op).is_some_and(|f| f.unsigned_cmp);
    let ops: Vec<ValueId> = rw.ssa().operands(op).to_vec();
    let region = rw.ssa().regions(op)[0];
    let cond = rw.ssa().blocks(region)[0];
    let Some(head) = rw.ssa().first_op(cond) else { return false };
    let Some((init, end)) = split(rw, op) else { return false };
    let first = rw.split_block(head);
    let Some(&last) = rw.ssa().blocks(region).last() else { return false };
    inline_before(rw, region, end);
    let iv = rw.ssa().args(cond)[0];
    let Some(term) = rw.ssa().last_op(last) else { return false };
    rw.set_before(term);
    let ivt = rw.ssa().value_type(iv).clone();
    let stepped = rw.put(arith::AddI::default(), arith::AddI::state(arith::AddIParts { lhs: iv, rhs: ops[2], result: ivt.clone() }, Vec::new(), None));
    let mut carried = vec![stepped];
    carried.extend(rw.ssa().operands(term).iter().copied());
    let b = br(rw, cond, &carried);
    loop_attrs(rw, op, b);
    rw.erase_op(term);
    rw.set_end(init);
    let mut dest = vec![ops[0]];
    dest.extend(&ops[3..]);
    br(rw, cond, &dest);
    rw.set_end(cond);
    let mut cmp = arith::CmpI::default();
    let _ = mlirformat::Op::set_prop(&mut cmp, "predicate", Some(Attribute::i64(if unsigned { 6 } else { 2 })));
    let c = rw.put(cmp, arith::CmpI::state(arith::CmpIParts { lhs: iv, rhs: ops[1], ty: ivt, result: Type::int(1) }, Vec::new(), None));
    cond_br(rw, c, first, &[], end, &[]);
    let results: Vec<ValueId> = rw.ssa().args(cond)[1..].to_vec();
    rw.replace_op(op, &results);
    true
}

fn if_op<'a, O: ScfCfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let tys = types(rw.ssa(), rw.ssa().results(op));
    let [then_r, else_r] = [0, 1].map(|i| rw.ssa().regions(op)[i]);
    let Some((cond_block, rest)) = split(rw, op) else { return false };
    let cont = if tys.is_empty() {
        rest
    } else {
        let b = block_before(rw, op, rest, &tys);
        rw.set_end(b);
        br(rw, rest, &[]);
        b
    };
    let then_block = rw.ssa().blocks(then_r)[0];
    let Some(&then_last) = rw.ssa().blocks(then_r).last() else { return false };
    yield_to(rw, then_last, cont);
    inline_before(rw, then_r, cont);
    let mut else_block = cont;
    if !rw.ssa().blocks(else_r).is_empty() {
        else_block = rw.ssa().blocks(else_r)[0];
        let Some(&last) = rw.ssa().blocks(else_r).last() else { return false };
        yield_to(rw, last, cont);
        inline_before(rw, else_r, cont);
    }
    rw.set_end(cond_block);
    let c = rw.ssa().operand(op, 0);
    cond_br(rw, c, then_block, &[], else_block, &[]);
    let results: Vec<ValueId> = rw.ssa().args(cont).to_vec();
    rw.replace_op(op, &results);
    true
}

fn execute_region<'a, O: ScfCfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let region = rw.ssa().regions(op)[0];
    let tys = types(rw.ssa(), rw.ssa().results(op));
    let Some((cond_block, rest)) = split(rw, op) else { return false };
    rw.set_end(cond_block);
    let entry = rw.ssa().blocks(region)[0];
    br(rw, entry, &[]);
    for b in rw.ssa().blocks(region).to_vec() {
        if rw.ssa().last_op(b).is_some_and(|t| rw.ssa().get::<scf::YieldOp<'a>>(t).is_some()) {
            yield_to(rw, b, rest);
        }
    }
    inline_before(rw, region, rest);
    let vals: Vec<ValueId> = tys.into_iter().map(|t| rw.modify(op, |s| s.add_arg(rest, t, None))).collect();
    rw.replace_op(op, &vals);
    true
}

fn while_op<'a, O: ScfCfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let [before_r, after_r] = [0, 1].map(|i| rw.ssa().regions(op)[i]);
    let after = rw.ssa().blocks(after_r)[0];
    let before = rw.ssa().blocks(before_r)[0];
    let inits: Vec<ValueId> = rw.ssa().operands(op).to_vec();
    let Some((current, cont)) = split(rw, op) else { return false };
    inline_before(rw, after_r, cont);
    inline_before(rw, before_r, after);
    rw.set_end(current);
    br(rw, before, &inits);
    let Some(cond) = rw.ssa().last_op(before) else { return false };
    let co: Vec<ValueId> = rw.ssa().operands(cond).to_vec();
    rw.set_before(cond);
    cond_br(rw, co[0], after, &co[1..], cont, &[]);
    rw.erase_op(cond);
    let Some(y) = rw.ssa().last_op(after) else { return false };
    let yo: Vec<ValueId> = rw.ssa().operands(y).to_vec();
    rw.set_before(y);
    let latch = br(rw, before, &yo);
    rw.erase_op(y);
    loop_attrs(rw, op, latch);
    rw.replace_op(op, &co[1..]);
    true
}

/// A while whose after region only yields its arguments: a do-while of the before region
fn do_while<'a, O: ScfCfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let after_r = rw.ssa().regions(op)[1];
    let after = rw.ssa().blocks(after_r)[0];
    let ops: Vec<OpId> = rw.ssa().block_ops(after).collect();
    let [y] = ops[..] else { return false };
    if rw.ssa().get::<scf::YieldOp<'a>>(y).is_none() || rw.ssa().operands(y) != rw.ssa().args(after) {
        return false;
    }
    let before_r = rw.ssa().regions(op)[0];
    let before = rw.ssa().blocks(before_r)[0];
    let inits: Vec<ValueId> = rw.ssa().operands(op).to_vec();
    let Some((current, cont)) = split(rw, op) else { return false };
    inline_before(rw, before_r, cont);
    rw.set_end(current);
    br(rw, before, &inits);
    let Some(cond) = rw.ssa().last_op(before) else { return false };
    let co: Vec<ValueId> = rw.ssa().operands(cond).to_vec();
    rw.set_before(cond);
    let latch = cond_br(rw, co[0], before, &co[1..], cont, &[]);
    loop_attrs(rw, op, latch);
    rw.replace_op(op, &co[1..]);
    rw.erase_op(cond);
    true
}

fn index_switch<'a, O: ScfCfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let Some(cases) = rw.ssa().get::<scf::IndexSwitch<'a>>(op).map(|s| s.cases.dense_values().unwrap_or_default()) else { return false };
    let tys = types(rw.ssa(), rw.ssa().results(op));
    let regions: Vec<RegionId> = rw.ssa().regions(op).to_vec();
    let arg = rw.ssa().operand(op, 0);
    let Some((cond_block, cont)) = split(rw, op) else { return false };
    let results: Vec<ValueId> = tys.into_iter().map(|t| rw.modify(op, |s| s.add_arg(cont, t, None))).collect();
    let convert = |rw: &mut Rewriter<'_, 'a, O>, region: RegionId| -> BlockId {
        let block = rw.ssa().blocks(region)[0];
        yield_to(rw, block, cont);
        inline_before(rw, region, cont);
        block
    };
    let succs: Vec<BlockId> = regions[1..].iter().map(|r| convert(rw, *r)).collect();
    let default = convert(rw, regions[0]);
    rw.set_end(cond_block);
    let in_ty = rw.ssa().value_type(arg).clone();
    let v = rw.put(arith::IndexCast::default(), arith::IndexCast::state(arith::IndexCastParts { input: arg, in_ty, out: Type::int(64) }, Vec::new(), None));
    let segs = vec![0i32; succs.len()];
    let case_values = (!cases.is_empty()).then(|| {
        let ty = Type::Shaped(Box::new(Shaped { kind: ShapedKind::Vector, shape: Some(vec![Dim::Static(cases.len() as i64)]), elem: Type::int(64).into(), extras: Vec::new() }));
        let values = cases.iter().map(|c: &i64| Scalar::Int(ApInt::new(64, i128::from(*c)))).collect();
        Attribute::from(Const { ty, values, elements: true })
    });
    let parts = cf::SwitchParts { flag: v, default_operands: Vec::new(), case_operands: Vec::new(), default_destination: default, case_destinations: succs, flag_ty: Type::int(64), default_types: Vec::new(), case_types: Vec::new() };
    rw.create(cf::Switch { case_values, case_operand_segments: Attribute::dense_i32(&segs) }, cf::Switch::state(parts, Vec::new(), None));
    rw.replace_op(op, &results);
    true
}

/// An `scf.for` of `inits` at the insertion point, its body a block (an empty yield where it
/// carries nothing)
fn bare_for<'a, O: ScfCfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, anchor: OpId, lb: ValueId, ub: ValueId, step: ValueId, inits: &[ValueId]) -> OpId {
    let tys = types(rw.ssa(), inits);
    let lt = rw.ssa().value_type(lb).clone();
    let region = rw.modify(anchor, |s| s.create_region());
    let parts = scf::ForParts { lower_bound: lb, upper_bound: ub, step, init_args: inits.to_vec(), region, lower_bound_ty: lt.clone(), results: tys.clone() };
    let f = rw.create(scf::For::default(), scf::For::state(parts, Vec::new(), None));
    let r = rw.ssa().regions(f)[0];
    let mut args = vec![lt];
    args.extend(tys);
    let blk = rw.create_block(r, &args);
    if inits.is_empty() {
        let saved = rw.insertion();
        rw.set_end(blk);
        rw.create(scf::YieldOp::default(), scf::YieldOp::state(scf::YieldOpParts { results: Vec::new(), results_ty: Vec::new() }, Vec::new(), None));
        if let Some(at) = saved {
            rw.set_insertion(at);
        }
    }
    f
}

fn scf_yield<'a, O: ScfCfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, results: Vec<ValueId>) {
    let results_ty = types(rw.ssa(), &results);
    rw.create(scf::YieldOp::default(), scf::YieldOp::state(scf::YieldOpParts { results, results_ty }, Vec::new(), None));
}

fn parallel<'a, O: ScfCfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let p = scf::ParallelOp::parts(rw.ssa(), op);
    let body = rw.ssa().blocks(p.region)[0];
    let Some(reduce) = rw.ssa().last_op(body).filter(|t| rw.ssa().get::<scf::ReduceOp<'a>>(*t).is_some()) else { return false };
    rw.set_before(op);
    let mut iter_args: Vec<ValueId> = p.init_vals.clone();
    let mut ivs = Vec::new();
    let mut results = iter_args.clone();
    let mut cur: Option<BlockId> = None;
    for d in 0..p.lower_bound.len() {
        let f = bare_for(rw, op, p.lower_bound[d], p.upper_bound[d], p.step[d], &iter_args);
        let fb = rw.ssa().blocks(rw.ssa().regions(f)[0])[0];
        ivs.push(rw.ssa().args(fb)[0]);
        iter_args = rw.ssa().args(fb)[1..].to_vec();
        let fr: Vec<ValueId> = rw.ssa().results(f).to_vec();
        if d == 0 {
            results = fr;
        } else if !fr.is_empty()
            && let Some(blk) = cur
        {
            rw.set_end(blk);
            scf_yield(rw, fr);
        }
        rw.set_start(fb);
        cur = Some(fb);
    }
    let Some(new_body) = cur else { return false };
    let mut yields = Vec::new();
    let reduce_regions: Vec<RegionId> = rw.ssa().regions(reduce).to_vec();
    let reduce_operands: Vec<ValueId> = rw.ssa().operands(reduce).to_vec();
    for i in 0..rw.ssa().results(op).len() {
        let rb = rw.ssa().blocks(reduce_regions[i])[0];
        let Some(ret) = rw.ssa().last_op(rb) else { return false };
        yields.push(rw.ssa().operand(ret, 0));
        rw.erase_op(ret);
        rw.inline_block(rb, At::Before(reduce), &[iter_args[i], reduce_operands[i]]);
    }
    rw.erase_op(reduce);
    match rw.ssa().last_op(new_body) {
        None => rw.merge_blocks(body, new_body, &ivs),
        Some(t) => rw.inline_block(body, At::Before(t), &ivs),
    }
    if !yields.is_empty() {
        rw.set_end(new_body);
        scf_yield(rw, yields);
    }
    rw.replace_op(op, &results);
    true
}

fn forall<'a, O: ScfCfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let p = scf::ForallOp::parts(rw.ssa(), op);
    if !p.outputs.is_empty() {
        return false;
    }
    let Some(fa) = rw.ssa().get::<scf::ForallOp<'a>>(op).cloned() else { return false };
    rw.set_before(op);
    let mixed = |rw: &mut Rewriter<'_, 'a, O>, st: &Attribute<'a>, dy: &[ValueId]| -> Vec<ValueId> {
        let mut dynamic = dy.iter();
        st.dense_values()
            .unwrap_or_default()
            .into_iter()
            .map(|c: i64| if c == Dim::DYNAMIC { dynamic.next().copied().unwrap_or(dy[0]) } else { rw.put(arith::Constant { value: Attribute::index(c) }, arith::Constant::state(arith::ConstantParts { result: Type::Index }, Vec::new(), None)) })
            .collect()
    };
    let lbs = mixed(rw, &fa.static_lower_bound, &p.dynamic_lower_bound);
    let ubs = mixed(rw, &fa.static_upper_bound, &p.dynamic_upper_bound);
    let steps = mixed(rw, &fa.static_step, &p.dynamic_step);
    let mapping = mlirformat::Registry::prop(rw.ssa().op(op), "mapping");
    let region = p.region;
    let body = rw.modify(op, |s| s.create_region());
    let attrs = mapping.map(|m| vec![NamedAttr { name: "mapping".into(), value: Some(m) }]).unwrap_or_default();
    let parts = scf::ParallelOpParts { lower_bound: lbs, upper_bound: ubs, step: steps, init_vals: Vec::new(), region: body, lower_bound_ty: Type::Index, upper_bound_ty: Type::Index, step_ty: Type::Index, init_vals_ty: Vec::new(), results: Vec::new() };
    let par = rw.create(scf::ParallelOp::default(), scf::ParallelOp::state(parts, attrs, None));
    let pr = rw.ssa().regions(par)[0];
    rw.inline_region(region, pr, 0);
    let blk = rw.ssa().blocks(pr)[0];
    let Some(term) = rw.ssa().last_op(blk) else { return false };
    rw.set_before(term);
    rw.create(scf::ReduceOp::default(), scf::ReduceOp::state(scf::ReduceOpParts { operands: Vec::new(), reductions: Vec::new(), operands_ty: Vec::new() }, Vec::new(), None));
    rw.erase_op(term);
    rw.replace_op(op, &[]);
    true
}

#[derive(Clone, Copy)]
pub(crate) enum Kind {
    For,
    If,
    ExecuteRegion,
    While,
    DoWhile,
    IndexSwitch,
    Parallel,
    Forall,
}

/// A lowering, as a type
pub(crate) trait Lowering {
    const KIND: Kind;
    const NAME: &'static str;
    const BENEFIT: u16 = 1;
}

/// `ForLowering`
pub struct ForLowering;
/// `IfLowering`
pub struct IfLowering;
/// `ExecuteRegionLowering`
pub struct ExecuteRegionLowering;
/// `WhileLowering`
pub struct WhileLowering;
/// `DoWhileLowering` (benefit 2)
pub struct DoWhileLowering;
/// `IndexSwitchLowering`
pub struct IndexSwitchLowering;
/// `ParallelLowering`
pub struct ParallelLowering;
/// `ForallLowering`
pub struct ForallLowering;

impl Lowering for ForLowering {
    const KIND: Kind = Kind::For;
    const NAME: &'static str = "ForLowering";
}

impl Lowering for IfLowering {
    const KIND: Kind = Kind::If;
    const NAME: &'static str = "IfLowering";
}

impl Lowering for ExecuteRegionLowering {
    const KIND: Kind = Kind::ExecuteRegion;
    const NAME: &'static str = "ExecuteRegionLowering";
}

impl Lowering for WhileLowering {
    const KIND: Kind = Kind::While;
    const NAME: &'static str = "WhileLowering";
}

impl Lowering for DoWhileLowering {
    const KIND: Kind = Kind::DoWhile;
    const NAME: &'static str = "DoWhileLowering";
    const BENEFIT: u16 = 2;
}

impl Lowering for IndexSwitchLowering {
    const KIND: Kind = Kind::IndexSwitch;
    const NAME: &'static str = "IndexSwitchLowering";
}

impl Lowering for ParallelLowering {
    const KIND: Kind = Kind::Parallel;
    const NAME: &'static str = "ParallelLowering";
}

impl Lowering for ForallLowering {
    const KIND: Kind = Kind::Forall;
    const NAME: &'static str = "ForallLowering";
}

/// The pattern of lowering `L`
pub struct ToCf<L>(core::marker::PhantomData<L>);

impl<'a, O: ScfCfRegistry<'a>, L: Lowering> Pattern<'a, O> for ToCf<L> {
    const NAME: &'static str = L::NAME;
    const BENEFIT: u16 = L::BENEFIT;

    fn matches(op: &O) -> bool {
        match L::KIND {
            Kind::For => Contains::<scf::For<'a>>::as_op(op).is_some(),
            Kind::If => Contains::<scf::If<'a>>::as_op(op).is_some(),
            Kind::ExecuteRegion => Contains::<scf::ExecuteRegion<'a>>::as_op(op).is_some(),
            Kind::While | Kind::DoWhile => Contains::<scf::While<'a>>::as_op(op).is_some(),
            Kind::IndexSwitch => Contains::<scf::IndexSwitch<'a>>::as_op(op).is_some(),
            Kind::Parallel => Contains::<scf::ParallelOp<'a>>::as_op(op).is_some(),
            Kind::Forall => Contains::<scf::ForallOp<'a>>::as_op(op).is_some(),
        }
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        match L::KIND {
            Kind::For => for_op(rw, op),
            Kind::If => if_op(rw, op),
            Kind::ExecuteRegion => execute_region(rw, op),
            Kind::While => while_op(rw, op),
            Kind::DoWhile => do_while(rw, op),
            Kind::IndexSwitch => index_switch(rw, op),
            Kind::Parallel => parallel(rw, op),
            Kind::Forall => forall(rw, op),
        }
    }
}

/// convert-scf-to-cf's patterns
pub(crate) type ScfToCfPatterns = (ToCf<ForallLowering>, (ToCf<ParallelLowering>, (ToCf<ForLowering>, (ToCf<IfLowering>, (ToCf<ExecuteRegionLowering>, (ToCf<DoWhileLowering>, (ToCf<WhileLowering>, (ToCf<IndexSwitchLowering>, ()))))))));

/// The scf ops convert-scf-to-cf makes go
pub(crate) type ScfStructured<'a> = (IsOp<scf::ForallOp<'a>>, (IsOp<scf::For<'a>>, (IsOp<scf::If<'a>>, (IsOp<scf::IndexSwitch<'a>>, (IsOp<scf::ParallelOp<'a>>, (IsOp<scf::While<'a>>, (IsOp<scf::ExecuteRegion<'a>>, ())))))));

/// `convert-scf-to-cf`, on any op
pub struct ConvertScfToCf;

impl<'a, O: ScfCfRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ConvertScfToCf {
    const NAME: &'static str = "convert-scf-to-cf";
    const OPTIONS: &'static [&'static str] = &["allow-pattern-rollback"];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let patterns: Selection<'a, O, ScfToCfPatterns> = Selection::all();
        apply_partial_conversion::<O, _, (), ScfStructured<'a>>(ssa, op, &patterns)
    }
}
