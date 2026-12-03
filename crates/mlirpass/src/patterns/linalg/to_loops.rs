use alloc::vec;
use alloc::vec::Vec;
use mlirformat::scf_hand;

use mlirformat::{Attribute, Dim, Type};

use mlirformat::interfaces::types::Ofr;
use crate::{Body, Def, GreedyConfig, Mapping, OpId, Pattern, Rewriter, ValueId};
use mlirformat::{AffineExpr, AffineMap};
use mlirformat::{affine, memref, scf};
use mlirformat::linalg;
use mlirformat::{affine_ops, arith};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LinalgLoops {
    Scf,
    Affine,
    Parallel,
}

impl LinalgLoops {
    pub(crate) fn lower(self, body: &mut Body<'_>, op: OpId) {
        let mut set = crate::canonicalization_patterns();
        set.retain(|p| matches!(p.root(), Some("memref.dim" | "tensor.dim" | "affine.apply")));
        set.add(LinalgRewrite(self));
        set.add(FoldAffineOp);
        for r in body[op].regions() {
            body.apply_greedily(r, &set, &GreedyConfig::default());
        }
    }
}

struct LinalgRewrite(LinalgLoops);

impl Pattern for LinalgRewrite {
    fn name(&self) -> &str {
        "LinalgRewritePattern"
    }

    fn root(&self) -> Option<&str> {
        None
    }

    fn rewrite(&self, rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
        if !rw.body[op].name().starts_with("linalg.") || !rw.body.pure_buffer(op) {
            return false;
        }
        let Some(maps) = rw.body.indexing_maps(op) else { return false };
        rw.set_before(op);
        let Some(ranges) = rw.loop_ranges(op, &maps) else { return false };
        let bounds: Vec<[ValueId; 3]> = ranges.iter().map(|r| [rw.ofr_value(&r[0]), rw.ofr_value(&r[1]), rw.ofr_value(&r[2])]).collect();
        let ivs = match self.0 {
            LinalgLoops::Scf => rw.scf_nest(&bounds),
            LinalgLoops::Affine => rw.affine_nest(&bounds),
            LinalgLoops::Parallel => {
                let reductions = rw.body.iterator_reductions(op, &maps);
                let mut ivs = Vec::new();
                rw.parallel_nest(&bounds, &reductions, &mut ivs);
                ivs
            }
        };
        rw.scalar_implementation(op, &maps, &ivs, self.0 == LinalgLoops::Affine);
        rw.index_to_ivs(&ivs);
        rw.erase_op(op);
        true
    }
}

struct FoldAffineOp;

impl Pattern for FoldAffineOp {
    fn name(&self) -> &str {
        "FoldAffineOp"
    }

    fn root(&self) -> Option<&str> {
        Some("affine.apply")
    }

    fn benefit(&self) -> u16 {
        0
    }

    fn rewrite(&self, rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
        let Some(map) = rw.body.affine_map(op, "map") else { return false };
        let ([e], inputs) = (&map.results[..], map.dims + map.syms) else { return false };
        match (e, inputs) {
            (&AffineExpr::Const(c), 0) => {
                rw.replace_by(op, arith::Constant::new(Attribute::index(c), Type::Index));
                true
            }
            (AffineExpr::Dim(_) | AffineExpr::Sym(_), 1) => {
                let v = rw.body[op].operands()[0];
                rw.replace_op(op, &[v]);
                true
            }
            _ => false,
        }
    }
}

impl Body<'_> {
    fn iterator_reductions(&self, op: OpId, maps: &[AffineMap]) -> Vec<bool> {
        let n = maps.first().map_or(0, |m| m.dims);
        if let Some(Attribute::Array(its)) = self[op].get("iterator_types") {
            return its.iter().map(|a| alloc::format!("{a}").contains("reduction")).collect();
        }
        if let Some(dsl) = crate::OpDsl::of(&self[op].name()).filter(|d| !d.rank_polymorphic()) {
            return dsl.reductions.to_vec();
        }
        let inits = self.dps_inits(op).unwrap_or(0..0);
        (0..n).map(|d| !maps[inits.clone()].iter().any(|m| m.uses_dim(d))).collect()
    }
}

type Range = [Ofr; 3];

