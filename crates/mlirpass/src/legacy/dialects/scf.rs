use alloc::vec;
use alloc::vec::Vec;

use mlirformat::interfaces::control_flow_interfaces::{RegionBranchOpInterface, RegionBranchTerminatorOpInterface};
use mlirformat::interfaces::side_effect_interfaces::ConditionallySpeculatable;
use mlirformat::interfaces::types::{InvocationBounds, Ofr, Operand, Point, Speculatability, Succ};
use mlirformat::interfaces::Implementations;
use mlirformat::scf::{ConditionOp, YieldOp};
use mlirformat::scf_hand::{ExecuteRegion, For, If, IndexSwitch, While};
use mlirformat::Attribute;

use crate::{forward_all_terminator, region_branch_defaults};
use crate::{Body, BodyCx, Dialect, DialectInliner, OpId, ValueId};
use mlirformat::arith;

pub struct ScfDialect;

impl Dialect for ScfDialect {
    fn namespace(&self) -> &str {
        "scf"
    }

    fn implement(&self, i: &mut Implementations) {
        mlirformat::implement!(i, BodyCx, For: RegionBranchOpInterface, ConditionallySpeculatable);
        mlirformat::implement!(i, BodyCx, If: RegionBranchOpInterface);
        mlirformat::implement!(i, BodyCx, While: RegionBranchOpInterface);
        mlirformat::implement!(i, BodyCx, ExecuteRegion: RegionBranchOpInterface);
        mlirformat::implement!(i, BodyCx, IndexSwitch: RegionBranchOpInterface);
        mlirformat::implement!(i, BodyCx, YieldOp: RegionBranchTerminatorOpInterface);
        mlirformat::implement!(i, BodyCx, ConditionOp: RegionBranchTerminatorOpInterface);
    }

    #[cfg(feature = "dialect.bufferization")]
    fn bufferizable(&self, name: &str) -> Option<&dyn crate::Bufferizable> {
        Self::bufferizable_op(name)
    }

    fn inliner(&self) -> Option<&dyn DialectInliner> {
        Some(self)
    }
}

/// How many times `scf.for` `f` runs its body, when its bounds and step are constants
fn static_trip_count(b: &Body<'_>, f: &For<'_>) -> Option<mlirformat::ApInt> {
    b.const_trip_count(Ofr::V(f.lower_bound), Ofr::V(f.upper_bound), Ofr::V(f.step), !f.unsigned_cmp)
}

/// The values that take what is passed `successor`: the args of a region's entry (less `skip`
/// of region 0's), or `op`'s results
fn inputs(b: &Body<'_>, op: OpId, successor: Succ, skip: usize) -> Vec<ValueId> {
    match successor {
        Succ::Region(r) => b.region_args(op, r, if r == 0 { skip } else { 0 }),
        Succ::Parent => b[op].results.to_vec(),
    }
}

impl<'a> ConditionallySpeculatable<'a, BodyCx> for For<'a> {
    fn get_speculatability(&self, b: &Body<'a>, _: OpId) -> Speculatability {
        if b.int_constant(self.step) == Some(1) { Speculatability::RecursivelySpeculatable } else { Speculatability::NotSpeculatable }
    }
}

impl<'a> RegionBranchOpInterface<'a, BodyCx> for For<'a> {
    fn get_entry_successor_operands(&self, _: &Body<'a>, _: OpId, _: Succ) -> Vec<ValueId> {
        self.init_args.clone()
    }

    fn get_successor_regions(&self, b: &Body<'a>, _: OpId, point: Point) -> Vec<Succ> {
        match (static_trip_count(b, self), point) {
            (Some(n), Point::Parent) if n.is_zero() => vec![Succ::Parent],
            (Some(_), Point::Parent) => vec![Succ::Region(0)],
            (Some(n), Point::Terminator(_)) if n == mlirformat::ApInt::new(n.width, 1) => vec![Succ::Parent],
            _ => vec![Succ::Region(0), Succ::Parent],
        }
    }

    fn get_successor_inputs(&self, b: &Body<'a>, op: OpId, successor: Succ) -> Vec<ValueId> {
        inputs(b, op, successor, 1)
    }

    region_branch_defaults!();
}

impl<'a> RegionBranchOpInterface<'a, BodyCx> for If<'a> {
    fn get_entry_successor_operands(&self, _: &Body<'a>, _: OpId, _: Succ) -> Vec<ValueId> {
        Vec::new()
    }

    fn get_successor_regions(&self, b: &Body<'a>, _: OpId, point: Point) -> Vec<Succ> {
        match point {
            Point::Parent => vec![Succ::Region(0), if b[self.else_region].blocks.is_empty() { Succ::Parent } else { Succ::Region(1) }],
            Point::Terminator(_) => vec![Succ::Parent],
        }
    }

    fn get_entry_successor_regions(&self, b: &Body<'a>, op: OpId, operands: &[Option<Attribute<'a>>]) -> Vec<Succ> {
        let all = self.get_successor_regions(b, op, Point::Parent);
        match Body::selector_of(&operands[0]) {
            Some(1) => vec![all[0]],
            Some(_) => vec![all[1]],
            None => all,
        }
    }

    fn get_successor_inputs(&self, b: &Body<'a>, op: OpId, successor: Succ) -> Vec<ValueId> {
        match successor {
            Succ::Region(_) => Vec::new(),
            Succ::Parent => b[op].results.to_vec(),
        }
    }

    /// `IfOp::getRegionInvocationBounds`: of a constant condition the region it picks runs once
    /// and the other never, else each at most once
    fn get_region_invocation_bounds(&self, _: &Body<'a>, _: OpId, operands: &[Option<Attribute<'a>>]) -> Vec<InvocationBounds> {
        match &operands[0] {
            Some(Attribute::Bool(c)) => {
                let (t, e) = if *c { (1, 0) } else { (0, 1) };
                vec![InvocationBounds { lower: 0, upper: Some(t) }, InvocationBounds { lower: 0, upper: Some(e) }]
            }
            _ => vec![InvocationBounds { lower: 0, upper: Some(1) }; 2],
        }
    }

    region_branch_defaults!(but_entry_bounds);
}

