use alloc::format;
use alloc::vec;
use alloc::vec::Vec;
use mlirformat::{gpu_hand, scf_hand};

use mlirformat::{AffineExpr, AffineMap, Attribute, EffectKind, Type};

use crate::AffineExpand;
use crate::{Body, ConversionPattern, ConversionPatterns, ConversionRewriter, Mapping, OpId, ValueId};
use mlirformat::{gpu, scf};
use mlirformat::memref;
use mlirformat::{affine_ops, arith};

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

const PROCESSORS: [&str; 7] = ["block_x", "block_y", "block_z", "thread_x", "thread_y", "thread_z", "sequential"];

struct DimMapping {
    processor: usize,
    map: AffineMap,
    bound: AffineMap,
}

impl TryFrom<&Attribute<'_>> for DimMapping {
    type Error = ();

    fn try_from(a: &Attribute<'_>) -> Result<Self, ()> {
        let Attribute::Extended { ext, .. } = a else { return Err(()) };
        let body = ext.body.as_deref().ok_or(())?.trim().trim_start_matches('<').trim_end_matches('>');
        let field = |key: &str| {
            let (_, rest) = body.split_once(&*format!("{key} = ")).ok_or(())?;
            Ok::<&str, ()>(rest.split(", map = ").next().unwrap_or(rest).split(", bound = ").next().unwrap_or(rest).trim())
        };
        let name = field("processor")?;
        let processor = PROCESSORS.iter().position(|p| *p == name).ok_or(())?;
        Ok(Self { processor, map: AffineMap::parse(field("map")?).ok_or(())?, bound: AffineMap::parse(field("bound")?).ok_or(())? })
    }
}

impl DimMapping {
    fn attr<'a>(processor: usize) -> Attribute<'a> {
        Attribute::dialect_with("gpu.loop_dim_map", format_args!("processor = {}, map = (d0) -> (d0), bound = (d0) -> (d0)", PROCESSORS[processor]))
    }
}

impl Body<'_> {
    pub(crate) fn map_parallel(&mut self, op: OpId, level: usize, innermost: bool) {
        if self[op].get("mapping").is_some() || (level == 0 && self.in_parallel(op)) {
            return;
        }
        let n = self[op].typed::<mlirformat::scf::ParallelOp>().map_or(0, |p| p.lower_bound.len());
        let mapped = n.min(3);
        let attrs = (0..n)
            .map(|i| {
                let hw = if i < mapped { if innermost { mapped - 1 - i } else { i } } else { 3 };
                DimMapping::attr(if hw >= 3 || level >= 2 { 6 } else { level * 3 + hw })
            })
            .collect();
        self[op].set("mapping", Attribute::Array(attrs));
        let body = self[self[op].regions()[0]].blocks[0];
        for o in self.block_ops(body) {
            if self[o].is::<scf::ParallelOp>() {
                self.map_parallel(o, (level + 1).min(2), innermost);
            }
        }
    }

    /// Whether `op` is nested in an `scf.parallel`
    fn in_parallel(&self, op: OpId) -> bool {
        let mut p = self.parent_op(op);
        while let Some(o) = p {
            if self[o].is::<scf::ParallelOp>() {
                return true;
            }
            p = self.parent_op(o);
        }
        false
    }

    fn may_alias(&self, a: ValueId, b: ValueId) -> bool {
        let base = |mut v: ValueId| {
            while let Some(d) = self.def_op(v).filter(|d| self[*d].is::<memref::SubViewOp>() || self[*d].is::<memref::CastOp>() || self[*d].is::<memref::ViewOp>() || self[*d].is::<memref::ReinterpretCastOp>() || self[*d].is::<memref::CollapseShapeOp>() || self[*d].is::<memref::ExpandShapeOp>()) {
                v = self[d].operands()[0];
            }
            v
        };
        let (a, b) = (base(a), base(b));
        if a == b {
            return true;
        }
        let alloc = |v: ValueId| self.def_op(v).is_some_and(|d| self[d].is::<memref::AllocOp>() || self[d].is::<memref::AllocaOp>());
        let arg = |v: ValueId| self.def_op(v).is_none();
        !((alloc(a) && alloc(b)) || (alloc(a) && arg(b)) || (arg(a) && alloc(b)))
    }

    fn int_value(&self, v: ValueId) -> Option<i64> {
        self.int_constant(v).map(|i| i as i64)
    }
}

enum Work {
    Op(OpId),
    Leave,
}

pub struct ScfToGpu;

impl ScfToGpu {
    pub fn populate(patterns: &mut ConversionPatterns<'_>) {
        patterns.add(ParallelToLaunch);
    }
}

struct ParallelToLaunch;