impl<'a> Rewriter<'_, 'a> {
    fn loop_ranges(&mut self, op: OpId, maps: &[AffineMap]) -> Option<Vec<Range>> {
        let mut sizes = Vec::new();
        for v in self.body[op].operands() {
            let ty = self.body[v].ty.clone();
            for (i, d) in ty.dims().unwrap_or_default().into_iter().enumerate() {
                sizes.push(match Dim::from(d) {
                    Dim::Static(n) => Ofr::C(n),
                    _ => Ofr::V(self.dim(v, i)),
                });
            }
        }
        let results = maps.iter().flat_map(|m| m.results.iter());
        let mut ranges: Vec<Option<Range>> = vec![None; maps.first()?.dims as usize];
        for (e, size) in results.zip(sizes) {
            if let AffineExpr::Dim(d) = e
                && ranges[*d as usize].is_none()
            {
                ranges[*d as usize] = Some([Ofr::C(0), size, Ofr::C(1)]);
            }
        }
        ranges.into_iter().collect()
    }

    fn dim(&mut self, v: ValueId, i: usize) -> ValueId {
        let c = self.index(i64::try_from(i).unwrap_or_default());
        self.emit_or_fold(memref::DimOp::new(v, c, self.body[v].ty.clone(), Type::Index, Type::Index))[0]
    }

    fn index(&mut self, v: i64) -> ValueId {
        let c = self.emit(arith::Constant::new(Attribute::index(v), Type::Index));
        self.body[c].results[0]
    }

    fn ofr_value(&mut self, o: &Ofr) -> ValueId {
        match o {
            Ofr::C(c) => self.index(*c),
            Ofr::V(v) => *v,
        }
    }

    fn scf_nest(&mut self, bounds: &[[ValueId; 3]]) -> Vec<ValueId> {
        let mut ivs = Vec::new();
        for &[lb, ub, step] in bounds {
            let region = self.new_region();
            let lt = self.body[lb].ty.clone();
            let op = scf_hand::For::new(lb, ub, step, alloc::vec![], false, region, lt.clone(), alloc::vec![]);
            let f = self.with_body(alloc::boxed::Box::new(op), &[vec![lt]], &mut |rw, _, a| {
                rw.emit(scf::YieldOp::new(alloc::vec![], alloc::vec![]));
                ivs.push(a[0]);
            });
            let blk = self.body.top_block(f);
            self.set_start(blk);
        }
        ivs
    }

    fn affine_nest(&mut self, bounds: &[[ValueId; 3]]) -> Vec<ValueId> {
        let mut ivs = Vec::new();
        for &[lb, ub, step] in bounds {
            let constant = |rw: &Self, v: ValueId| rw.body.int_constant(v).and_then(|c| i64::try_from(c).ok());
            let step = constant(self, step).unwrap_or(1);
            let ((lbs, lmap), (ubs, umap)) = match (constant(self, lb), constant(self, ub)) {
                (Some(l), Some(u)) => ((alloc::vec![], AffineMap::constant(l)), (alloc::vec![], AffineMap::constant(u))),
                _ => ((alloc::vec![lb], AffineMap::identity(1)), (alloc::vec![ub], AffineMap::identity(1))),
            };
            let region = self.new_region();
            let op = affine_ops::For::new(lbs, ubs, alloc::vec![], Attribute::from(&lmap), Attribute::from(&umap), Attribute::index(step), region, Type::Index, Type::Index, alloc::vec![]);
            let f = self.with_body(alloc::boxed::Box::new(op), &[vec![Type::Index]], &mut |rw, _, a| {
                rw.emit(affine::AffineYieldOp::new(alloc::vec![], alloc::vec![]));
                ivs.push(a[0]);
            });
            let blk = self.body.top_block(f);
            self.set_start(blk);
        }
        ivs
    }

    fn parallel_nest(&mut self, bounds: &[[ValueId; 3]], reductions: &[bool], ivs: &mut Vec<ValueId>) {
        if bounds.is_empty() {
            return;
        }
        let n = reductions.iter().take_while(|r| !**r).count();
        if n == 0 {
            ivs.extend(self.scf_nest(&bounds[..1]));
            return self.parallel_nest(&bounds[1..], &reductions[1..], ivs);
        }
        let [lbs, ubs, steps] = [0, 1, 2].map(|k| bounds[..n].iter().map(|b| b[k]).collect::<Vec<_>>());
        let region = self.new_region();
        let op = scf::ParallelOp::new(lbs, ubs, steps, alloc::vec![], region, Type::Index, Type::Index, Type::Index, alloc::vec![], alloc::vec![]);
        let p = self.with_body(alloc::boxed::Box::new(op), &[vec![Type::Index; n]], &mut |rw, _, a| {
            rw.emit(scf::ReduceOp::new(alloc::vec![], alloc::vec::Vec::new(), alloc::vec![]));
            ivs.extend_from_slice(a);
        });
        let blk = self.body.top_block(p);
        self.set_start(blk);
        self.parallel_nest(&bounds[n..], &reductions[n..], ivs);
    }

    fn applies(&mut self, map: &AffineMap, vals: &[ValueId]) -> Vec<ValueId> {
        map.results
            .iter()
            .map(|e| {
                let mut m = AffineMap { dims: map.dims, syms: map.syms, results: vec![e.clone()] };
                let mut ops: crate::Ids<ValueId> = vals.into();
                self.body.canonicalize_map_or_set(&mut m, &mut ops);
                let a = { let o_: &[ValueId] = &ops; self.emit(affine_ops::Apply::new(o_[0..].to_vec(), Attribute::from(&m), Type::Index, Type::Index)) };
                self.body[a].results[0]
            })
            .collect()
    }

    fn scalar_implementation(&mut self, op: OpId, maps: &[AffineMap], ivs: &[ValueId], affine: bool) {
        let inits = self.body.dps_inits(op).unwrap_or(0..0);
        let operands = self.body[op].operands();
        let mut indexed = Vec::new();
        for (i, v) in operands.iter().enumerate() {
            if !inits.contains(&i) && self.body[*v].ty.dims().is_none() {
                indexed.push(*v);
                continue;
            }
            let at = self.applies(&maps[i], ivs);
            indexed.push(self.load(*v, &at, affine));
        }
        let outs: Vec<(ValueId, Vec<ValueId>)> = inits.map(|i| (operands[i], self.applies(&maps[i], ivs))).collect();
        let block = self.body.top_block(op);
        let mut map = Mapping::default();
        for (a, v) in self.body[block].args.clone().into_iter().zip(indexed) {
            map.map(a, v);
        }
        let ops = self.body.block_ops(block);
        let Some((yielded, payload)) = ops.split_last() else { return };
        for o in payload {
            self.clone(*o, &mut map);
        }
        for (v, (buffer, at)) in self.body[*yielded].operands().into_iter().zip(outs) {
            let value = map.get(v);
            let (vt, bt) = (self.body[value].ty.clone(), self.body[buffer].ty.clone());
            if affine {
                let m = self.access_map(buffer);
                self.emit(affine_ops::Store::new(value, buffer, at.to_vec(), m, bt, Type::Index, vt));
            } else {
                self.emit(memref::StoreOp::new(value, buffer, at.to_vec(), None, None, vt, bt, Type::Index));
            }
        }
    }

    fn load(&mut self, v: ValueId, at: &[ValueId], affine: bool) -> ValueId {
        let ty = self.body[v].ty.element_type().clone();
        let vt = self.body[v].ty.clone();
        if affine {
            let m = self.access_map(v);
            self.put(affine_ops::Load::new(v, at.to_vec(), m, vt, Type::Index, ty))
        } else {
            self.put(memref::LoadOp::new(v, at.to_vec(), None, None, None, vt, Type::Index, ty))
        }
    }

    fn access_map(&self, memref: ValueId) -> Attribute<'a> {
        let rank = self.body[memref].ty.dims().map_or(0, |d| d.len());
        Attribute::from(&AffineMap::identity(u32::try_from(rank).unwrap_or_default()))
    }

    fn index_to_ivs(&mut self, ivs: &[ValueId]) {
        let Some(&last) = ivs.last() else { return };
        let Def::Arg(block, _) = self.body[last].def else { return };
        for o in self.body.block_ops(block) {
            if self.body[o].is::<linalg::IndexOp>()
                && let Some(d) = self.body[o].get("dim").and_then(|d| d.int().ok()).and_then(|d| usize::try_from(d).ok())
            {
                self.replace_op(o, &[ivs[d]]);
            }
        }
    }
}