impl<'a> RegionBranchOpInterface<'a, BodyCx> for While<'a> {
    fn get_entry_successor_operands(&self, _: &Body<'a>, _: OpId, _: Succ) -> Vec<ValueId> {
        self.inits.clone()
    }

    fn get_successor_regions(&self, b: &Body<'a>, _: OpId, point: Point) -> Vec<Succ> {
        match point {
            Point::Terminator(t) if b[t].typed::<ConditionOp>().is_some() => vec![Succ::Region(1), Succ::Parent],
            _ => vec![Succ::Region(0)],
        }
    }

    fn get_successor_inputs(&self, b: &Body<'a>, op: OpId, successor: Succ) -> Vec<ValueId> {
        inputs(b, op, successor, 0)
    }

    region_branch_defaults!();
}

/// Implements `RegionBranchOpInterface` for ops that run one of their regions and leave; their
/// `entry_for` picks the regions entered given the operands' constant values
macro_rules! run_once {
    ($($op:ident),+) => {$(
        impl<'a> RegionBranchOpInterface<'a, BodyCx> for $op<'a> {
            fn get_entry_successor_operands(&self, _: &Body<'a>, _: OpId, _: Succ) -> Vec<ValueId> {
                Vec::new()
            }

            fn get_successor_regions(&self, b: &Body<'a>, op: OpId, point: Point) -> Vec<Succ> {
                match point {
                    Point::Parent => (0..b[op].regions().len()).map(Succ::Region).collect(),
                    Point::Terminator(_) => vec![Succ::Parent],
                }
            }

            fn get_entry_successor_regions(&self, b: &Body<'a>, op: OpId, operands: &[Option<Attribute<'a>>]) -> Vec<Succ> {
                self.entry_for(b, op, operands)
            }

            fn get_successor_inputs(&self, b: &Body<'a>, op: OpId, successor: Succ) -> Vec<ValueId> {
                match successor {
                    Succ::Region(_) => Vec::new(),
                    Succ::Parent => b[op].results.to_vec(),
                }
            }

            fn get_region_invocation_bounds(&self, b: &Body<'a>, op: OpId, operands: &[Option<Attribute<'a>>]) -> Vec<InvocationBounds> {
                self.bounds_for(b, op, operands)
            }

            region_branch_defaults!(but_entry_bounds);
        }
    )+};
}

run_once!(ExecuteRegion, IndexSwitch);

/// The regions a `run_once!` op enters, given its operands' constant values
trait EntryFor<'a> {
    fn entry_for(&self, b: &Body<'a>, op: OpId, operands: &[Option<Attribute<'a>>]) -> Vec<Succ>;

    /// How often each region runs: unknown unless the op says
    fn bounds_for(&self, b: &Body<'a>, op: OpId, _: &[Option<Attribute<'a>>]) -> Vec<InvocationBounds> {
        vec![InvocationBounds { lower: 0, upper: None }; b[op].regions().len()]
    }
}

impl<'a> EntryFor<'a> for ExecuteRegion<'a> {
    /// `scf.execute_region` always enters its region
    fn entry_for(&self, b: &Body<'a>, op: OpId, _: &[Option<Attribute<'a>>]) -> Vec<Succ> {
        self.get_successor_regions(b, op, Point::Parent)
    }
}

impl<'a> EntryFor<'a> for IndexSwitch<'a> {
    /// The case region the selector's constant value picks: the default region (0) when no case
    /// matches
    fn entry_for(&self, b: &Body<'a>, op: OpId, operands: &[Option<Attribute<'a>>]) -> Vec<Succ> {
        let Some(v) = Body::selector_of(&operands[0]) else { return self.get_successor_regions(b, op, Point::Parent) };
        let cases: Vec<i64> = self.cases.dense_values().unwrap_or_default();
        vec![Succ::Region(cases.iter().position(|x| i128::from(*x) == v).map_or(0, |i| i + 1))]
    }

    /// `IndexSwitchOp::getRegionInvocationBounds`: of a constant selector the region it picks runs
    /// once and the others never, else each at most once
    fn bounds_for(&self, b: &Body<'a>, op: OpId, operands: &[Option<Attribute<'a>>]) -> Vec<InvocationBounds> {
        let n = b[op].regions().len();
        match Body::selector_of(&operands[0]) {
            Some(v) => {
                let cases: Vec<i64> = self.cases.dense_values().unwrap_or_default();
                let live = cases.iter().position(|x| i128::from(*x) == v).unwrap_or(n - 1);
                (0..n).map(|i| InvocationBounds { lower: 0, upper: Some(u32::from(i == live)) }).collect()
            }
            None => vec![InvocationBounds { lower: 0, upper: Some(1) }; n],
        }
    }
}

forward_all_terminator!(YieldOp);

impl<'a> RegionBranchTerminatorOpInterface<'a, BodyCx> for ConditionOp<'a> {
    fn get_mutable_successor_operands(&self, b: &Body<'a>, op: OpId, _: Succ) -> Vec<Operand> {
        (1..b[op].operands().len()).map(|i| (op, i)).collect()
    }

    fn get_successor_regions(&self, b: &Body<'a>, op: OpId, operands: &[Option<Attribute<'a>>]) -> Vec<Succ> {
        let Some(parent) = b.parent_op(op) else { return Vec::new() };
        let all = b.region_successors(parent, Point::Terminator(op)).into_iter().map(|(s, _)| s);
        match Body::selector_of(&operands[0]) {
            Some(1) => all.filter(|s| *s != Succ::Parent).collect(),
            Some(_) => all.filter(|s| *s == Succ::Parent).collect(),
            None => all.collect(),
        }
    }
}

