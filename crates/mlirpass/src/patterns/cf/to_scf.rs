use alloc::format;
use alloc::vec::Vec;

use mlirformat::{Attribute, Error, Op, Str, Type};

use crate::cfg_to_scf::{At, CfgToScfInterface};
use crate::{BlockId, Body, OpData, OpId, RegionId, ValueId};
use mlirformat::{arith, func, scf, scf_hand};
use mlirformat::cf;
use mlirformat::ub;

#[derive(Debug, Default, Clone, Copy)]
pub struct ControlFlowToScf;

impl ControlFlowToScf {
    /// The op `op` at `loc`, placed `at`
    fn put<'a>(body: &mut Body<'a>, at: At, op: alloc::boxed::Box<dyn Op<'a> + 'a>, loc: Option<Str<'a>>) -> OpId {
        let op = body.create_op(op);
        body[op].set_loc(loc);
        at.place(body, op)
    }

    fn take_blocks(body: &mut Body<'_>, op: OpId, blocks: Vec<BlockId>) -> RegionId {
        let r = body.add_region(op);
        for b in blocks {
            let at = body[r].blocks.len();
            body.region_insert(r, at, b);
            body[b].parent = Some(r);
        }
        r
    }

}

impl<'a> CfgToScfInterface<'a> for ControlFlowToScf {
    fn can_convert_multi_successor(&self, body: &Body<'a>, op: OpId) -> bool {
        (body[op].is::<cf::CondBr>() || body[op].is::<cf::Switch>())
    }