impl ParallelToLaunch {
    fn index(cr: &mut Cr<'_, '_, '_>, v: i64) -> ValueId {
        cr.index_constant(v)
    }

    fn independent(cr: &mut Cr<'_, '_, '_>, launch: OpId, v: ValueId) -> Option<ValueId> {
        if Self::launch_independent(&cr.rw.body, launch, v) {
            return Some(v);
        }
        let c = cr.rw.body.int_value(v)?;
        Some(Self::index(cr, c))
    }

    fn launch_independent(b: &Body<'_>, launch: OpId, v: ValueId) -> bool {
        let Some(vr) = b.value_block(v).and_then(|blk| b[blk].parent) else { return false };
        let mut r = b[launch].parent.and_then(|blk| b[blk].parent);
        while let Some(rr) = r {
            if rr == vr {
                return true;
            }
            r = b[b[rr].parent].parent.and_then(|blk| b[blk].parent);
        }
        false
    }

    fn static_upper_bound(cr: &mut Cr<'_, '_, '_>, ub: ValueId) -> Option<ValueId> {
        let b = &cr.rw.body;
        let def = b.def_op(ub)?;
        if b[def].is::<arith::Constant>() && b[ub].ty == Type::Index { Some(ub) } else if b[def].is::<affine_ops::Min>() {
                let map = b.affine_map(def, "map")?;
                let c = map.results.iter().find_map(AffineExpr::as_const)?;
                Some(Self::index(cr, c))
            } else if b[def].is::<arith::MinSI>() {
                let ops = b[def].operands();
                ops.into_iter().find_map(|o| Self::static_upper_bound(cr, o))
            } else if b[def].is::<arith::MulI>() {
                let ops = b[def].operands();
                let l = Self::static_upper_bound(cr, ops[0]).and_then(|v| cr.rw.body.int_value(v))?;
                let r = Self::static_upper_bound(cr, ops[1]).and_then(|v| cr.rw.body.int_value(v))?;
                if (l < 0) != (r < 0) {
                    return None;
                }
                Some(Self::index(cr, l * r))
            } else { None }
    }