impl Body<'_> {
    pub fn const_trip_count(&self, lb: Ofr, ub: Ofr, step: Ofr, signed: bool) -> Option<mlirformat::ApInt> {
        use core::cmp::Ordering;
        use mlirformat::{ApInt, Type};
        const INDEX_BITS: u32 = 64;
        let shape = |o: Ofr| match o {
            Ofr::V(v) if !matches!(self[v].ty, Type::Index) => self[v].ty.int_width().map_or((INDEX_BITS, true), |w| (w.0, false)),
            _ => (INDEX_BITS, true),
        };
        let (width, _) = shape(lb);
        if shape(lb) != shape(ub) {
            return None;
        }
        let cst = |o: Ofr| match o {
            Ofr::C(c) => Some(ApInt::new(INDEX_BITS, c.into())),
            Ofr::V(v) => self.const_int(v),
        };
        if lb == ub {
            return Some(ApInt::zero(width));
        }
        if cst(lb).is_some_and(|l| l.is_zero()) && ub == step {
            return Some(ApInt::new(width, 1));
        }
        let step_c = cst(step);
        if step_c.is_some_and(|s| s.is_zero()) {
            return None;
        }
        let diff = match (cst(lb), cst(ub)) {
            (Some(l), Some(u)) => {
                let le = if signed { u.scmp(l) != Ordering::Greater } else { u.ucmp(l) != Ordering::Greater };
                if le {
                    return Some(ApInt::zero(width));
                }
                u.sub(l)
            }
            (Some(_), None) | (None, Some(_)) => return None,
            (None, None) => {
                let (Ofr::V(lb), Ofr::V(ub)) = (lb, ub) else { return None };
                let add = self.def_of::<arith::AddI>(ub)?;
                let flags_attr = self[add].get("overflowFlags");
                let flags = match &flags_attr {
                    Some(mlirformat::Attribute::Extended { ext, .. }) => ext.body.as_deref().unwrap_or(""),
                    _ => "",
                };
                if !flags.contains(if signed { "nsw" } else { "nuw" }) || self[add].operands()[0] != lb {
                    return None;
                }
                let d = cst(Ofr::V(self[add].operands()[1]))?;
                if d.is_negative() {
                    return Some(ApInt::zero(width));
                }
                d
            }
        };
        let s = step_c?;
        if signed && s.is_negative() {
            return None;
        }
        let (q, r) = (diff.udiv(s)?, diff.urem(s)?);
        Some(if r.is_zero() { q } else { q.add(ApInt::new(width, 1)) })
    }
}

impl DialectInliner for ScfDialect {
    fn legal_region(&self, _: &Body<'_>, _: crate::RegionId) -> bool {
        true
    }

    fn legal_op(&self, _: &Body<'_>, _: OpId) -> bool {
        true
    }

    fn replace_with_terminator(&self, b: &mut Body<'_>, op: OpId, results: &[ValueId]) {
        let Some(y) = b[op].typed::<YieldOp>() else { return };
        let values = y.results.clone();
        for (r, v) in results.iter().zip(values) {
            b.replace_all_uses(*r, v);
        }
    }
}

#[cfg(feature = "dialect.bufferization")]
mod bufferizable {
    use mlirformat::scf_hand;
    use mlirformat::scf;
    use mlirformat::bufferization;
    use alloc::format;
    use alloc::vec;
    use alloc::vec::Vec;

    use mlirformat::{Error, Shaped, ShapedKind, Type};

    use super::ScfDialect;
    use crate::{buffer_of, buffer_type, is_tensor, replace_with_buffers, AliasingOperand, AliasingValue, AnalysisState, Body, BufferRelation, Bufferizable, BufferizationOptions, Def, OpId, RegionId, Rewriter, ValueId};
    use mlirformat::interfaces::types::{Ofr, Operand};
    use mlirformat::scf::ForallOp;

    use crate::patterns::slice::ofr_mixed;

    struct For;
    struct If;
    struct Yield;
    struct ExecuteRegion;
    struct While;
    struct Condition;
    struct Forall;
    struct InParallel;
    struct IndexSwitch;

