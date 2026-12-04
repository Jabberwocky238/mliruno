use alloc::vec;
use alloc::vec::Vec;
use mlirformat::cf;

use crate::patterns;
use mlirformat::{scf, scf_hand, Attribute, Dim, NamedAttr, Type};

use crate::{BlockId, ConversionRewriter, OpId, ValueId};
use mlirformat::arith;

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

pub struct ScfToCf;

#[patterns]
impl ScfToCf {
    fn br(cr: &mut Cr<'_, '_, '_>, dest: BlockId, args: &[ValueId]) -> OpId {
        let t = cr.rw.body.types(args);
        cr.rw.emit(cf::Br { dest, dest_operands: args.to_vec(), dest_types: t, ..Default::default() })
    }

    fn cond_br(cr: &mut Cr<'_, '_, '_>, cond: ValueId, t: BlockId, ta: &[ValueId], f: BlockId, fa: &[ValueId]) -> OpId {
        let (ct, tt, ft) = (cr.ty(cond), cr.rw.body.types(ta), cr.rw.body.types(fa));
        cr.rw.emit(cf::CondBr { condition: cond, true_dest: t, true_dest_operands: ta.to_vec(), false_dest: f, false_dest_operands: fa.to_vec(), condition_ty: ct, true_types: tt, false_types: ft, ..Default::default() })
    }

    fn loop_attrs(cr: &mut Cr<'_, '_, '_>, from: OpId, to: OpId) {
        let attrs: Vec<NamedAttr> = cr.rw.body[from].attributes().iter().filter(|a| a.value.as_ref().is_some_and(|v| matches!(v, Attribute::Extended { ext, .. } if ext.name.starts_with("llvm.")))).cloned().collect();
        cr.rw.body[to].set_attributes(attrs);
    }

    fn region_of(cr: &Cr<'_, '_, '_>, op: OpId) -> crate::RegionId {
        cr.rw.body[op].parent.and_then(|b| cr.rw.body[b].parent).expect("placed")
    }

    fn split(cr: &mut Cr<'_, '_, '_>, op: OpId) -> (BlockId, BlockId) {
        let block = cr.rw.body[op].parent.expect("placed");
        (block, cr.rw.split_block(block, op))
    }