    fn process(cr: &mut Cr<'_, '_, '_>, par: OpId, launch: OpId, map: &mut Mapping, work: &mut Vec<Work>, bounds: &mut Vec<(usize, ValueId)>) -> bool {
        let Some(Attribute::Array(mapping)) = cr.rw.body[par].get("mapping") else { return false };
        if cr.rw.body[par].results.len() > 1 {
            return false;
        }
        let loc = cr.rw.body[par].loc();
        let Some(p) = cr.rw.body[par].typed::<mlirformat::scf::ParallelOp>() else { return false };
        let (lbs, ubs, steps) = (p.lower_bound.clone(), p.upper_bound.clone(), p.step.clone());
        let n = lbs.len();
        let entry = cr.rw.body[cr.rw.body[par].regions()[0]].blocks[0];
        let ivs = cr.rw.body[entry].args.clone();
        let launch_args = cr.rw.body[cr.rw.body[cr.rw.body[launch].regions()[0]].blocks[0]].args.clone();
        for (i, attr) in mapping.iter().enumerate().take(n) {
            let (iv, lb, ub, step) = (ivs[i], lbs[i], ubs[i], steps[i]);
            let Ok(dm) = DimMapping::try_from(attr) else { return false };
            let new_index;
            if dm.processor < 6 {
                let operand = launch_args[dm.processor];
                let lower_and_step = AffineMap { dims: 1, syms: 2, results: vec![AffineExpr::Dim(0).mul(AffineExpr::Sym(0)).add(AffineExpr::Sym(1))] };
                let (Some(st), Some(lo)) = (Self::independent(cr, launch, map.get(step)), Self::independent(cr, launch, map.get(lb))) else { return false };
                let m = dm.map.compose(&lower_and_step);
                new_index = cr.emit(affine_ops::Apply { map_operands: alloc::vec![operand, st, lo], map: Attribute::from(&m), operands_ty: cr.ty(operand), result: Type::Index, ..Default::default() });
                let b = &cr.rw.body;
                if !Self::launch_independent(b, launch, lb) && b.int_value(lb).is_none() {
                    return false;
                }
                if !Self::launch_independent(b, launch, step) && b.int_value(step).is_none() {
                    return false;
                }
                let precise = Self::launch_independent(b, launch, ub) || b.int_value(ub).is_some();
                let saved = cr.rw.ip;
                cr.rw.set_before(launch);
                let mut upper = ub;
                if !precise {
                    match Self::static_upper_bound(cr, ub) {
                        Some(u) => upper = u,
                        None => {
                            cr.rw.ip = saved;
                            return false;
                        }
                    }
                }
                let step_map = AffineMap { dims: 1, syms: 2, results: vec![AffineExpr::Dim(0).sub(AffineExpr::Sym(0)).ceil_div(AffineExpr::Sym(1))] };
                let bm = dm.bound.compose(&step_map);
                let (u, l, s) = (Self::independent(cr, launch, map.get(upper)), Self::independent(cr, launch, map.get(lb)), Self::independent(cr, launch, map.get(step)));
                let (Some(u), Some(l), Some(s)) = (u, l, s) else {
                    cr.rw.ip = saved;
                    return false;
                };
                let bound = cr.emit(affine_ops::Apply { map_operands: alloc::vec![u, l, s], map: Attribute::from(&bm), operands_ty: cr.ty(u), result: Type::Index, ..Default::default() });
                if bounds.iter().any(|(p, _)| *p == dm.processor) {
                    cr.rw.ip = saved;
                    return false;
                }
                bounds.push((dm.processor, bound));
                cr.rw.ip = saved;
                if !precise {
                    let cmp = { let v1 = map.get(ub); cr.emit(arith::CmpI { predicate: arith::CmpIPredicate::try_from((2) as i64).expect("case"), lhs: new_index, rhs: v1, ty: cr.ty(new_index), result: Type::I1, ..Default::default() }) };
                    let (then_region, else_region) = (cr.rw.new_region(), cr.rw.new_region());
                    let if_op = cr.rw.emit_with(alloc::boxed::Box::new(scf_hand::If { condition: cmp, then_region, else_region, condition_ty: Type::I1, ..Default::default() }), |b, o| {
                        b[o].set_loc(loc.clone());
                        let then = b.add_region(o);
                        b.add_region(o);
                        let blk = b.add_block(then, &[]);
                        let y = b.emit(scf::YieldOp { ..Default::default() });
                        b.insert(y, blk, None);
                    });
                    let then = cr.rw.body[cr.rw.body[if_op].regions()[0]].blocks[0];
                    cr.rw.set_start(then);
                    work.push(Work::Leave);
                }
            } else {
                let region = cr.rw.new_region();
                let lbt = cr.ty(map.get(lb));
                let for_op = cr.rw.emit_with(alloc::boxed::Box::new(scf_hand::For { lower_bound: map.get(lb), upper_bound: map.get(ub), step: map.get(step), region, lower_bound_ty: lbt, ..Default::default() }), |b, o| {
                    b[o].set_loc(loc.clone());
                    let r = b.add_region(o);
                    let blk = b.add_block(r, &[(Type::Index, loc.clone())]);
                    let y = b.emit(scf::YieldOp { ..Default::default() });
                    b.insert(y, blk, None);
                });
                let blk = cr.rw.body[cr.rw.body[for_op].regions()[0]].blocks[0];
                new_index = cr.rw.body[blk].args[0];
                cr.rw.set_start(blk);
                work.push(Work::Leave);
            }
            map.map(iv, new_index);
        }
        for a in cr.rw.body[par].all_attrs() {
            if a.name == "mapping" || a.name == "operandSegmentSizes" {
                continue;
            }
            cr.rw.body[launch].set(&a.name, a.value.unwrap_or(Attribute::Unit));
        }
        let ops = cr.rw.body.block_ops(entry);
        let (term, rest) = ops.split_last().expect("a terminator");
        if cr.rw.body[*term].is::<scf::ReduceOp>() && cr.rw.body[*term].operands().len() == 1 {
            work.push(Work::Op(*term));
        }
        work.extend(rest.iter().rev().map(|o| Work::Op(*o)));
        true
    }

    fn independent_of(b: &Body<'_>, par: OpId, written: &[ValueId]) -> bool {
        b.ops_in(par).into_iter().all(|o| {
            if b.is_memory_effect_free(o) {
                return true;
            }
            let Some(effects) = b.effects_of(o) else { return true };
            effects.iter().filter(|e| matches!(e.kind, EffectKind::Read | EffectKind::Write)).all(|e| e.value.is_some_and(|v| written.iter().all(|w| !b.may_alias(v, *w))))
        })
    }

