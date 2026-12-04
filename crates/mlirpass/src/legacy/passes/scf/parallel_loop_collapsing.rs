use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlirformat::interfaces::types::Ofr;
use mlirformat::{arith, scf, AffineExpr, AffineMap, Attribute, Error, Type};

use crate::{Body, OpId, Quiet, Rewriter, Run, ValueId};

/// TestSCFParallelLoopCollapsing (ParallelLoopCollapsing.cpp): each `scf.parallel` of as many
/// loops as `collapsed-indices-0`, `-1` and `-2` name collapsed into one loop for each list
/// (`collapseParallelLoops`)
#[crate::pass("test-scf-parallel-loop-collapsing")]
pub struct TestScfParallelLoopCollapsing {
    #[opt("collapsed-indices-0")]
    indices0: Vec<String>,
    #[opt("collapsed-indices-1")]
    indices1: Vec<String>,
    #[opt("collapsed-indices-2")]
    indices2: Vec<String>,
}

impl Run for TestScfParallelLoopCollapsing {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &crate::Exec<'_>) -> Result<(), Error> {
        let parse = |l: &[String]| l.iter().map(|s| s.trim().parse::<usize>().map_err(|_| Error(format!("`{s}`: not an index")))).collect::<Result<Vec<usize>, Error>>();
        let (i0, i1, i2) = (parse(&self.indices0)?, parse(&self.indices1)?, parse(&self.indices2)?);
        let mut combined = Vec::new();
        if !i0.is_empty() {
            combined.push(i0.clone());
        }
        if !i1.is_empty() {
            if i0.is_empty() {
                return Err(Error(String::from("collapsed-indices-1 specified but not collapsed-indices-0")));
            }
            combined.push(i1.clone());
        }
        if !i2.is_empty() {
            if i1.is_empty() {
                return Err(Error(String::from("collapsed-indices-2 specified but not collapsed-indices-1")));
            }
            combined.push(i2);
        }
        if combined.is_empty() {
            return Err(Error(String::from("No collapsed-indices were specified. This pass is only for testing and does not automatically collapse all parallel loops or similar.")));
        }
        let mut flat: Vec<usize> = combined.iter().flatten().copied().collect();
        flat.sort_unstable();
        flat.dedup();
        let max = flat.last().copied().unwrap_or(0);
        if max != flat.len() - 1 {
            return Err(Error(String::from("collapsed-indices arguments must include all values [0,N).")));
        }
        let loops: Vec<OpId> = body.ops_in(op).into_iter().filter(|o| body[*o].is::<scf::ParallelOp>()).collect();
        for l in loops {
            let n = body[l].typed::<scf::ParallelOp>().map_or(0, |p| p.lower_bound.len());
            if n != flat.len() {
                body.emit_error(l, format!("'scf.parallel' op has {n} iter args while this limited functionality testing pass was configured only for loops with exactly {} iter args.", flat.len()));
                continue;
            }
            Self::collapse(body, l, &combined);
        }
        Ok(())
    }
}

impl TestScfParallelLoopCollapsing {
    /// `getValueOrCreateConstantIntOp` of an index
    fn value(rw: &mut Rewriter<'_, '_>, o: Ofr) -> ValueId {
        match o {
            Ofr::V(v) => v,
            Ofr::C(c) => rw.put(arith::Constant { value: Attribute::index(c), result: Type::Index, ..Default::default() }),
        }
    }

    fn apply(rw: &mut Rewriter<'_, '_>, dims: u32, e: AffineExpr, operands: &[Ofr]) -> Ofr {
        let syms = operands.len() as u32 - dims;
        rw.composed_folded_apply(AffineMap { dims, syms, results: alloc::vec![e] }, operands)
    }