    #[convert(scf_hand::For)]
    fn for_op<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: scf_hand::For<'a>) -> bool {
        let (init, end) = Self::split(cr, op);
        let region = cr.rw.body[op].regions()[0];
        let cond = cr.rw.body[region].blocks[0];
        let head = cr.rw.body.first_op(cond).expect("an op in the block");
        let first = cr.rw.split_block(cond, head);
        let last = *cr.rw.body[region].blocks.last().expect("a body");
        let parent = Self::region_of(cr, op);
        cr.inline_region(region, parent, Some(end));
        let iv = cr.rw.body[cond].args[0];
        let term = cr.rw.body.last_op(last).expect("terminator");
        cr.rw.set_end(last);
        let ops = cr.rw.body[op].operands();
        let stepped = cr.emit(arith::AddI { lhs: iv, rhs: ops[2], result: cr.ty(iv), ..Default::default() });
        let mut carried = vec![stepped];
        carried.extend(cr.rw.body[term].operands());
        let b = Self::br(cr, cond, &carried);
        Self::loop_attrs(cr, op, b);
        cr.erase(term);
        cr.rw.set_end(init);
        let mut dest = vec![ops[0]];
        dest.extend(&ops[3..]);
        Self::br(cr, cond, &dest);
        cr.rw.set_end(cond);
        let pred = if cr.rw.body[op].get("unsignedCmp").is_some_and(|a| matches!(a, Attribute::Unit | Attribute::Bool(true))) { 6 } else { 2 };
        let cmp = cr.emit(arith::CmpI { predicate: arith::CmpIPredicate::try_from((pred) as i64).expect("case"), lhs: iv, rhs: ops[1], ty: cr.ty(iv), result: Type::int(1), ..Default::default() });
        Self::cond_br(cr, cmp, first, &[], end, &[]);
        let results = cr.rw.body[cond].args[1..].to_vec();
        cr.replace_values(op, &results);
        true
    }

    fn yield_to(cr: &mut Cr<'_, '_, '_>, block: BlockId, to: BlockId) {
        let term = cr.rw.body.last_op(block).expect("terminator");
        let ops = cr.rw.body[term].operands();
        cr.rw.set_end(block);
        Self::br(cr, to, &ops);
        cr.erase(term);
    }

    #[convert(scf_hand::If)]
    fn if_op<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: scf_hand::If<'a>) -> bool {
        let (cond_block, rest) = Self::split(cr, op);
        let types: Vec<Type> = cr.rw.body[op].results.iter().map(|r| cr.rw.body[*r].ty.clone()).collect();
        let parent = Self::region_of(cr, op);
        let cont = if types.is_empty() {
            rest
        } else {
            let b = cr.rw.create_block(parent, &types);
            cr.rw.body[parent].blocks.pop();
            let at = cr.rw.body[parent].blocks.iter().position(|x| *x == rest).expect("split");
            cr.rw.body[parent].blocks.insert(at, b);
            Self::br(cr, rest, &[]);
            b
        };
        let [then_r, else_r] = [0, 1].map(|i| cr.rw.body[op].regions()[i]);
        let then_block = cr.rw.body[then_r].blocks[0];
        let then_last = *cr.rw.body[then_r].blocks.last().expect("then");
        Self::yield_to(cr, then_last, cont);
        cr.inline_region(then_r, parent, Some(cont));
        let mut else_block = cont;
        if !cr.rw.body[else_r].blocks.is_empty() {
            else_block = cr.rw.body[else_r].blocks[0];
            let last = *cr.rw.body[else_r].blocks.last().expect("else");
            Self::yield_to(cr, last, cont);
            cr.inline_region(else_r, parent, Some(cont));
        }
        cr.rw.set_end(cond_block);
        let c = cr.rw.body[op].operands()[0];
        Self::cond_br(cr, c, then_block, &[], else_block, &[]);
        let results = cr.rw.body[cont].args.clone();
        cr.replace_values(op, &results);
        true
    }

    #[convert(scf_hand::ExecuteRegion)]
    fn execute_region<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: scf_hand::ExecuteRegion<'a>) -> bool {
        let (cond_block, rest) = Self::split(cr, op);
        let region = cr.rw.body[op].regions()[0];
        cr.rw.set_end(cond_block);
        let entry = cr.rw.body[region].blocks[0];
        Self::br(cr, entry, &[]);
        for b in cr.rw.body[region].blocks.clone() {
            if cr.rw.body.last_op(b).is_some_and(|t| cr.rw.body[t].is::<scf::YieldOp>()) {
                Self::yield_to(cr, b, rest);
            }
        }
        let parent = Self::region_of(cr, op);
        cr.inline_region(region, parent, Some(rest));
        let vals: Vec<ValueId> = cr.rw.body[op].results.clone().iter().map(|r| {
            let ty = cr.rw.body[*r].ty.clone();
            cr.rw.body.add_arg(rest, ty)
        }).collect();
        cr.replace_values(op, &vals);
        true
    }

    #[convert(scf_hand::While)]
    fn while_op<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: scf_hand::While<'a>) -> bool {
        let saved = cr.rw.ip;
        let (current, cont) = Self::split(cr, op);
        let [before_r, after_r] = [0, 1].map(|i| cr.rw.body[op].regions()[i]);
        let after = cr.rw.body[after_r].blocks[0];
        let before = cr.rw.body[before_r].blocks[0];
        let parent = Self::region_of(cr, op);
        cr.inline_region(after_r, parent, Some(cont));
        cr.inline_region(before_r, parent, Some(after));
        cr.rw.set_end(current);
        let inits = cr.rw.body[op].operands();
        Self::br(cr, before, &inits);
        let cond = cr.rw.body.last_op(before).expect("condition");
        let co = cr.rw.body[cond].operands();
        cr.rw.set_before(cond);
        let new = Self::cond_br(cr, co[0], after, &co[1..], cont, &[]);
        let _ = new;
        cr.erase(cond);
        let y = cr.rw.body.last_op(after).expect("yield");
        let yo = cr.rw.body[y].operands();
        cr.rw.set_before(y);
        let latch = Self::br(cr, before, &yo);
        cr.erase(y);
        Self::loop_attrs(cr, op, latch);
        cr.replace_values(op, &co[1..]);
        cr.rw.ip = saved;
        true
    }

    #[convert(scf_hand::While, benefit = 2)]
    fn do_while<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: scf_hand::While<'a>) -> bool {
        let after_r = cr.rw.body[op].regions()[1];
        let after = cr.rw.body[after_r].blocks[0];
        let [y] = cr.rw.body.block_ops(after)[..] else { return false };
        if !cr.rw.body[y].is::<scf::YieldOp>() || cr.rw.body[y].operands() != cr.rw.body[after].args {
            return false;
        }
        let saved = cr.rw.ip;
        let (current, cont) = Self::split(cr, op);
        let before_r = cr.rw.body[op].regions()[0];
        let before = cr.rw.body[before_r].blocks[0];
        let parent = Self::region_of(cr, op);
        cr.inline_region(before_r, parent, Some(cont));
        cr.rw.set_end(current);
        let inits = cr.rw.body[op].operands();
        Self::br(cr, before, &inits);
        let cond = cr.rw.body.last_op(before).expect("condition");
        let co = cr.rw.body[cond].operands();
        cr.rw.set_end(before);
        let latch = Self::cond_br(cr, co[0], before, &co[1..], cont, &[]);
        Self::loop_attrs(cr, op, latch);
        cr.replace_values(op, &co[1..]);
        cr.erase(cond);
        cr.rw.ip = saved;
        true
    }

    #[convert(scf_hand::IndexSwitch)]
    fn index_switch<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], switch: scf_hand::IndexSwitch<'a>) -> bool {
        let (cond_block, cont) = Self::split(cr, op);
        let results: Vec<ValueId> = cr.rw.body[op].results.clone().iter().map(|r| {
            let ty = cr.rw.body[*r].ty.clone();
            cr.rw.body.add_arg(cont, ty)
        }).collect();
        let parent = Self::region_of(cr, op);
        let convert = |cr: &mut Cr<'_, '_, '_>, region: crate::RegionId| {
            let block = cr.rw.body[region].blocks[0];
            let y = cr.rw.body.last_op(block).expect("yield");
            let yo = cr.rw.body[y].operands();
            cr.rw.set_before(y);
            Self::br(cr, cont, &yo);
            cr.erase(y);
            cr.inline_region(region, parent, Some(cont));
            block
        };
        let regions = cr.rw.body[op].regions();
        let cases = crate::view_like::statics(&switch.cases);
        let succs: Vec<BlockId> = regions[1..].iter().map(|r| convert(cr, *r)).collect();
        let default = convert(cr, regions[0]);
        cr.rw.set_end(cond_block);
        let arg = cr.rw.body[op].operands()[0];
        let v = cr.emit(arith::IndexCast { input: arg, in_ty: cr.ty(arg), out: Type::int(64), ..Default::default() });
        let segments = Attribute::dense_i32(&vec![0; succs.len()]);
        let case_values = (!cases.is_empty()).then(|| {
            let ty = Type::Shaped(alloc::boxed::Box::new(mlirformat::Shaped { kind: mlirformat::ShapedKind::Vector, shape: Some(vec![mlirformat::Dim::Static(cases.len() as i64)]), elem: Type::int(64).into(), extras: Vec::new() }));
            let values = cases.iter().map(|c| mlirformat::Scalar::Int(mlirformat::ApInt::new(64, i128::from(*c)))).collect();
            mlirformat::Const { ty, values, elements: true }.into()
        });
        cr.rw.emit(cf::Switch { flag: v, default_destination: default, case_destinations: succs, case_values, case_operand_segments: segments, flag_ty: Type::int(64), ..Default::default() });
        cr.replace_values(op, &results);
        true
    }

    fn bare_for(cr: &mut Cr<'_, '_, '_>, lb: ValueId, ub: ValueId, step: ValueId, inits: &[ValueId]) -> OpId {
        let types: Vec<Type> = inits.iter().map(|v| cr.rw.body[*v].ty.clone()).collect();
        let lt = cr.rw.body[lb].ty.clone();
        let mut args = vec![(lt.clone(), None)];
        args.extend(types.iter().map(|t| (t.clone(), None)));
        let region = cr.rw.new_region();
        let f = cr.rw.emit_with(alloc::boxed::Box::new(scf_hand::For { lower_bound: lb, upper_bound: ub, step, init_args: inits.to_vec(), region, lower_bound_ty: lt, results: types.clone(), ..Default::default() }), |b, o| {
            let r = b.add_region(o);
            let blk = b.add_block(r, &args);
            if inits.is_empty() {
                let y = b.emit(scf::YieldOp { ..Default::default() });
                b.insert(y, blk, None);
            }
        });
        f
    }

    #[convert(scf::ParallelOp)]
    fn parallel<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], par: scf::ParallelOp<'a>) -> bool {
        let body = cr.rw.body.top_block(op);
        let Some(reduce) = cr.terminator(body) else { return false };
        if cr.rw.body[reduce].typed::<scf::ReduceOp>().is_none() {
            return false;
        }
        let mut iter_args: Vec<ValueId> = par.init_vals.clone();
        let mut ivs = Vec::new();
        let mut results = iter_args.clone();
        for d in 0..par.lower_bound.len() {
            let f = Self::bare_for(cr, par.lower_bound[d], par.upper_bound[d], par.step[d], &iter_args);
            let fb = cr.rw.body.top_block(f);
            ivs.push(cr.rw.body[fb].args[0]);
            iter_args = cr.rw.body[fb].args[1..].to_vec();
            let fr = cr.rw.body[f].results.clone();
            if d == 0 {
                results = fr.to_vec();
            } else if !fr.is_empty() {
                let blk = cr.rw.ip.expect("inside a loop").block;
                cr.rw.set_end(blk);
                { let o_: &[ValueId] = &fr; cr.rw.emit(scf::YieldOp { results: o_[0..].to_vec(), results_ty: cr.rw.body.types(&o_[0..]), ..Default::default() }) };
            }
            cr.rw.set_start(fb);
        }
        let mut yields = Vec::new();
        for i in 0..cr.rw.body[op].results.len() {
            let rb = cr.rw.body[cr.rw.body[reduce].regions()[i]].blocks[0];
            let ret = cr.rw.body.last_op(rb).expect("reduce.return");
            yields.push(cr.rw.body[ret].operands()[0]);
            cr.erase(ret);
            let arg = iter_args[i];
            let operand = cr.rw.body[reduce].operands()[i];
            cr.inline_block_before(rb, body, Some(reduce), &[arg, operand]);
        }
        cr.erase(reduce);
        let new_body = cr.rw.ip.expect("inside a loop").block;
        match cr.rw.body.last_op(new_body) {
            None => cr.merge_blocks(body, new_body, &ivs),
            Some(t) => cr.inline_block_before(body, new_body, Some(t), &ivs),
        }
        if !yields.is_empty() {
            cr.rw.set_end(new_body);
            { let o_: &[ValueId] = &yields; cr.rw.emit(scf::YieldOp { results: o_[0..].to_vec(), results_ty: cr.rw.body.types(&o_[0..]), ..Default::default() }) };
        }
        cr.replace_values(op, &results);
        true
    }

    #[convert(scf::ForallOp)]
    fn forall<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], fa: scf::ForallOp<'a>) -> bool {
        if !fa.outputs.is_empty() {
            return false;
        }
        let mixed = |cr: &mut Cr<'_, '_, '_>, st: &Attribute<'_>, dy: &[ValueId]| -> Vec<ValueId> {
            let mut dynamic = dy.iter();
            crate::view_like::statics(st).iter().map(|c| if *c == Dim::DYNAMIC { *dynamic.next().expect("a dynamic bound") } else { cr.cidx(*c) }).collect()
        };
        let lbs = mixed(cr, &fa.static_lower_bound, &fa.dynamic_lower_bound);
        let ubs = mixed(cr, &fa.static_upper_bound, &fa.dynamic_upper_bound);
        let steps = mixed(cr, &fa.static_step, &fa.dynamic_step);
        let mapping = cr.rw.body[op].get("mapping");
        let region = cr.rw.body[op].regions()[0];
        let body = cr.rw.new_region();
        let par = scf::ParallelOp { lower_bound: lbs, upper_bound: ubs, step: steps, region: body, lower_bound_ty: Type::Index, upper_bound_ty: Type::Index, step_ty: Type::Index, ..Default::default() };
        let p = cr.rw.emit_with(alloc::boxed::Box::new(par), |b, o| {
            if let Some(m) = mapping {
                b[o].set("mapping", m);
            }
            b.add_region(o);
        });
        let pr = cr.rw.body[p].regions()[0];
        cr.inline_region(region, pr, None);
        let blk = cr.rw.body[pr].blocks[0];
        let term = cr.rw.body.last_op(blk).expect("in_parallel");
        cr.rw.set_before(term);
        {  cr.rw.emit_with(alloc::boxed::Box::new(scf::ReduceOp { ..Default::default() }), |_, _| {}) };
        cr.erase(term);
        cr.replace_values(op, &[]);
        true
    }
}
