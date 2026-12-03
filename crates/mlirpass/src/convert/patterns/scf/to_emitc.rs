use alloc::vec;
use alloc::vec::Vec;
use mlirformat::scf_hand;

use crate::patterns;
use mlirformat::{emitc, Attribute, Type};
use mlirformat::emitc_types::EmitcType;

use crate::{ConversionRewriter, OpId, RegionId, ValueId};
use crate::prelude::*;

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

type Vars<'a> = Vec<(ValueId, Type<'a>)>;

pub struct ScfToEmitc;

#[patterns(converter)]
impl ScfToEmitc {
    fn variable<'a>(cr: &mut Cr<'_, 'a, '_>, ty: &Type<'a>) -> ValueId {
        cr.emit(emitc::VariableOp::new(Attribute::dialect("emitc.opaque", "<\"\">"), EmitcType::lvalue(ty)))
    }

    fn result_vars<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId) -> Option<Vars<'a>> {
        let results = cr.rw.body[op].results.clone();
        if results.is_empty() {
            return Some(Vec::new());
        }
        let saved = cr.rw.ip;
        cr.rw.set_before(op);
        let mut vars = Vec::new();
        for r in results {
            let ty = cr.type_converter()?.convert(&cr.ty(r))?;
            vars.push((Self::variable(cr, &ty), ty));
        }
        cr.rw.ip = saved;
        Some(vars)
    }

    fn assign(cr: &mut Cr<'_, '_, '_>, values: &[ValueId], vars: &Vars<'_>) {
        for (v, (var, _)) in values.iter().zip(vars) {
            cr.rw.emit(emitc::AssignOp::new(*var, *v, cr.rw.body[*var].ty.clone(), cr.rw.body[*v].ty.clone()));
        }
    }

    fn load<'a>(cr: &mut Cr<'_, 'a, '_>, vars: &Vars<'a>) -> Vec<ValueId> {
        vars.iter().map(|(var, ty)| cr.emitc::<emitc::LoadOp>(&[*var], ty.clone())).collect()
    }

    fn remapped(cr: &mut Cr<'_, '_, '_>, values: &[ValueId]) -> Option<Vec<ValueId>> {
        cr.remap(values, None)?.into_iter().map(|v| v.first().copied()).collect()
    }

    fn lower_yield(cr: &mut Cr<'_, '_, '_>, vars: &Vars<'_>, yield_op: OpId) -> bool {
        let saved = cr.rw.ip;
        cr.rw.set_before(yield_op);
        let operands = cr.rw.body[yield_op].operands();
        let Some(values) = Self::remapped(cr, &operands) else { return false };
        Self::assign(cr, &values, vars);
        cr.rw.emit(emitc::YieldOp::new(alloc::vec![], alloc::vec![]));
        cr.erase(yield_op);
        cr.rw.ip = saved;
        true
    }

    fn terminator(cr: &Cr<'_, '_, '_>, region: RegionId) -> Option<OpId> {
        let b = &*cr.rw.body;
        b[region].blocks.last().and_then(|blk| b.last_op(*blk))
    }

    fn lower_region(cr: &mut Cr<'_, '_, '_>, vars: &Vars<'_>, region: RegionId, into: RegionId) -> bool {
        cr.inline_region(region, into, None);
        let Some(t) = Self::terminator(cr, into) else { return false };
        Self::lower_yield(cr, vars, t)
    }

    #[convert(scf_hand::For)]
    fn for_op<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: scf_hand::For<'a>) -> bool {
        if cr.rw.body[op].get("unsignedCmp").is_some() {
            return false;
        }
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(vars) = Self::result_vars(cr, op) else { return false };
        Self::assign(cr, &ops[3..], &vars);
        let iv = cr.ty(ops[0]);
        let region = cr.rw.new_region();
        let new = cr.rw.emit_with(alloc::boxed::Box::new(emitc::ForOp::new(ops[0], ops[1], ops[2], region, iv.clone())), |b, f| {
            let r = b.add_region(f);
            b.add_block(r, &[(iv, None)]);
        });
        let body = cr.rw.body.top_block(new);
        let saved = cr.rw.ip;
        cr.rw.set_end(body);
        let mut replacing = vec![cr.rw.body[body].args[0]];
        replacing.extend(Self::load(cr, &vars));
        cr.rw.ip = saved;
        let region = cr.rw.body[op].regions()[0];
        let Some(current) = cr.current else { return false };
        if cr.convert_region_types(region, current, None).is_none() {
            return false;
        }
        let scf_body = cr.rw.body[region].blocks[0];
        cr.merge_blocks(scf_body, body, &replacing);
        let Some(t) = cr.rw.body.last_op(body) else { return false };
        if !Self::lower_yield(cr, &vars, t) {
            return false;
        }
        let results = Self::load(cr, &vars);
        cr.replace_values(op, &results);
        true
    }

    #[convert(scf_hand::If)]
    fn if_op<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: scf_hand::If<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(vars) = Self::result_vars(cr, op) else { return false };
        let (then_region, else_region) = (cr.rw.new_region(), cr.rw.new_region());
        let ct = cr.ty(ops[0]);
        let new = cr.rw.emit_with(alloc::boxed::Box::new(emitc::IfOp::new(ops[0], then_region, else_region, ct)), |b, f| {
            b.add_region(f);
            b.add_region(f);
        });
        let (from, into) = (cr.rw.body[op].regions(), cr.rw.body[new].regions());
        if !Self::lower_region(cr, &vars, from[0], into[0]) {
            return false;
        }
        if !cr.rw.body[from[1]].blocks.is_empty() && !Self::lower_region(cr, &vars, from[1], into[1]) {
            return false;
        }
        cr.rw.set_after(op);
        let results = Self::load(cr, &vars);
        cr.replace_values(op, &results);
        true
    }

    #[convert(scf_hand::IndexSwitch)]
    fn switch<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: scf_hand::IndexSwitch<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(vars) = Self::result_vars(cr, op) else { return false };
        let cases = cr.rw.body[op].get("cases").unwrap_or(Attribute::Unit);
        let from = cr.rw.body[op].regions();
        let default_region = cr.rw.new_region();
        let case_regions = (1..from.len()).map(|_| cr.rw.new_region()).collect();
        let at = cr.ty(ops[0]);
        let new = cr.rw.emit_with(alloc::boxed::Box::new(emitc::SwitchOp::new(ops[0], cases, default_region, case_regions, at)), |b, f| {
            for _ in &from {
                b.add_region(f);
            }
        });
        let into = cr.rw.body[new].regions();
        for i in (1..from.len()).chain([0]) {
            if !Self::lower_region(cr, &vars, from[i], into[i]) {
                return false;
            }
        }
        cr.rw.set_after(op);
        let results = Self::load(cr, &vars);
        cr.replace_values(op, &results);
        true
    }

    #[convert(scf_hand::While)]
    fn while_op<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: scf_hand::While<'a>) -> bool {
        let Some(results) = Self::result_vars(cr, op) else { return false };
        let saved = cr.rw.ip;
        cr.rw.set_before(op);
        let mut loop_vars = Vec::new();
        for init in cr.rw.body[op].operands() {
            let Some(ty) = cr.type_converter().and_then(|tc| tc.convert(&cr.ty(init))) else { return false };
            let var = Self::variable(cr, &ty);
            cr.rw.emit(emitc::AssignOp::new(var, init, cr.rw.body[var].ty.clone(), cr.rw.body[init].ty.clone()));
            loop_vars.push((var, ty));
        }
        cr.rw.ip = saved;
        if !Self::do_while(cr, op, &loop_vars, &results) {
            return false;
        }
        cr.rw.set_after(op);
        let values = Self::load(cr, &results);
        cr.replace_values(op, &values);
        true
    }

    fn do_while<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, loop_vars: &Vars<'a>, results: &Vars<'a>) -> bool {
        let i1 = Type::int(1);
        let cond_var = Self::variable(cr, &i1);
        let lowered = { let __region_body_region = cr.rw.new_region(); let __region_condition_region = cr.rw.new_region(); cr.rw.emit_with(alloc::boxed::Box::new(emitc::DoOp::new(__region_body_region, __region_condition_region)), |b, d| {
            b.add_region(d);
            b.add_region(d);
        }) };
        let [before, after] = cr.rw.body[op].regions()[..] else { return false };
        let Some(current) = cr.current else { return false };
        if cr.convert_region_types(before, current, None).is_none() || cr.convert_region_types(after, current, None).is_none() {
            return false;
        }
        let [body_region, cond_region] = cr.rw.body[lowered].regions()[..] else { return false };
        let before_block = cr.rw.body[before].blocks[0];
        let body_block = cr.rw.body.add_block(body_region, &[]);
        cr.rw.set_start(body_block);
        let replacing = Self::load(cr, loop_vars);
        cr.merge_blocks(before_block, body_block, &replacing);
        let Some(cond_op) = Self::terminator(cr, body_region) else { return false };
        cr.rw.set_before(cond_op);
        let operands = cr.rw.body[cond_op].operands();
        let Some(args) = Self::remapped(cr, &operands[1..]) else { return false };
        Self::assign(cr, &args, results);
        let Some(condition) = cr.remapped(operands[0]) else { return false };
        cr.rw.emit(emitc::AssignOp::new(cond_var, condition, cr.rw.body[cond_var].ty.clone(), cr.rw.body[condition].ty.clone()));
        let after_block = cr.rw.body[after].blocks[0];
        if cr.rw.body.len_ops(after_block) > 1 {
            let if_op = { let __region_then_region = cr.rw.new_region(); let __region_else_region = cr.rw.new_region(); cr.rw.emit_with(alloc::boxed::Box::new(emitc::IfOp::new(condition, __region_then_region, __region_else_region, Type::I1)), |b, f| {
                b.add_region(f);
                b.add_region(f);
            }) };
            let then = cr.rw.body[if_op].regions()[0];
            let if_body = cr.rw.body.add_block(then, &[]);
            cr.rw.set_end(if_body);
            let Some(args) = Self::remapped(cr, &operands[1..]) else { return false };
            cr.merge_blocks(after_block, if_body, &args);
            let Some(y) = cr.rw.body.last_op(if_body) else { return false };
            if !Self::lower_yield(cr, loop_vars, y) {
                return false;
            }
        }
        cr.erase(cond_op);
        let cond_block = cr.rw.body.add_block(cond_region, &[]);
        cr.rw.set_start(cond_block);
        let lv = EmitcType::lvalue(&i1);
        let expr = { let __region_region = cr.rw.new_region(); cr.rw.emit_with(alloc::boxed::Box::new(emitc::ExpressionOp::new(alloc::vec![cond_var], false, __region_region, alloc::vec![cr.rw.body[cond_var].ty.clone()], i1.clone())), |b, e| {
            let r = b.add_region(e);
            b.add_block(r, &[(lv, None)]);
        }) };
        let expr_block = cr.rw.body.top_block(expr);
        cr.rw.set_start(expr_block);
        let arg = cr.rw.body[expr_block].args[0];
        let v = cr.emitc::<emitc::LoadOp>(&[arg], i1);
        cr.rw.emit(emitc::YieldOp::new(alloc::vec![v], alloc::vec![cr.rw.body[v].ty.clone()]));
        cr.rw.set_end(cond_block);
        let e = cr.rw.body[expr].results[0];
        cr.rw.emit(emitc::YieldOp::new(alloc::vec![e], alloc::vec![cr.rw.body[e].ty.clone()]));
        true
    }
}
