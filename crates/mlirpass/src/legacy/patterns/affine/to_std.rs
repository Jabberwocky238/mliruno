use alloc::vec;
use alloc::vec::Vec;
use mlirformat::scf_hand;
use mlirformat::vector;

use crate::patterns;
use mlirformat::{affine, affine_ops, arith, Attribute, Type};

use crate::{Build, ConversionRewriter, OpId, ValueId};
use mlirformat::{AffineBin, AffineExpr, AffineMap};
use mlirformat::{memref, scf};

pub trait AffineExpand<'a>: Build<'a> {
    fn index_constant(&mut self, v: i64) -> ValueId {
        let o = self.make_op(alloc::boxed::Box::new(arith::Constant { value: Attribute::index(v), result: Type::Index, ..Default::default() }));
        self.body()[o].results[0]
    }

    fn muli(&mut self, a: ValueId, b: ValueId, flags: &str) -> ValueId {
        let ty = self.body()[a].ty.clone();
        self.put(arith::MulI { lhs: a, rhs: b, overflow_flags: Some(Attribute::dialect("arith.overflow", flags)), result: ty, ..Default::default() })
    }

    fn addi(&mut self, a: ValueId, b: ValueId, flags: &str) -> ValueId {
        let ty = self.body()[a].ty.clone();
        self.put(arith::AddI { lhs: a, rhs: b, overflow_flags: Some(Attribute::dialect("arith.overflow", flags)), result: ty, ..Default::default() })
    }

    fn cmpi(&mut self, pred: i64, a: ValueId, b: ValueId) -> ValueId {
        self.put(arith::CmpI { predicate: arith::CmpIPredicate::try_from((pred) as i64).expect("case"), lhs: a, rhs: b, ty: self.body()[a].ty.clone(), result: Type::int(1), ..Default::default() })
    }

    fn select(&mut self, c: ValueId, t: ValueId, f: ValueId) -> ValueId {
        let ty = self.body()[t].ty.clone();
        self.put(arith::Select { condition: c, true_value: t, false_value: f, condition_ty: self.body()[c].ty.clone(), result: ty, ..Default::default() })
    }

    fn expand(&mut self, e: &AffineExpr, dims: &[ValueId], syms: &[ValueId]) -> Option<ValueId> {
        Some(match e {
            AffineExpr::Const(c) => self.index_constant(*c),
            AffineExpr::Dim(d) => dims[*d as usize],
            AffineExpr::Sym(s) => syms[*s as usize],
            AffineExpr::Bin(k, l, r) => {
                if matches!(k, AffineBin::Mod | AffineBin::FloorDiv | AffineBin::CeilDiv) && r.as_const().is_some_and(|c| c <= 0) {
                    return None;
                }
                let lhs = self.expand(l, dims, syms)?;
                let rhs = self.expand(r, dims, syms)?;
                match k {
                    AffineBin::Add => self.put(arith::AddI { lhs, rhs, result: self.body()[lhs].ty.clone(), ..Default::default() }),
                    AffineBin::Mul => self.muli(lhs, rhs, NSW),
                    AffineBin::Mod => {
                        let rem = self.put(arith::RemSI { lhs, rhs, result: self.body()[lhs].ty.clone(), ..Default::default() });
                        let zero = self.index_constant(0);
                        let neg = self.cmpi(2, rem, zero);
                        let corrected = self.put(arith::AddI { lhs: rem, rhs, result: self.body()[rem].ty.clone(), ..Default::default() });
                        self.select(neg, corrected, rem)
                    }
                    AffineBin::FloorDiv => {
                        let zero = self.index_constant(0);
                        let none = self.index_constant(-1);
                        let neg = self.cmpi(2, lhs, zero);
                        let nd = self.put(arith::SubI { lhs: none, rhs: lhs, result: self.body()[none].ty.clone(), ..Default::default() });
                        let dividend = self.select(neg, nd, lhs);
                        let q = self.put(arith::DivSI { lhs: dividend, rhs, result: self.body()[dividend].ty.clone(), ..Default::default() });
                        let cq = self.put(arith::SubI { lhs: none, rhs: q, result: self.body()[none].ty.clone(), ..Default::default() });
                        self.select(neg, cq, q)
                    }
                    AffineBin::CeilDiv => {
                        let zero = self.index_constant(0);
                        let one = self.index_constant(1);
                        let np = self.cmpi(3, lhs, zero);
                        let negated = self.put(arith::SubI { lhs: zero, rhs: lhs, result: self.body()[zero].ty.clone(), ..Default::default() });
                        let dec = self.put(arith::SubI { lhs, rhs: one, result: self.body()[lhs].ty.clone(), ..Default::default() });
                        let dividend = self.select(np, negated, dec);
                        let q = self.put(arith::DivSI { lhs: dividend, rhs, result: self.body()[dividend].ty.clone(), ..Default::default() });
                        let nq = self.put(arith::SubI { lhs: zero, rhs: q, result: self.body()[zero].ty.clone(), ..Default::default() });
                        let iq = self.put(arith::AddI { lhs: q, rhs: one, result: self.body()[q].ty.clone(), ..Default::default() });
                        self.select(np, nq, iq)
                    }
                }
            }
        })
    }