    impl ScfDialect {
        pub(crate) fn bufferizable_op(name: &str) -> Option<&'static dyn Bufferizable> {
            Some(match name {
                "scf.for" => &For,
                "scf.if" => &If,
                "scf.yield" => &Yield,
                "scf.execute_region" => &ExecuteRegion,
                "scf.while" => &While,
                "scf.condition" => &Condition,
                "scf.forall" => &Forall,
                "scf.forall.in_parallel" => &InParallel,
                "scf.index_switch" => &IndexSwitch,
                _ => return None,
            })
        }
    }

    fn body_of(b: &Body<'_>, op: OpId, r: usize) -> crate::BlockId {
        b[b[op].regions()[r]].blocks[0]
    }

    fn yield_of(b: &Body<'_>, op: OpId, r: usize) -> OpId {
        b.last_op(body_of(b, op, r)).expect("a terminator")
    }

    fn cast_buffer<'a>(rw: &mut Rewriter<'_, 'a>, o: &BufferizationOptions, buffer: ValueId, ty: &Type<'a>) -> ValueId {
        if rw.body[buffer].ty == *ty {
            return buffer;
        }
        o.cast(rw, ty.clone(), buffer)
    }

    fn region_contains(b: &Body<'_>, r: RegionId, mut of: Option<RegionId>) -> bool {
        while let Some(x) = of {
            if x == r {
                return true;
            }
            let op = b[x].parent;
            of = b[op].parent.and_then(|blk| b[blk].parent);
        }
        false
    }

    fn no_external_alias(s: &AnalysisState<'_>, b: &Body<'_>, v: ValueId, region: RegionId, except: ValueId) -> bool {
        s.alias_set(v).into_iter().filter(|a| *a != except).all(|a| match b[a].def {
            Def::Arg(blk, _) => {
                let r = b[blk].parent.expect("a region");
                r != region && region_contains(b, region, Some(r))
            }
            Def::Result(op, _) => region_contains(b, region, b[op].parent.and_then(|blk| b[blk].parent)),
        })
    }

    fn loop_iter_arg_type<'a>(o: &BufferizationOptions, b: &Body<'a>, op: OpId, arg: ValueId, init: ValueId, yv: ValueId, stack: &mut Vec<ValueId>) -> Result<Type<'a>, Error> {
        let init = crate::buffer_type_in(o, b, init, stack)?;
        if stack.iter().filter(|v| **v == arg).count() >= 2 {
            return Ok(init);
        }
        let yielded = if is_tensor(&b[yv].ty) { crate::buffer_type_in(o, b, yv, stack)? } else { b[yv].ty.clone() };
        if init == yielded {
            return Ok(yielded);
        }
        if memory_space(&init) != memory_space(&yielded) {
            return Err(Error(format!("'{}' op init_arg and yielded value bufferize to inconsistent memory spaces", b[op].name())));
        }
        let Type::Shaped(t) = &b[arg].ty else { return Err(Error("expected a tensor".into())) };
        Ok(BufferizationOptions::fully_dynamic(t, memory_space(&yielded)))
    }

    fn memory_space<'a>(t: &Type<'a>) -> Option<mlirformat::Attribute<'a>> {
        match t {
            Type::Shaped(m) => m.extras.iter().find(|a| !a.is_layout()).cloned(),
            _ => None,
        }
    }

    fn bb_arg_replacements(rw: &mut Rewriter<'_, '_>, block: crate::BlockId, old: &[ValueId]) -> Vec<ValueId> {
        rw.set_start(block);
        let new = rw.body[block].args.to_vec();
        new.iter()
            .zip(old)
            .map(|(n, o)| {
                if !is_tensor(&rw.body[*o].ty) {
                    return *n;
                }
                let ty = rw.body[*o].ty.clone();
                let t = rw.emit(bufferization::ToTensorOp { buffer: *n, buffer_ty: rw.body[*n].ty.clone(), result: ty, ..Default::default() });
                rw.body[t].results[0]
            })
            .collect()
    }

    fn may_have_zero_iterations(b: &Body<'_>, op: OpId) -> bool {
        match (b.const_index(b[op].operands()[0]), b.const_index(b[op].operands()[1])) {
            (Some(lb), Some(ub)) => ub <= lb,
            _ => true,
        }
    }

    impl For {
        fn iter_arg(b: &Body<'_>, op: OpId, i: usize) -> ValueId {
            b[body_of(b, op, 0)].args[i - 2]
        }

        fn relation(s: &AnalysisState<'_>, b: &Body<'_>, op: OpId, k: usize) -> BufferRelation {
            let arg = b[body_of(b, op, 0)].args[k + 1];
            let yielded = b[yield_of(b, op, 0)].operands()[k];
            if s.equivalent(arg, yielded) { BufferRelation::Equivalent } else { BufferRelation::Unknown }
        }

        fn iter_arg_type<'a>(o: &BufferizationOptions, b: &Body<'a>, op: OpId, k: usize, stack: &mut Vec<ValueId>) -> Result<Type<'a>, Error> {
            let arg = b[body_of(b, op, 0)].args[k + 1];
            loop_iter_arg_type(o, b, op, arg, b[op].operands()[3 + k], b[yield_of(b, op, 0)].operands()[k], stack)
        }
    }

    impl Bufferizable for For {
        fn reads(&self, s: &AnalysisState<'_>, b: &Body<'_>, (op, i): Operand) -> bool {
            may_have_zero_iterations(b, op) || s.value_read(b, Self::iter_arg(b, op, i))
        }

        fn aliasing_values(&self, s: &AnalysisState<'_>, b: &Body<'_>, (op, i): Operand) -> Vec<AliasingValue> {
            if i < 3 {
                return Vec::new();
            }
            let relation = Self::relation(s, b, op, i - 3);
            vec![AliasingValue { value: b[op].results[i - 3], relation, definite: relation == BufferRelation::Equivalent }]
        }

        fn writable(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: ValueId) -> bool {
            true
        }

        fn resolve_conflicts(&self, rw: &mut Rewriter<'_, '_>, s: &AnalysisState<'_>, op: OpId) -> Result<(), Error> {
            s.resolve_tensor_conflicts(rw, op)?;
            if s.options.copy_before_write {
                return Ok(());
            }
            let y = yield_of(rw.body, op, 0);
            let region = rw.body[op].regions()[0];
            rw.set_before(y);
            let n = rw.body[y].operands().len();
            for k in 0..n {
                let v = rw.body[y].operands()[k];
                let arg = rw.body[body_of(rw.body, op, 0)].args[k + 1];
                if !is_tensor(&rw.body[rw.body[op].operands()[3 + k]].ty) || no_external_alias(s, rw.body, v, region, arg) {
                    continue;
                }
                let t = s.allocate_tensor_for(rw, v, true)?;
                rw.modify(y, |b| b.set_operand(y, k, t));
            }
            Ok(())
        }

        fn buffer_type<'a>(&self, o: &BufferizationOptions, b: &Body<'a>, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Type<'a>, Error> {
            let op = b.owner_of(v);
            match b[v].def {
                Def::Result(_, k) => {
                    let arg = b[body_of(b, op, 0)].args[k as usize + 1];
                    crate::buffer_type_in(o, b, arg, stack)
                }
                Def::Arg(_, a) => Self::iter_arg_type(o, b, op, a as usize - 1, stack),
            }
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let old_body = body_of(rw.body, op, 0);
            let operands = rw.body[op].operands().to_vec();
            let results = rw.body[op].results.to_vec();
            let mut inits = Vec::new();
            for (k, v) in operands[3..].iter().enumerate() {
                if !is_tensor(&rw.body[*v].ty) {
                    inits.push(*v);
                    continue;
                }
                let b = buffer_of(rw, o, *v)?;
                let ty = buffer_type(o, rw.body, results[k])?;
                inits.push(cast_buffer(rw, o, b, &ty));
            }
            let tensors: Vec<bool> = operands[3..].iter().map(|v| is_tensor(&rw.body[*v].ty)).collect();
            let types: Vec<Type<'_>> = inits.iter().map(|v| rw.body[*v].ty.clone()).collect();
            let mut new_operands = operands[..3].to_vec();
            new_operands.extend(&inits);
            let old_args = rw.body[old_body].args.to_vec();
            let mut arg_types = vec![(rw.body[old_args[0]].ty.clone(), rw.body[old_args[0]].loc.clone())];
            arg_types.extend(types.iter().zip(&old_args[1..]).map(|(t, a)| (t.clone(), rw.body[*a].loc.clone())));
            let n = rw.remake(op, &new_operands, &types);
            let r = rw.body[n].regions()[0];
            rw.body.add_block(r, &arg_types);
            let new_body = body_of(rw.body, n, 0);
            let new_args = rw.body[new_body].args.to_vec();
            rw.set_start(new_body);
            let mut repl = vec![new_args[0]];
            for (k, a) in new_args[1..].iter().enumerate() {
                if tensors[k] {
                    let ty = rw.body[old_args[k + 1]].ty.clone();
                    let t = rw.emit(bufferization::ToTensorOp { buffer: *a, buffer_ty: rw.body[*a].ty.clone(), result: ty, ..Default::default() });
                    repl.push(rw.body[t].results[0]);
                } else {
                    repl.push(*a);
                }
            }
            rw.merge_blocks(old_body, new_body, &repl);
            let new_results = rw.body[n].results.to_vec();
            replace_with_buffers(rw, op, &new_results);
            Ok(())
        }

        fn verify(&self, s: &AnalysisState<'_>, b: &Body<'_>, op: OpId) -> Result<(), Error> {
            if s.options.allow_return_allocs_from_loops {
                return Ok(());
            }
            for (k, r) in b[op].results.iter().enumerate() {
                if is_tensor(&b[*r].ty) && Self::relation(s, b, op, k) != BufferRelation::Equivalent {
                    return Err(Error(format!("Yield operand #{k} is not equivalent to the corresponding iter bbArg")));
                }
            }
            Ok(())
        }
    }

    impl Bufferizable for If {
        fn aliasing_operands(&self, _: &AnalysisState<'_>, b: &Body<'_>, v: ValueId) -> Vec<AliasingOperand> {
            let Def::Result(op, k) = b[v].def else { return Vec::new() };
            (0..2).map(|r| AliasingOperand { operand: (yield_of(b, op, r), k as usize), relation: BufferRelation::Equivalent, definite: false }).collect()
        }

        fn buffer_type<'a>(&self, o: &BufferizationOptions, b: &Body<'a>, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Type<'a>, Error> {
            let Def::Result(op, k) = b[v].def else { return Err(Error("expected a result".into())) };
            let mut types = Vec::new();
            for r in 0..2 {
                let yv = b[yield_of(b, op, r)].operands()[k as usize];
                types.push(if is_tensor(&b[yv].ty) { crate::buffer_type_in(o, b, yv, stack)? } else { b[yv].ty.clone() });
            }
            if types[0] == types[1] {
                return Ok(types.swap_remove(0));
            }
            let space = |t: &Type<'a>| match t {
                Type::Shaped(m) => m.extras.iter().find(|a| !a.is_layout()).cloned(),
                _ => None,
            };
            if space(&types[0]) != space(&types[1]) {
                return Err(Error(format!("'{}' op inconsistent memory space on then/else branches", b[op].name())));
            }
            let Type::Shaped(t) = &b[v].ty else { return Err(Error("expected a tensor".into())) };
            Ok(BufferizationOptions::fully_dynamic(&Shaped { kind: ShapedKind::Tensor, ..*t.clone() }, space(&types[0])))
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let results = rw.body[op].results.to_vec();
            let mut types = Vec::new();
            for r in &results {
                types.push(if is_tensor(&rw.body[*r].ty) { buffer_type(o, rw.body, *r)? } else { rw.body[*r].ty.clone() });
            }
            let ins = rw.body[op].operands();
            let n = rw.remake(op, &ins, &types);
            for r in rw.body[n].regions() {
                rw.body.add_block(r, &[]);
            }
            for r in 0..2 {
                let (from, to) = (body_of(rw.body, op, r), body_of(rw.body, n, r));
                rw.merge_blocks(from, to, &[]);
            }
            let new_results = rw.body[n].results.to_vec();
            replace_with_buffers(rw, op, &new_results);
            Ok(())
        }
    }

    impl ExecuteRegion {
        fn unique_yield(b: &Body<'_>, op: OpId) -> Option<OpId> {
            let mut yields = b[b[op].regions()[0]].blocks.iter().filter_map(|blk| b.last_op(*blk).filter(|t| b[*t].is::<scf::YieldOp>()));
            let y = yields.next()?;
            yields.next().is_none().then_some(y)
        }
    }

    impl Bufferizable for ExecuteRegion {
        fn unstructured_control_flow(&self, _: &Body<'_>, _: OpId) -> bool {
            true
        }

        fn writable(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: ValueId) -> bool {
            true
        }

        fn buffer_type<'a>(&self, o: &BufferizationOptions, b: &Body<'a>, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Type<'a>, Error> {
            AnalysisState::unstructured_buffer_type(o, b, v, stack)
        }

        fn verify(&self, _: &AnalysisState<'_>, b: &Body<'_>, op: OpId) -> Result<(), Error> {
            match Self::unique_yield(b, op) {
                Some(_) => Ok(()),
                None => Err(Error(format!("'{}' op op without unique scf.yield is not supported", b[op].name()))),
            }
        }

        fn aliasing_operands(&self, _: &AnalysisState<'_>, b: &Body<'_>, v: ValueId) -> Vec<AliasingOperand> {
            match b[v].def {
                Def::Result(op, k) => Self::unique_yield(b, op).map_or_else(Vec::new, |y| vec![AliasingOperand { operand: (y, k as usize), relation: BufferRelation::Equivalent, definite: true }]),
                Def::Arg(..) => AnalysisState::branch_aliasing_operands(b, v),
            }
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let y = Self::unique_yield(rw.body, op).ok_or_else(|| Error("op without unique scf.yield is not supported".into()))?;
            let mut types = Vec::new();
            for v in rw.body[y].operands().to_vec() {
                types.push(if is_tensor(&rw.body[v].ty) { buffer_type(o, rw.body, v)? } else { rw.body[v].ty.clone() });
            }
            let n = rw.remake(op, &[], &types);
            let (from, to) = (rw.body[op].regions()[0], rw.body[n].regions()[0]);
            rw.inline_region_before(from, to, None);
            for blk in rw.body[to].blocks.to_vec() {
                crate::bufferize_block_signature(rw, o, blk)?;
            }
            let new_results = rw.body[n].results.to_vec();
            replace_with_buffers(rw, op, &new_results);
            Ok(())
        }
    }

    impl While {
        fn args(b: &Body<'_>, op: OpId, r: usize) -> Vec<ValueId> {
            b[body_of(b, op, r)].args.to_vec()
        }

        fn relation(s: &AnalysisState<'_>, b: &Body<'_>, op: OpId, k: usize) -> BufferRelation {
            let (before, after) = (Self::args(b, op, 0), Self::args(b, op, 1));
            let Some(cond_arg) = before.get(k).filter(|a| b[**a].ty == b[b[op].results[k]].ty) else { return BufferRelation::Unknown };
            let cond = b[yield_of(b, op, 0)].operands()[1 + k];
            let y = b[yield_of(b, op, 1)].operands()[k];
            if s.equivalent(*cond_arg, cond) && s.equivalent(after[k], y) { BufferRelation::Equivalent } else { BufferRelation::Unknown }
        }

        fn equivalent(s: &AnalysisState<'_>, b: &Body<'_>, args: &[ValueId], values: &[ValueId]) -> Vec<usize> {
            args.iter().zip(values).enumerate().filter(|(_, (a, v))| is_tensor(&b[**a].ty) && is_tensor(&b[**v].ty) && s.equivalent(**a, **v)).map(|(k, _)| k).collect()
        }
    }

    impl Bufferizable for While {
        fn writes(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
            true
        }

        fn aliasing_values(&self, s: &AnalysisState<'_>, b: &Body<'_>, (op, i): Operand) -> Vec<AliasingValue> {
            let Some(r) = b[op].results.get(i).filter(|r| b[**r].ty == b[b[op].operands()[i]].ty) else { return Vec::new() };
            let relation = Self::relation(s, b, op, i);
            vec![AliasingValue { value: *r, relation, definite: relation == BufferRelation::Equivalent }]
        }

        fn writable(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: ValueId) -> bool {
            true
        }

        fn resolve_conflicts(&self, rw: &mut Rewriter<'_, '_>, s: &AnalysisState<'_>, op: OpId) -> Result<(), Error> {
            s.resolve_tensor_conflicts(rw, op)?;
            if s.options.copy_before_write {
                return Ok(());
            }
            let b = &*rw.body;
            let c = yield_of(b, op, 0);
            let y = yield_of(b, op, 1);
            let cond_args = b[c].operands()[1..].to_vec();
            let before = Self::equivalent(s, b, &Self::args(b, op, 0), &cond_args);
            let after = Self::equivalent(s, b, &Self::args(b, op, 1), &b[y].operands());
            rw.set_before(c);
            for (k, v) in cond_args.iter().enumerate() {
                if !is_tensor(&rw.body[*v].ty) || (after.contains(&k) && before.contains(&k)) {
                    continue;
                }
                let t = s.allocate_tensor_for(rw, *v, true)?;
                rw.modify(c, |b| b.set_operand(c, k + 1, t));
            }
            Ok(())
        }

        fn buffer_type<'a>(&self, o: &BufferizationOptions, b: &Body<'a>, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Type<'a>, Error> {
            let op = b.owner_of(v);
            let k = match b[v].def {
                Def::Arg(blk, a) if b[blk].parent == Some(b[op].regions()[0]) => {
                    let y = b[yield_of(b, op, 1)].operands()[a as usize];
                    return loop_iter_arg_type(o, b, op, v, b[op].operands()[a as usize], y, stack);
                }
                Def::Arg(_, a) | Def::Result(_, a) => a as usize,
            };
            let cv = b[yield_of(b, op, 0)].operands()[1 + k];
            if is_tensor(&b[cv].ty) { crate::buffer_type_in(o, b, cv, stack) } else { Ok(b[cv].ty.clone()) }
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let (old_before, old_after) = (Self::args(rw.body, op, 0), Self::args(rw.body, op, 1));
            let operands = rw.body[op].operands().to_vec();
            let mut inits = Vec::new();
            for (k, v) in operands.iter().enumerate() {
                let init = if is_tensor(&rw.body[*v].ty) { buffer_of(rw, o, *v)? } else { *v };
                if !is_tensor(&rw.body[old_before[k]].ty) {
                    inits.push(init);
                    continue;
                }
                let ty = buffer_type(o, rw.body, old_before[k])?;
                inits.push(cast_buffer(rw, o, init, &ty));
            }
            let mut after_types = Vec::new();
            for a in &old_after {
                after_types.push(if is_tensor(&rw.body[*a].ty) { buffer_type(o, rw.body, *a)? } else { rw.body[*a].ty.clone() });
            }
            let before_types: Vec<Type<'_>> = inits.iter().map(|v| rw.body[*v].ty.clone()).collect();
            let loc = rw.body[op].loc();
            let before_args: Vec<_> = before_types.iter().map(|t| (t.clone(), loc.clone())).collect();
            let after_args: Vec<_> = after_types.iter().map(|t| (t.clone(), loc.clone())).collect();
            let n = rw.remake(op, &inits, &after_types);
            let rs = rw.body[n].regions();
            rw.body.add_block(rs[0], &before_args);
            rw.body.add_block(rs[1], &after_args);
            for (r, old_args) in [(0, &old_before), (1, &old_after)] {
                let (from, to) = (body_of(rw.body, op, r), body_of(rw.body, n, r));
                let repl = bb_arg_replacements(rw, to, old_args);
                rw.merge_blocks(from, to, &repl);
            }
            let new_results = rw.body[n].results.to_vec();
            replace_with_buffers(rw, op, &new_results);
            Ok(())
        }

        fn verify(&self, s: &AnalysisState<'_>, b: &Body<'_>, op: OpId) -> Result<(), Error> {
            if s.options.allow_return_allocs_from_loops {
                return Ok(());
            }
            for (r, skip, what) in [(0, 1, "Condition arg"), (1, 0, "Yield operand")] {
                let t = yield_of(b, op, r);
                let args = Self::args(b, op, r);
                for (k, v) in b[t].operands()[skip..].iter().enumerate() {
                    if is_tensor(&b[*v].ty) && !args.get(k).is_some_and(|a| s.equivalent(*v, *a)) {
                        return Err(Error(format!("{what} #{k} is not equivalent to the corresponding iter bbArg")));
                    }
                }
            }
            Ok(())
        }
    }

    impl Bufferizable for Condition {
        fn writes(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
            false
        }

        fn must_in_place(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
            true
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let w = rw.body.parent_op(op).ok_or_else(|| Error("expected an scf.while".into()))?;
            let operands = rw.body[op].operands().to_vec();
            let mut new = vec![operands[0]];
            for (k, v) in operands[1..].iter().enumerate() {
                if !is_tensor(&rw.body[*v].ty) {
                    new.push(*v);
                    continue;
                }
                let buffer = buffer_of(rw, o, *v)?;
                let arg = rw.body[body_of(rw.body, w, 1)].args[k];
                let ty = buffer_type(o, rw.body, arg)?;
                new.push(cast_buffer(rw, o, buffer, &ty));
            }
            rw.modify(op, |b| b.set_operands(op, new));
            Ok(())
        }
    }

    impl Forall {
        fn of<'b, 'a>(b: &'b Body<'a>, op: OpId) -> &'b ForallOp<'a> {
            b[op].typed::<ForallOp>().expect("an scf.forall")
        }

        /// The operand index of the first shared output
        fn outputs_at(b: &Body<'_>, op: OpId) -> usize {
            let f = Self::of(b, op);
            f.dynamic_lower_bound.len() + f.dynamic_upper_bound.len() + f.dynamic_step.len()
        }

        /// How many induction variables it has
        fn rank(b: &Body<'_>, op: OpId) -> usize {
            crate::view_like::statics(&Self::of(b, op).static_lower_bound).len()
        }

        fn repetitive(b: &Body<'_>, op: OpId) -> bool {
            let f = Self::of(b, op);
            let list = |statics: &mlirformat::Attribute<'_>, dynamic: &[ValueId]| -> Vec<Option<i64>> {
                ofr_mixed(&crate::view_like::statics(statics), dynamic).into_iter().map(|o| match o {
                    Ofr::C(c) => Some(c),
                    Ofr::V(v) => b.const_index(v),
                }).collect()
            };
            let (lbs, ubs, steps) = (list(&f.static_lower_bound, &f.dynamic_lower_bound), list(&f.static_upper_bound, &f.dynamic_upper_bound), list(&f.static_step, &f.dynamic_step));
            lbs.iter().zip(&ubs).zip(&steps).any(|((lb, ub), step)| match (lb, ub, step) {
                (Some(lb), Some(ub), Some(step)) => lb + step < *ub,
                _ => true,
            })
        }
    }

    impl Bufferizable for Forall {
        fn aliasing_values(&self, _: &AnalysisState<'_>, b: &Body<'_>, (op, i): Operand) -> Vec<AliasingValue> {
            match i.checked_sub(Self::outputs_at(b, op)) {
                Some(k) => vec![AliasingValue::equivalent(b[op].results[k])],
                None => Vec::new(),
            }
        }

        fn writable(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: ValueId) -> bool {
            true
        }

        fn buffer_type<'a>(&self, o: &BufferizationOptions, b: &Body<'a>, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Type<'a>, Error> {
            let op = b.owner_of(v);
            let k = match b[v].def {
                Def::Arg(_, a) => a as usize - Self::rank(b, op),
                Def::Result(_, k) => k as usize,
            };
            crate::buffer_type_in(o, b, b[op].operands()[Self::outputs_at(b, op) + k], stack)
        }

        fn repetitive_region(&self, b: &Body<'_>, op: OpId, _: usize) -> bool {
            Self::repetitive(b, op)
        }

        fn parallel_region(&self, b: &Body<'_>, op: OpId, _: usize) -> bool {
            Self::repetitive(b, op)
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let at = Self::outputs_at(rw.body, op);
            let rank = Self::rank(rw.body, op);
            let outputs = rw.body[op].operands()[at..].to_vec();
            let mut buffers = Vec::new();
            for v in &outputs {
                buffers.push(buffer_of(rw, o, *v)?);
            }
            let old_body = body_of(rw.body, op, 0);
            let old_args = rw.body[old_body].args.to_vec();
            rw.set_start(old_body);
            for (a, buf) in old_args[rank..].iter().zip(&buffers) {
                let ty = rw.body[*a].ty.clone();
                let t = rw.emit(bufferization::ToTensorOp { buffer: *buf, buffer_ty: rw.body[*buf].ty.clone(), result: ty, ..Default::default() });
                let tv = rw.body[t].results[0];
                for (user, k) in rw.body.uses_of(*a) {
                    if user != rw.body.owner_of(tv) {
                        rw.modify(user, |b| b.set_operand(user, k, tv));
                    }
                }
            }
            let ins = rw.body[op].operands();
            let f = Self::of(rw.body, op);
            let segs = [f.dynamic_lower_bound.len(), f.dynamic_upper_bound.len(), f.dynamic_step.len(), 0];
            let ivs: Vec<_> = old_args[..rank].iter().map(|a| (rw.body[*a].ty.clone(), rw.body[*a].loc.clone())).collect();
            rw.set_before(op);
            let n = rw.remake_cut(op, &ins[..at], &[], Some(&segs));
            let r = rw.body[n].regions()[0];
            rw.body.add_block(r, &ivs);
            let new_body = body_of(rw.body, n, 0);
            let mut repl = rw.body[new_body].args.to_vec();
            repl.extend(old_args[rank..].iter().copied());
            rw.merge_blocks(old_body, new_body, &repl);
            replace_with_buffers(rw, op, &buffers);
            Ok(())
        }
    }

    impl Bufferizable for InParallel {}

    impl Bufferizable for IndexSwitch {
        fn aliasing_operands(&self, _: &AnalysisState<'_>, b: &Body<'_>, v: ValueId) -> Vec<AliasingOperand> {
            let Def::Result(op, k) = b[v].def else { return Vec::new() };
            let n = b[op].regions().len();
            (1..n).chain([0]).map(|r| AliasingOperand { operand: (yield_of(b, op, r), k as usize), relation: BufferRelation::Equivalent, definite: false }).collect()
        }

        fn buffer_type<'a>(&self, o: &BufferizationOptions, b: &Body<'a>, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Type<'a>, Error> {
            let Def::Result(op, k) = b[v].def else { return Err(Error("expected a result".into())) };
            let mut ty: Option<Type<'a>> = None;
            for r in [0].into_iter().chain(1..b[op].regions().len()) {
                let yv = b[yield_of(b, op, r)].operands()[k as usize];
                let t = if is_tensor(&b[yv].ty) { crate::buffer_type_in(o, b, yv, stack)? } else { b[yv].ty.clone() };
                ty = Some(match ty {
                    None => t,
                    Some(prev) if prev == t => prev,
                    Some(prev) if memory_space(&prev) != memory_space(&t) => return Err(Error(format!("'{}' op inconsistent memory space on switch cases", b[op].name()))),
                    Some(prev) => {
                        let Type::Shaped(s) = &b[v].ty else { return Err(Error("expected a tensor".into())) };
                        BufferizationOptions::fully_dynamic(s, memory_space(&prev))
                    }
                });
            }
            ty.ok_or_else(|| Error("a switch without regions".into()))
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let results = rw.body[op].results.to_vec();
            let mut types = Vec::new();
            for r in &results {
                types.push(if is_tensor(&rw.body[*r].ty) { buffer_type(o, rw.body, *r)? } else { rw.body[*r].ty.clone() });
            }
            let n_regions = rw.body[op].regions().len();
            let ins = rw.body[op].operands();
            let n = rw.remake(op, &ins, &types);
            for r in 0..n_regions {
                let (from, to) = (rw.body[op].regions()[r], rw.body[n].regions()[r]);
                rw.inline_region_before(from, to, None);
            }
            let new_results = rw.body[n].results.to_vec();
            replace_with_buffers(rw, op, &new_results);
            Ok(())
        }
    }

    impl Bufferizable for Yield {
        fn writes(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
            false
        }

        fn aliasing_values(&self, _: &AnalysisState<'_>, b: &Body<'_>, (op, i): Operand) -> Vec<AliasingValue> {
            let Some(p) = b.parent_op(op) else { return Vec::new() };
            if b[p].is::<scf_hand::If>() { vec![AliasingValue { value: b[p].results[i], relation: BufferRelation::Equivalent, definite: false }] } else if b[p].is::<scf_hand::ExecuteRegion>() { vec![AliasingValue::equivalent(b[p].results[i])] } else { Vec::new() }
        }

        fn must_in_place(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
            true
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let Some(p) = rw.body.parent_op(op) else { return Err(Error("unsupported scf::YieldOp parent".into())) };
            let d = &rw.body[p];
            if !(d.is::<scf_hand::ExecuteRegion>() || d.is::<scf_hand::If>() || d.is::<scf_hand::IndexSwitch>() || d.is::<scf_hand::For>() || d.is::<scf_hand::While>()) {
                return Err(Error("unsupported scf::YieldOp parent".into()));
            }
            let operands = rw.body[op].operands().to_vec();
            let mut new = Vec::new();
            for (k, v) in operands.iter().enumerate() {
                if !is_tensor(&rw.body[*v].ty) {
                    new.push(*v);
                    continue;
                }
                let mut buffer = buffer_of(rw, o, *v)?;
                let d = &rw.body[p];
                if d.is::<scf_hand::For>() || d.is::<scf_hand::If>() || d.is::<scf_hand::IndexSwitch>() {
                    let r = rw.body[p].results[k];
                    let ty = buffer_type(o, rw.body, r)?;
                    buffer = cast_buffer(rw, o, buffer, &ty);
                } else if rw.body[p].is::<scf_hand::While>() {
                    let arg = rw.body[body_of(rw.body, p, 0)].args[k];
                    let ty = buffer_type(o, rw.body, arg)?;
                    buffer = cast_buffer(rw, o, buffer, &ty);
                }
                new.push(buffer);
            }
            rw.modify(op, |b| b.set_operands(op, new));
            Ok(())
        }
    }
}