    fn lower(cr: &mut Cr<'_, '_, '_>, par: OpId) -> bool {
        cr.rw.body[par].set("SCFToGPU_visited", Attribute::Unit);
        if cr.rw.body.in_parallel(par) {
            return false;
        }
        let loc = cr.rw.body[par].loc();
        cr.rw.set_before(par);
        let one = Self::index(cr, 1);
        let region = cr.rw.new_region();
        let launch = gpu_hand::LaunchOp { grid_size_x: one, grid_size_y: one, grid_size_z: one, block_size_x: one, block_size_y: one, block_size_z: one, body: region, index_ty: Type::Index, i32_ty: Type::int(32), ..Default::default() };
        let launch = cr.rw.emit_with(alloc::boxed::Box::new(launch), |b, o| {
            b[o].set_loc(loc.clone());
            let r = b.add_region(o);
            let blk = b.add_block(r, &vec![(Type::Index, loc.clone()); 12]);
            let t = b.emit(gpu::TerminatorOp { ..Default::default() });
            b[t].set_loc(loc.clone());
            b.insert(t, blk, None);
        });
        let block = cr.rw.body[cr.rw.body[launch].regions()[0]].blocks[0];
        cr.rw.set_start(block);
        let mut map = Mapping::default();
        let mut bounds = Vec::new();
        let mut work = Vec::new();
        if !Self::process(cr, par, launch, &mut map, &mut work, &mut bounds) {
            return false;
        }
        let (mut side_effects, mut left_scope) = (false, false);
        let mut written: Vec<ValueId> = Vec::new();
        while let Some(w) = work.pop() {
            match w {
                Work::Leave => {
                    let ip = cr.rw.ip.expect("an insertion point");
                    let parent = cr.rw.body.block_owner(ip.block).expect("in an op");
                    cr.rw.set_after(parent);
                    left_scope = true;
                    side_effects = false;
                    written.clear();
                }
                Work::Op(op) if cr.rw.body[op].is::<scf::ParallelOp>() => {
                    if side_effects && !Self::independent_of(&cr.rw.body, op, &written) {
                        return false;
                    }
                    if !Self::process(cr, op, launch, &mut map, &mut work, &mut bounds) {
                        return false;
                    }
                }
                Work::Op(op) if cr.rw.body[op].is::<scf::ReduceOp>() => {
                    let Some(parent) = cr.rw.body.parent_op(op).filter(|p| cr.rw.body[*p].is::<scf::ParallelOp>()) else { return false };
                    let operand = cr.rw.body[op].operands()[0];
                    let Some(&value) = map.values.get(&operand) else { return false };
                    if !matches!(cr.rw.body[operand].ty, Type::Integer { signedness: mlirformat::Signedness::Signless, .. } | Type::Float(_)) {
                        return false;
                    }
                    let region = cr.rw.body[op].regions()[0];
                    if !cr.rw.body.used_values_defined_above(region).is_empty() {
                        return false;
                    }
                    let ty = cr.rw.body[value].ty.clone();
                    let body_region = cr.rw.new_region();
                    let red = cr.rw.emit_with(alloc::boxed::Box::new(gpu::AllReduceOp { value, body: body_region, result: ty, ..Default::default() }), |b, o| {
                        b[o].set_loc(loc.clone());
                        b.add_region(o);
                    });
                    let r0 = cr.rw.body[parent].results[0];
                    let rr = cr.rw.body[red].results[0];
                    map.map(r0, rr);
                    let into = cr.rw.body[red].regions()[0];
                    cr.rw.inline_region_before(region, into, None);
                    let first = cr.rw.body[into].blocks[0];
                    let ret = cr.rw.body.last_op(first).expect("a terminator");
                    let v = cr.rw.body[ret].operands()[0];
                    let saved = cr.rw.ip;
                    cr.rw.set_end(first);
                    let y = cr.rw.emit(gpu::YieldOp { values: alloc::vec![v], values_ty: alloc::vec![cr.rw.body[v].ty.clone()], ..Default::default() });
                    let l = cr.rw.body[ret].loc();
                    cr.rw.body[y].set_loc(l);
                    cr.rw.erase_op(ret);
                    cr.rw.ip = saved;
                }
                Work::Op(op) => {
                    let c = cr.rw.clone(op, &mut map);
                    let b = &cr.rw.body;
                    let free = b.is_memory_effect_free(c);
                    if !free && let Some(effects) = b.effects_of(c) {
                        for e in effects.iter().filter(|e| e.kind == EffectKind::Write) {
                            let Some(v) = e.value else { return false };
                            written.push(v);
                        }
                    }
                    side_effects |= !free || !b[c].regions().is_empty();
                    if side_effects && left_scope {
                        return false;
                    }
                }
            }
        }
        for (p, v) in bounds {
            cr.rw.body.set_operand(launch, p, v);
        }
        cr.erase(par);
        true
    }
}

impl ConversionPattern for ParallelToLaunch {
    fn name(&self) -> &str {
        "ParallelToGpuLaunchLowering"
    }

    fn root(&self) -> Option<core::any::TypeId> {
        Some(crate::op_key!(mlirformat::scf::ParallelOp))
    }

    fn rewrite(&self, cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>]) -> bool {
        Self::lower(cr, op)
    }
}