    fn expand_map(&mut self, map: &AffineMap, operands: &[ValueId]) -> Option<Vec<ValueId>> {
        let (dims, syms) = operands.split_at(map.dims as usize);
        map.results.iter().map(|e| self.expand(e, dims, syms)).collect()
    }

    fn min_max(&mut self, map: &AffineMap, operands: &[ValueId], max: bool) -> Option<ValueId> {
        let values = self.expand_map(map, operands)?;
        let mut v = values[0];
        for x in &values[1..] {
            let ty = self.body()[v].ty.clone();
            v = if max { self.put(arith::MaxSI { lhs: v, rhs: *x, result: ty, ..Default::default() }) } else { self.put(arith::MinSI { lhs: v, rhs: *x, result: ty, ..Default::default() }) };
        }
        Some(v)
    }
}

impl<'a, B: Build<'a>> AffineExpand<'a> for B {}

pub struct AffineToStd;

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

const NSW: &str = "<nsw>";
const NSW_NUW: &str = "<nsw, nuw>";

#[patterns]
impl AffineToStd {
    fn map_of(cr: &Cr<'_, '_, '_>, op: OpId, name: &str) -> Option<AffineMap> {
        cr.rw.body.affine_map(op, name)
    }

    #[convert(affine_ops::Apply)]
    fn apply<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: affine_ops::Apply<'a>) -> bool {
        let Some(map) = Self::map_of(cr, op, "map") else { return false };
        let ops = cr.rw.body[op].operands();
        let Some(v) = cr.expand_map(&map, &ops) else { return false };
        cr.replace_values(op, &v);
        true
    }

    #[convert(affine_ops::Min)]
    fn min<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: affine_ops::Min<'a>) -> bool {
        Self::min_or_max(cr, op, false)
    }

    #[convert(affine_ops::Max)]
    fn max<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: affine_ops::Max<'a>) -> bool {
        Self::min_or_max(cr, op, true)
    }

    fn min_or_max(cr: &mut Cr<'_, '_, '_>, op: OpId, max: bool) -> bool {
        let Some(map) = Self::map_of(cr, op, "map") else { return false };
        let ops = cr.rw.body[op].operands();
        let Some(v) = cr.min_max(&map, &ops, max) else { return false };
        cr.replace_values(op, &[v]);
        true
    }

    /// The memref indices `map` gives of `indices`
    fn indices(cr: &mut Cr<'_, '_, '_>, map: &Attribute<'_>, indices: &[ValueId]) -> Option<Vec<ValueId>> {
        let map = AffineMap::try_from(map).ok()?;
        cr.expand_map(&map, indices)
    }

    #[convert(affine_ops::Load)]
    fn load<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], l: affine_ops::Load<'a>) -> bool {
        let Some(idx) = Self::indices(cr, &l.map, &l.indices) else { return false };
        cr.replace_by(op, memref::LoadOp { memref: l.memref, indices: idx, memref_ty: l.memref_ty, indices_ty: Type::Index, result: l.result, ..Default::default() });
        true
    }

    #[convert(affine_ops::Store)]
    fn store<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], s: affine_ops::Store<'a>) -> bool {
        let Some(idx) = Self::indices(cr, &s.map, &s.indices) else { return false };
        let vt = cr.ty(s.value);
        cr.replace_by(op, memref::StoreOp { value: s.value, memref: s.memref, indices: idx, value_ty: vt, memref_ty: s.memref_ty, indices_ty: Type::Index, ..Default::default() });
        true
    }

    #[convert(affine::AffineVectorLoadOp)]
    fn vector_load<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], l: affine::AffineVectorLoadOp<'a>) -> bool {
        let Some(idx) = Self::indices(cr, &l.map, &l.indices) else { return false };
        cr.replace_by(op, vector::LoadOp { base: l.memref, indices: idx, base_ty: l.memref_ty, indices_ty: Type::Index, result: l.result, ..Default::default() });
        true
    }

    #[convert(affine::AffineVectorStoreOp)]
    fn vector_store<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], s: affine::AffineVectorStoreOp<'a>) -> bool {
        let Some(idx) = Self::indices(cr, &s.map, &s.indices) else { return false };
        cr.replace_by(op, vector::StoreOp { value_to_store: s.value, base: s.memref, indices: idx, value_to_store_ty: s.value_ty, base_ty: s.memref_ty, indices_ty: Type::Index, ..Default::default() });
        true
    }

    #[convert(affine::AffinePrefetchOp)]
    fn prefetch<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], p: affine::AffinePrefetchOp<'a>) -> bool {
        let Some(idx) = Self::indices(cr, &p.map, &p.indices) else { return false };
        cr.replace_by(op, memref::PrefetchOp { memref: p.memref, indices: idx, is_write: p.is_write, locality_hint: p.locality_hint, is_data_cache: p.is_data_cache, memref_ty: p.memref_ty, indices_ty: Type::Index, ..Default::default() });
        true
    }

    #[convert(affine::AffineYieldOp)]
    fn yield_op<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: affine::AffineYieldOp<'a>) -> bool {
        if cr.rw.body.parent_op(op).is_some_and(|p| cr.rw.body[p].is::<scf::ParallelOp>()) {
            return false;
        }
        let ops = cr.rw.body[op].operands();
        { let o_: &[ValueId] = &ops; cr.replace_by(op, scf::YieldOp { results: o_[0..].to_vec(), results_ty: cr.rw.body.types(&o_[0..]), ..Default::default() }) };
        true
    }

    #[convert(affine_ops::For)]
    fn for_op<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], f: affine_ops::For<'a>) -> bool {
        let (lbo, ubo, inits) = (&f.lower_bound_operands[..], &f.upper_bound_operands[..], &f.inits[..]);
        let (Ok(lbm), Ok(ubm)) = (AffineMap::try_from(&f.lower_bound_map), AffineMap::try_from(&f.upper_bound_map)) else { return false };
        let step = cr.rw.body.for_step(op);
        let Some(lb) = cr.min_max(&lbm, lbo, true) else { return false };
        let Some(ub) = cr.min_max(&ubm, ubo, false) else { return false };
        let st = cr.index_constant(step);
        let types = cr.rw.body.types(&cr.rw.body[op].results.clone());
        let region = cr.rw.new_region();
        let new = cr.rw.emit_with(alloc::boxed::Box::new(scf_hand::For { lower_bound: lb, upper_bound: ub, step: st, init_args: inits.to_vec(), region, lower_bound_ty: Type::Index, results: types, ..Default::default() }), |b, f| {
            b.add_region(f);
        });
        let (from, into) = (cr.rw.body[op].regions()[0], cr.rw.body[new].regions()[0]);
        cr.inline_region(from, into, None);
        let r = cr.rw.body[new].results.clone();
        cr.replace_values(op, &r);
        true
    }

    #[convert(affine_ops::If)]
    fn if_op<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: affine_ops::If<'a>) -> bool {
        let Some(set) = cr.rw.body.integer_set(op, "condition") else { return false };
        let zero = cr.index_constant(0);
        let ops = cr.rw.body[op].operands();
        let (dims, syms) = ops.split_at(set.dims as usize);
        let mut cond: Option<ValueId> = None;
        for (e, eq) in &set.constraints {
            let Some(v) = cr.expand(e, dims, syms) else { return false };
            let c = cr.cmpi(if *eq { 0 } else { 5 }, v, zero);
            cond = Some(match cond {
                Some(p) => cr.emit(arith::AndI { lhs: p, rhs: c, result: cr.ty(p), ..Default::default() }),
                None => c,
            });
        }
        let cond = match cond {
            Some(c) => c,
            None => cr.emit(arith::Constant { value: Attribute::Bool(true), result: Type::int(1), ..Default::default() }),
        };
        let types = cr.rw.body.types(&cr.rw.body[op].results.clone());
        let new = { let __region_then_region = cr.rw.new_region(); let __region_else_region = cr.rw.new_region(); cr.rw.emit_with(alloc::boxed::Box::new(scf_hand::If { condition: cond, then_region: __region_then_region, else_region: __region_else_region, condition_ty: Type::I1, results: (types).to_vec(), ..Default::default() }), |b, f| {
            b.add_region(f);
            b.add_region(f);
        }) };
        for i in 0..2 {
            let (from, into) = (cr.rw.body[op].regions()[i], cr.rw.body[new].regions()[i]);
            cr.inline_region(from, into, None);
        }
        let r = cr.rw.body[new].results.clone();
        cr.replace_values(op, &r);
        true
    }

    #[convert(affine::AffineDmaStartOp)]
    fn dma_start<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: affine::AffineDmaStartOp<'a>) -> bool {
        let maps = ["src_map", "dst_map", "tag_map"].map(|n| Self::map_of(cr, op, n));
        let [Some(src), Some(dst), Some(tag)] = maps else { return false };
        let ops = cr.rw.body[op].operands();
        let inputs = |m: &AffineMap| (m.dims + m.syms) as usize;
        let src_at = 0;
        let dst_at = src_at + 1 + inputs(&src);
        let tag_at = dst_at + 1 + inputs(&dst);
        let num_at = tag_at + 1 + inputs(&tag);
        let Some(si) = cr.expand_map(&src, &ops[src_at + 1..dst_at]) else { return false };
        let Some(di) = cr.expand_map(&dst, &ops[dst_at + 1..tag_at]) else { return false };
        let Some(ti) = cr.expand_map(&tag, &ops[tag_at + 1..num_at]) else { return false };
        let mut operands = vec![ops[src_at]];
        operands.extend(si);
        operands.push(ops[dst_at]);
        operands.extend(di);
        operands.push(ops[num_at]);
        operands.push(ops[tag_at]);
        operands.extend(ti);
        operands.extend_from_slice(&ops[num_at + 1..]);
        { let o_: &[ValueId] = &operands; cr.replace_by(op, memref::DmaStartOp { operands: o_[0..].to_vec(), operands_ty: cr.rw.body.types(&o_[0..]), ..Default::default() }) };
        true
    }

    #[convert(affine::AffineDmaWaitOp)]
    fn dma_wait<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: affine::AffineDmaWaitOp<'a>) -> bool {
        let Some(tag) = Self::map_of(cr, op, "tag_map") else { return false };
        let ops = cr.rw.body[op].operands();
        let n = (tag.dims + tag.syms) as usize;
        let Some(ti) = cr.expand_map(&tag, &ops[1..1 + n]) else { return false };
        let mut operands = vec![ops[0]];
        operands.extend(ti);
        operands.extend_from_slice(&ops[1 + n..]);
        { let o_: &[ValueId] = &operands; cr.replace_by(op, memref::DmaWaitOp { tag_mem_ref: o_[0], tag_indices: o_[1..o_.len() - 1].to_vec(), num_elements: o_[o_.len() - 1], tag_mem_ref_ty: cr.ty(o_[0]), tag_indices_ty: Type::Index, num_elements_ty: Type::Index, ..Default::default() }) };
        true
    }

    #[convert(affine_ops::Parallel)]
    fn parallel<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: affine_ops::Parallel<'a>) -> bool {
        let (Some(lbm), Some(ubm)) = (Self::map_of(cr, op, "lowerBoundsMap"), Self::map_of(cr, op, "upperBoundsMap")) else { return false };
        let b = &*cr.rw.body;
        let groups = |n: &str| b[op].get(n).and_then(|a| mlirformat::Const::try_from(&a).ok()).and_then(|c| c.ints());
        let ints = |n: &str| b[op].get(n).as_ref().and_then(Attribute::int_values);
        let (Some(lg), Some(ug), Some(steps), Some(reductions)) = (groups("lowerBoundsGroups"), groups("upperBoundsGroups"), ints("steps"), ints("reductions")) else { return false };
        let Some(kinds) = reductions.iter().map(|k| Reduction::of(*k)).collect::<Option<Vec<_>>>() else { return false };
        let ops = b[op].operands();
        let (lbo, ubo) = ops.split_at((lbm.dims + lbm.syms) as usize);
        let sub = |m: &AffineMap, groups: &[i64], i: usize| {
            let start: i64 = groups[..i].iter().sum();
            AffineMap { dims: m.dims, syms: m.syms, results: m.results[start as usize..(start + groups[i]) as usize].to_vec() }
        };
        let (mut lbs, mut ubs) = (Vec::new(), Vec::new());
        for i in 0..lg.len() {
            let Some(l) = cr.min_max(&sub(&lbm, &lg, i), lbo, true) else { return false };
            lbs.push(l);
            let Some(u) = cr.min_max(&sub(&ubm, &ug, i), ubo, false) else { return false };
            ubs.push(u);
        }
        let steps: Vec<ValueId> = steps.iter().map(|s| cr.index_constant(*s)).collect();
        let types = cr.rw.body.types(&cr.rw.body[op].results.clone());
        let mut inits = Vec::new();
        for (k, ty) in kinds.iter().zip(&types) {
            let Some(v) = k.identity(ty) else { return false };
            inits.push(cr.emit(arith::Constant { value: v, result: ty.clone(), ..Default::default() }));
        }
        let region = cr.rw.new_region();
        let init_types = cr.rw.body.types(&inits);
        let new = cr.rw.emit_with(alloc::boxed::Box::new(scf::ParallelOp { lower_bound: lbs, upper_bound: ubs, step: steps, init_vals: inits.to_vec(), region, lower_bound_ty: Type::Index, upper_bound_ty: Type::Index, step_ty: Type::Index, init_vals_ty: init_types, results: types.clone(), ..Default::default() }), |b, f| {
            b.add_region(f);
        });
        let (from, into) = (cr.rw.body[op].regions()[0], cr.rw.body[new].regions()[0]);
        cr.inline_region(from, into, None);
        let block = cr.rw.body[into].blocks[0];
        let Some(term) = cr.terminator(block) else { return false };
        let yielded = cr.rw.body[term].operands();
        cr.rw.set_before(term);
        let yielded_types = cr.rw.body.types(&yielded);
        let reduce = cr.rw.emit_with(alloc::boxed::Box::new(scf::ReduceOp { operands: yielded.to_vec(), operands_ty: yielded_types, ..Default::default() }), |b, r| {
            for v in &yielded {
                let region = b.add_region(r);
                let ty = b[*v].ty.clone();
                b.add_block(region, &[(ty.clone(), None), (ty, None)]);
            }
        });
        for (i, k) in kinds.iter().enumerate() {
            let region = cr.rw.body[reduce].regions()[i];
            let blk = cr.rw.body[region].blocks[0];
            let (l, r) = (cr.rw.body[blk].args[0], cr.rw.body[blk].args[1]);
            cr.rw.set_end(blk);
            let v = cr.rw.emit_box(k.op(l, r, cr.rw.body[l].ty.clone()));
            let v = cr.rw.body[v].results[0];
            cr.rw.emit(scf::ReduceReturnOp { result: v, result_ty: cr.rw.body[v].ty.clone(), ..Default::default() });
        }
        cr.erase(term);
        let r = cr.rw.body[new].results.clone();
        cr.replace_values(op, &r);
        true
    }

    fn strides(cr: &mut Cr<'_, '_, '_>, dynamic: &[ValueId], basis: &[i64], non_negative: bool) -> Vec<ValueId> {
        if basis.is_empty() {
            return Vec::new();
        }
        let flags = if non_negative { NSW_NUW } else { NSW };
        let mut out = Vec::new();
        let mut di = dynamic.len();
        let mut dyn_part: Option<ValueId> = None;
        let mut static_part = 1i64;
        for e in basis.iter().rev() {
            if *e == i64::MIN {
                dyn_part = Some(match dyn_part {
                    Some(p) => cr.muli(p, dynamic[di - 1], flags),
                    None => dynamic[di - 1],
                });
                di -= 1;
            } else {
                static_part *= e;
            }
            match dyn_part {
                Some(p) if static_part == 1 => out.push(p),
                _ => {
                    let mut s = cr.index_constant(static_part);
                    if let Some(p) = dyn_part {
                        s = cr.muli(p, s, flags);
                    }
                    out.push(s);
                }
            }
        }
        out.reverse();
        out
    }

    #[convert(affine::AffineDelinearizeIndexOp)]
    fn delinearize<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: affine::AffineDelinearizeIndexOp<'a>) -> bool {
        let b = &*cr.rw.body;
        let idx = b[op].operands()[0];
        let n = b[op].results.len();
        let mut basis = b.dense_i64(op, "static_basis");
        if n == basis.len() {
            basis.remove(0);
        }
        if n == 1 {
            cr.replace_values(op, &[idx]);
            return true;
        }
        let dynamic = b[op].operands()[1..].to_vec();
        let strides = Self::strides(cr, &dynamic, &basis, true);
        let zero = cr.index_constant(0);
        let mut results = vec![cr.emit(arith::FloorDivSI { lhs: idx, rhs: strides[0], result: cr.ty(idx), ..Default::default() })];
        let modterm = |cr: &mut Cr<'_, '_, '_>, s: ValueId| {
            let rem = cr.emit(arith::RemSI { lhs: idx, rhs: s, result: cr.ty(idx), ..Default::default() });
            let neg = cr.cmpi(2, rem, zero);
            let corrected = cr.addi(rem, s, NSW);
            cr.select(neg, corrected, rem)
        };
        for i in 0..strides.len() - 1 {
            let m = modterm(cr, strides[i]);
            results.push(cr.emit(arith::DivSI { lhs: m, rhs: strides[i + 1], result: cr.ty(m), ..Default::default() }));
        }
        let last = *strides.last().expect("strides");
        results.push(modterm(cr, last));
        cr.replace_values(op, &results);
        true
    }

    fn invariant_loops(cr: &Cr<'_, '_, '_>, op: OpId, v: ValueId) -> i64 {
        let b = &*cr.rw.body;
        let def_owner = match b[v].def {
            crate::Def::Result(o, _) => b.parent_op(o),
            crate::Def::Arg(blk, _) => b.block_owner(blk),
        };
        let mut n = 0;
        let mut cur = op;
        loop {
            let mut p = b.parent_op(cur);
            while let Some(x) = p.filter(|x| b.loop_regions(*x).is_none()) {
                p = b.parent_op(x);
            }
            let Some(l) = p else { break };
            if def_owner.is_some_and(|o| b.is_ancestor(l, o)) {
                break;
            }
            cur = l;
            n += 1;
        }
        n
    }

    #[convert(affine::AffineLinearizeIndexOp)]
    fn linearize<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], l: affine::AffineLinearizeIndexOp<'a>) -> bool {
        let multi = l.multi_index.clone();
        if multi.is_empty() {
            cr.replace_by(op, arith::Constant { value: Attribute::index(0), result: Type::Index, ..Default::default() });
            return true;
        }
        let dynamic = l.dynamic_basis.clone();
        let mut basis = crate::view_like::statics(&l.static_basis);
        if multi.len() == basis.len() {
            basis.remove(0);
        }
        let disjoint = l.disjoint;
        let strides = Self::strides(cr, &dynamic, &basis, disjoint);
        let mut scaled = Vec::new();
        for (s, i) in strides.iter().zip(&multi) {
            let v = cr.muli(*i, *s, NSW);
            scaled.push((v, Self::invariant_loops(cr, op, *i)));
        }
        let last = *multi.last().expect("an index");
        scaled.push((last, Self::invariant_loops(cr, op, last)));
        scaled.sort_by(|a, b| b.1.cmp(&a.1));
        let mut r = scaled[0].0;
        for (v, _) in &scaled[1..] {
            r = cr.addi(r, *v, NSW);
        }
        cr.replace_values(op, &[r]);
        true
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Reduction {
    AddF,
    AddI,
    AndI,
    MaximumF,
    MaxNumF,
    MaxS,
    MaxU,
    MinimumF,
    MinNumF,
    MinS,
    MinU,
    MulF,
    MulI,
    OrI,
    XorI,
}