    /// `collapseParallelLoops`: each loop of `l` normalized to run from 0 by 1, the loops of each
    /// of `combined` one loop over their product, the ids of each its remainders and quotients
    fn collapse(body: &mut Body<'_>, l: OpId, combined: &[Vec<usize>]) {
        let Some(p) = body[l].typed::<scf::ParallelOp>().cloned() else { return };
        let Some(&old) = body[p.region].blocks.first() else { return };
        let ivs = body[old].args.to_vec();
        let mut quiet = Quiet;
        let mut rw = Rewriter::new(body, &mut quiet);
        let mut sorted = combined.to_vec();
        for d in &mut sorted {
            d.sort_unstable();
        }
        let mut uppers = Vec::new();
        for i in 0..p.lower_bound.len() {
            rw.set_before(l);
            let (lb, ub, step) = (rw.constant_ofr(p.lower_bound[i]), rw.constant_ofr(p.upper_bound[i]), rw.constant_ofr(p.step[i]));
            // emitNormalizedLoopBounds: ceildiv(ub - lb, step)
            let size = Self::apply(&mut rw, 0, AffineExpr::Sym(1).sub(AffineExpr::Sym(0)).ceil_div(AffineExpr::Sym(2)), &[lb, ub, step]);
            uppers.push(Self::value(&mut rw, size));
            // denormalizeInductionVariable: iv * step + lb
            rw.set_start(old);
            let iv = ivs[i];
            let de = Self::apply(&mut rw, 1, AffineExpr::Dim(0).mul(AffineExpr::Sym(1)).add(AffineExpr::Sym(0)), &[Ofr::V(iv), lb, step]);
            let de = Self::value(&mut rw, de);
            let keep = (lb != Ofr::C(0) || step != Ofr::C(1)).then(|| rw.body.def_op(de)).flatten();
            rw.replace_uses_if(iv, de, |_, u| Some(u.op) != keep);
        }
        rw.set_before(l);
        let zero = Self::value(&mut rw, Ofr::C(0));
        let one = Self::value(&mut rw, Ofr::C(1));
        let (mut lbs, mut ubs, mut steps) = (Vec::new(), Vec::new(), Vec::new());
        for dims in &sorted {
            let mut ub = Self::value(&mut rw, Ofr::C(1));
            for idx in dims {
                ub = rw.put(arith::MulI { lhs: ub, rhs: uppers[*idx], result: Type::Index, ..Default::default() });
            }
            lbs.push(zero);
            steps.push(one);
            ubs.push(ub);
        }
        let k = lbs.len();
        let region = rw.new_region();
        let new = rw.emit_with(alloc::boxed::Box::new(scf::ParallelOp { lower_bound: lbs, upper_bound: ubs, step: steps, region, lower_bound_ty: Type::Index, upper_bound_ty: Type::Index, step_ty: Type::Index, ..Default::default() }), |b, n| {
            let r = b.add_region(n);
            let args: Vec<_> = (0..k).map(|_| (Type::Index, None)).collect();
            b.add_block(r, &args);
        });
        let Some(nb) = rw.body[rw.body[new].regions()[0]].blocks.first().copied() else { return };
        let nargs = rw.body[nb].args.to_vec();
        rw.set_end(nb);
        let in_old = |b: &Body<'_>, u: crate::Use| b.ops_of_block_contain(old, u.op);
        for (i, dims) in combined.iter().enumerate() {
            let mut previous = nargs[i];
            for j in (1..dims.len()).rev() {
                let idx = dims[j];
                let iv = rw.put(arith::RemSI { lhs: previous, rhs: uppers[idx], result: Type::Index, ..Default::default() });
                rw.replace_uses_if(ivs[idx], iv, in_old);
                previous = rw.put(arith::DivSI { lhs: previous, rhs: uppers[idx], result: Type::Index, ..Default::default() });
            }
            rw.replace_uses_if(ivs[dims[0]], previous, in_old);
        }
        let reduce = rw.emit(scf::ReduceOp { ..Default::default() });
        if let Some(t) = rw.body.last_op(old) {
            rw.erase_op(t);
        }
        let ops = rw.body.block_ops(old);
        for o in ops {
            rw.move_before(o, nb, Some(reduce));
        }
        rw.erase_op(l);
    }
}