    fn branch_region_op(&mut self, body: &mut Body<'a>, at: At, cond: OpId, result_types: &[Type<'a>], regions: Vec<Vec<BlockId>>) -> Result<OpId, Error> {
        let loc = body[cond].loc();
        match &*body[cond].name() {
            "cf.cond_br" => {
                let c = body[cond].operands()[0];
                let (then_region, else_region) = (body.new_region(), body.new_region());
                let ty = body[c].ty.clone();
                let op = Self::put(body, at, alloc::boxed::Box::new(scf_hand::If::new(c, then_region, else_region, ty, result_types.to_vec())), loc);
                for blocks in regions {
                    Self::take_blocks(body, op, blocks);
                }
                Ok(op)
            }
            "cf.switch" => {
                let flag = body[cond].operands()[0];
                let ty = body[flag].ty.clone();
                let cast = Self::put(body, at, alloc::boxed::Box::new(arith::IndexCastUI::new(flag, false, ty, Type::Index)), loc.clone());
                let cv = body[cast].results[0];
                let cases: Vec<i64> = match body[cond].get("case_values") {
                    Some(a) => mlirformat::Const::try_from(&a).map(|c| c.values.iter().filter_map(|v| v.int()).map(|i| i.unsigned() as i64).collect()).unwrap_or_default(),
                    None => Vec::new(),
                };
                let default_region = body.new_region();
                let case_regions = (1..regions.len()).map(|_| body.new_region()).collect();
                let op = Self::put(body, at, alloc::boxed::Box::new(scf_hand::IndexSwitch::new(cv, Attribute::dense_i64(&cases), default_region, case_regions, Type::Index, result_types.to_vec())), loc);
                for blocks in regions {
                    Self::take_blocks(body, op, blocks);
                }
                Ok(op)
            }
            other => {
                let msg = format!("'{other}' op Cannot convert unknown control flow op to structured control flow");
                body.emit_error(cond, msg.clone());
                Err(Error(msg))
            }
        }
    }

    fn branch_region_terminator(&mut self, body: &mut Body<'a>, at: At, loc: Option<Str<'a>>, _op: OpId, _replaced: Option<OpId>, results: &[ValueId]) -> Result<(), Error> {
        let types = body.types(results);
        Self::put(body, at, alloc::boxed::Box::new(scf::YieldOp::new(results.to_vec(), types)), loc);
        Ok(())
    }

    fn do_while_loop(&mut self, body: &mut Body<'a>, at: At, replaced: OpId, init: &[ValueId], condition: ValueId, next: &[ValueId], loop_body: Vec<BlockId>) -> Result<OpId, Error> {
        let loc = body[replaced].loc();
        let types = body.types(init);
        let (before, after) = (body.new_region(), body.new_region());
        let op = Self::put(body, at, alloc::boxed::Box::new(scf_hand::While::new(init.to_vec(), before, after, types.clone(), types.clone())), loc.clone());
        let before = Self::take_blocks(body, op, loop_body);
        let last = *body[before].blocks.last().expect("the latch");
        let cty = body[condition].ty.clone();
        let trunc = Self::put(body, At::end(last), alloc::boxed::Box::new(arith::TruncI::new(condition, None, cty, Type::int(1))), loc.clone());
        let tv = body[trunc].results[0];
        let next_ty = body.types(next);
        Self::put(body, At::end(last), alloc::boxed::Box::new(scf::ConditionOp::new(tv, next.to_vec(), Type::int(1), next_ty)), loc.clone());
        let after = body.add_region(op);
        let args: Vec<_> = types.iter().map(|t| (t.clone(), loc.clone())).collect();
        let ab = body.add_block(after, &args);
        let aargs = body[ab].args.to_vec();
        let atys = body.types(&aargs);
        Self::put(body, At::end(ab), alloc::boxed::Box::new(scf::YieldOp::new(aargs, atys)), loc);
        Ok(op)
    }

    fn switch_value(&mut self, body: &mut Body<'a>, at: At, loc: Option<Str<'a>>, value: u32) -> ValueId {
        let op = Self::put(body, at, alloc::boxed::Box::new(arith::Constant::new(Attribute::i32(i64::from(value)), Type::int(32))), loc);
        body[op].results[0]
    }

    fn cfg_switch(&mut self, body: &mut Body<'a>, at: At, loc: Option<Str<'a>>, flag: ValueId, case_values: &[u32], case_dests: &[BlockId], case_args: &[Vec<ValueId>], default: BlockId, default_args: &[ValueId]) -> OpId {
        let case_operands: Vec<ValueId> = case_args.iter().flatten().copied().collect();
        let ty = body[flag].ty.clone();
        let values = (!case_values.is_empty()).then(|| {
            let width = ty.int_width().map_or(32, |(w, _)| w);
            let values = case_values.iter().map(|v| mlirformat::Scalar::Int(mlirformat::ApInt::new(width, i128::from(*v)))).collect();
            Attribute::from(mlirformat::Const { ty: Type::vector(&[case_values.len() as i64], &[false], ty.clone()), values, elements: true })
        });
        let segments = Attribute::DenseArray { ty: Type::int(32), values: case_args.iter().map(|a| format!("{}", a.len()).into()).collect() };
        let (default_types, case_types) = (body.types(default_args), body.types(&case_operands));
        let switch = cf::Switch::new(flag, default_args.to_vec(), case_operands, default, case_dests.to_vec(), values, segments, ty, default_types, case_types);
        Self::put(body, at, alloc::boxed::Box::new(switch), loc)
    }

    fn undef_value(&mut self, body: &mut Body<'a>, at: At, loc: Option<Str<'a>>, ty: &Type<'a>) -> ValueId {
        let op = Self::put(body, at, alloc::boxed::Box::new(ub::PoisonOp::new(None, ty.clone())), loc);
        body[op].results[0]
    }

    fn unreachable_terminator(&mut self, body: &mut Body<'a>, at: At, loc: Option<Str<'a>>, region: RegionId) -> Result<OpId, Error> {
        let parent = body[region].parent;
        if !body[parent].is::<func::FuncOp>() {
            let msg = format!("Cannot create unreachable terminator for '{}'", body[parent].name());
            body.emit_error(parent, msg.clone());
            return Err(Error(msg));
        }
        let results = match body[parent].get("function_type") {
            Some(Attribute::Type(Type::Function(ft))) => ft.results.clone(),
            _ => Vec::new(),
        };
        let values: Vec<ValueId> = results.iter().map(|t| {
            let here = At { block: at.block, before: at.before };
            self.undef_value(body, here, loc.clone(), t)
        }).collect();
        let types = body.types(&values);
        Ok(Self::put(body, at, alloc::boxed::Box::new(func::Return::new(values, types)), loc))
    }
}