impl Reduction {
    const TABLE: [(i64, Reduction); 15] = [
        (0, Reduction::AddF),
        (1, Reduction::AddI),
        (2, Reduction::AndI),
        (4, Reduction::MaximumF),
        (5, Reduction::MaxNumF),
        (6, Reduction::MaxS),
        (7, Reduction::MaxU),
        (8, Reduction::MinimumF),
        (9, Reduction::MinNumF),
        (10, Reduction::MinS),
        (11, Reduction::MinU),
        (12, Reduction::MulF),
        (13, Reduction::MulI),
        (14, Reduction::OrI),
        (15, Reduction::XorI),
    ];

    fn of(k: i64) -> Option<Self> {
        Self::TABLE.iter().find(|(n, _)| *n == k).map(|(_, r)| *r)
    }

    /// The arith op combining `l` and `r` as this reduction does
    fn op<'a>(self, l: ValueId, r: ValueId, ty: Type<'a>) -> alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a> {
        use alloc::boxed::Box;
        match self {
            Reduction::AddF => Box::new(arith::AddF { lhs: l, rhs: r, result: ty, ..Default::default() }),
            Reduction::AddI => Box::new(arith::AddI { lhs: l, rhs: r, result: ty, ..Default::default() }),
            Reduction::AndI => Box::new(arith::AndI { lhs: l, rhs: r, result: ty, ..Default::default() }),
            Reduction::MaximumF => Box::new(arith::MaximumF { lhs: l, rhs: r, result: ty, ..Default::default() }),
            Reduction::MaxNumF => Box::new(arith::MaxNumF { lhs: l, rhs: r, result: ty, ..Default::default() }),
            Reduction::MaxS => Box::new(arith::MaxSI { lhs: l, rhs: r, result: ty, ..Default::default() }),
            Reduction::MaxU => Box::new(arith::MaxUI { lhs: l, rhs: r, result: ty, ..Default::default() }),
            Reduction::MinimumF => Box::new(arith::MinimumF { lhs: l, rhs: r, result: ty, ..Default::default() }),
            Reduction::MinNumF => Box::new(arith::MinNumF { lhs: l, rhs: r, result: ty, ..Default::default() }),
            Reduction::MinS => Box::new(arith::MinSI { lhs: l, rhs: r, result: ty, ..Default::default() }),
            Reduction::MinU => Box::new(arith::MinUI { lhs: l, rhs: r, result: ty, ..Default::default() }),
            Reduction::MulF => Box::new(arith::MulF { lhs: l, rhs: r, result: ty, ..Default::default() }),
            Reduction::MulI => Box::new(arith::MulI { lhs: l, rhs: r, result: ty, ..Default::default() }),
            Reduction::OrI => Box::new(arith::OrI { lhs: l, rhs: r, result: ty, ..Default::default() }),
            Reduction::XorI => Box::new(arith::XOrI { lhs: l, rhs: r, result: ty, ..Default::default() }),
        }
    }

    fn identity<'a>(self, ty: &Type<'a>) -> Option<Attribute<'a>> {
        use mlirformat::{ApFloat, ApInt, Const, Scalar};
        let float = |f: fn(mlirformat::FloatKind) -> Option<ApFloat>| match ty {
            Type::Float(k) => f(*k).map(|v| Const::scalar(Scalar::Float(v), ty.clone()).into()),
            _ => None,
        };
        let int = |f: fn(u32) -> ApInt| ty.int_width().map(|(w, _)| Const::scalar(Scalar::Int(f(w)), ty.clone()).into());
        match self {
            Reduction::AddF | Reduction::AddI | Reduction::MaxU | Reduction::OrI | Reduction::XorI => Scalar::zero(ty).map(|z| Const::scalar(z, ty.clone()).into()),
            Reduction::AndI | Reduction::MinU => int(|w| ApInt::new(w, -1)),
            Reduction::MaxS => int(|w| ApInt::from_bits(w, 1u128 << (w - 1))),
            Reduction::MinS => int(|w| ApInt::from_bits(w, (1u128 << (w - 1)) - 1)),
            Reduction::MulI => int(|w| ApInt::new(w, 1)),
            Reduction::MulF => float(|k| ApFloat::from_f64(k, 1.0)),
            Reduction::MaximumF => float(|k| ApFloat::from_f64(k, f64::NEG_INFINITY)),
            Reduction::MinimumF => float(|k| ApFloat::from_f64(k, f64::INFINITY)),
            Reduction::MaxNumF => float(|k| Some(ApFloat::nan(k).neg())),
            Reduction::MinNumF => float(|k| Some(ApFloat::nan(k))),
        }
    }
}
