#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from scf_ops.rs ----

/// Whether `r` has at most `max` blocks, none with arguments
pub(super) fn plain(p: &Printer<'_, '_>, r: RegionId, max: usize) -> bool {
    let blocks = p.blocks_of(r);
    blocks.len() <= max && blocks.iter().all(|b| p.args_of(*b).is_empty())
}

/// Writes `%arg = %init` pairs
pub(super) fn bind(p: &mut Printer<'_, '_>, args: &[crate::BlockArg<'_>], inits: &[ValueId]) -> fmt::Result {
    for (i, (a, v)) in args.iter().zip(inits).enumerate() {
        if i > 0 {
            p.write_str(", ")?;
        }
        p.value(a.value)?;
        p.write_str(" = ")?;
        p.value(*v)?;
    }
    Ok(())
}

/// The scf ops of a custom form of MLIR's C++ over their generated structs: `scf.forall` and
/// `scf.parallel`
mod by_hand {
    use crate::{ir::{Attribute, FunctionType, Operation, Type}, op::{Str, Template}};
    use crate::op::{self as hand, by_hand, prop, segments, split, visible};
    use crate::parse::{Parser, R};
    use crate::print::{Printer, Sep};
    use crate::scf;
    use crate::{RegionId, ValueId};
    use alloc::string::String;
    use alloc::vec;
    use alloc::vec::Vec;
    use core::fmt::{self, Write};

    pub fn templates() -> Vec<Template> {
        vec![
            by_hand(scf::ForallOp::template(), parse_forall, print_forall),
            by_hand(scf::ParallelOp::template(), parse_parallel, print_parallel),
            by_hand(scf::InParallelOp::template(), parse_in_parallel, print_in_parallel),
        ]
    }

    /// `(%i, %j)`: names
    fn ivs(p: &mut Parser<'_, '_>) -> R<Vec<String>> {
        p.expect("(")?;
        let mut names = Vec::new();
        while !p.eat(")") {
            names.push(String::from(p.sigil('%')?));
            p.eat(",");
        }
        Ok(names)
    }

    fn write_ivs(p: &mut Printer<'_, '_>, args: &[crate::BlockArg<'_>]) -> fmt::Result {
        p.write_char('(')?;
        for (i, a) in args.iter().enumerate() {
            p.write_str(if i > 0 { ", " } else { "" })?;
            p.value(a.value)?;
        }
        p.write_char(')')
    }

    /// The terminator `scf.forall.in_parallel` with its empty block, where the body has none
    fn close_forall(p: &mut Parser<'_, '_>, r: RegionId) {
        let ends = {
            let (ir, _) = p.ir_mut();
            ir.blocks(r).last().is_some_and(|b| ir.node(*b).ops.last().is_some_and(|o| o.name == "scf.forall.in_parallel"))
        };
        if ends {
            return;
        }
        let inner = p.empty_region();
        p.ensure_block(inner, "bb0");
        p.close_region(r, "scf.forall.in_parallel");
        let (ir, _) = p.ir_mut();
        if let Some(&b) = ir.blocks(r).last()
            && let Some(op) = ir.node_mut(b).ops.last_mut()
        {
            op.regions = vec![inner];
        }
    }

    /// `scf.forall (%i) in (%n) [shared_outs(%o = %x) -> (t)] { .. } {..}`, or with
    /// `= (lbs) to (ubs) step (steps)`
    fn parse_forall<'a>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
        let names = ivs(p)?;
        let n = names.len();
        let zeros = || Attribute::DenseArray { ty: Type::int(64), values: vec![Str::Borrowed("0"); n].into() };
        let ones = || Attribute::DenseArray { ty: Type::int(64), values: vec![Str::Borrowed("1"); n].into() };
        let ((lb, lbs), (ub, ubs), (st, steps)) = if p.eat_kw("in") {
            ((zeros(), Vec::new()), hand::mixed(p, "(", ")")?, (ones(), Vec::new()))
        } else {
            p.expect("=")?;
            let lower = hand::mixed(p, "(", ")")?;
            p.expect_lit("to")?;
            let upper = hand::mixed(p, "(", ")")?;
            p.expect_lit("step")?;
            (lower, upper, hand::mixed(p, "(", ")")?)
        };
        let (out_names, outs) = if p.eat_kw("shared_outs") { hand::bindings(p)? } else { Default::default() };
        let results = if p.eat("->") { hand::result_types(p)? } else { Vec::new() };
        if results.len() != outs.len() {
            return p.err("expected as many result types as shared outputs");
        }
        let body = p.region()?;
        let dict = p.opt_dict()?;
        close_forall(p, body);
        let mut args: Vec<_> = names.into_iter().map(|n| p.new_arg(n, Type::Index, None)).collect();
        for (name, t) in out_names.into_iter().zip(&results) {
            args.push(p.new_arg(name, t.clone(), None));
        }
        p.set_entry_args(body, args);
        let props = vec![
            segments(&[lbs.len(), ubs.len(), steps.len(), outs.len()]),
            hand::named("staticLowerBound", lb),
            hand::named("staticStep", st),
            hand::named("staticUpperBound", ub),
        ];
        let mut inputs: Vec<Type<'a>> = (0..lbs.len() + ubs.len() + steps.len()).map(|_| Type::Index).collect();
        inputs.extend(results.iter().cloned());
        let operands: Vec<ValueId> = lbs.into_iter().chain(ubs).chain(steps).chain(outs).collect();
        let (properties, attributes) = split(p, "scf.forall", props, dict);
        let loc = p.opt_loc()?;
        Ok(Operation { name: Str::Borrowed("scf.forall"), operands, properties, attributes, regions: vec![body], ty: FunctionType { inputs, results }, loc, ..Operation::default() })
    }

    fn print_forall(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
        let [body] = op.regions.as_slice() else { return None };
        let [nl, nu, ns, no] = hand::sizes(op)?[..] else { return None };
        let lb = prop(op, "staticLowerBound")?.dense_values()?;
        let ub = prop(op, "staticUpperBound")?.dense_values()?;
        let st = prop(op, "staticStep")?.dense_values()?;
        let n = ub.len();
        if lb.len() != n || st.len() != n || hand::dynamic_count(&lb) != nl || hand::dynamic_count(&ub) != nu || hand::dynamic_count(&st) != ns || nl + nu + ns + no != op.operands.len() || op.ty.results.len() != no {
            return None;
        }
        let args = p.entry_args(*body)?;
        if args.len() != n + no {
            return None;
        }
        let (lbs, rest) = op.operands.split_at(nl);
        let (ubs, rest) = rest.split_at(nu);
        let (steps, outs) = rest.split_at(ns);
        // (MLIR's `isNormalized`: its bounds' `getConstantIntValue`, a dynamic one an `arith.constant`'s)
        let all = |statics: &[i64], dynamic: &[ValueId], want: i64| {
            let mut dynamic = dynamic.iter();
            statics.iter().all(|s| match *s == i64::MIN {
                true => dynamic.next().and_then(|v| p.constant_int(*v)) == Some(want),
                false => *s == want,
            })
        };
        let normalized = all(&lb, lbs, 0) && all(&st, steps, 1);
        let attrs = visible(op, &["operandSegmentSizes", "staticLowerBound", "staticUpperBound", "staticStep"]);
        Some((|| {
            p.op_name(&op.name)?;
            p.write_char(' ')?;
            write_ivs(p, &args[..n])?;
            if normalized {
                p.write_str(" in ")?;
                hand::write_mixed(p, "(", ")", &ub, ubs)?;
            } else {
                p.write_str(" = ")?;
                hand::write_mixed(p, "(", ")", &lb, lbs)?;
                p.write_str(" to ")?;
                hand::write_mixed(p, "(", ")", &ub, ubs)?;
                p.write_str(" step ")?;
                hand::write_mixed(p, "(", ")", &st, steps)?;
            }
            if no > 0 {
                p.write_str(" shared_outs")?;
                p.write_char('(')?;
                for (i, (a, v)) in args[n..].iter().zip(outs).enumerate() {
                    p.write_str(if i > 0 { ", " } else { "" })?;
                    p.value(a.value)?;
                    p.write_str(" = ")?;
                    p.value(*v)?;
                }
                p.write_char(')')?;
                write!(p, " -> ({})", Sep(&op.ty.results, ", "))?;
            }
            p.write_char(' ')?;
            if no == 0 {
                p.region_body(*body, "scf.forall.in_parallel")?;
            } else {
                p.region(*body, false)?;
            }
            p.attr_dict("", &attrs, &[])?;
            p.loc(&op.loc)
        })())
    }

    /// `scf.parallel (%i) = (%lb) to (%ub) step (%st) [init (%x)] [-> t] { .. } {..}`
    fn parse_parallel<'a>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
        let names = ivs(p)?;
        p.expect("=")?;
        p.expect("(")?;
        let lbs = p.list(")", |p| p.value())?;
        p.expect_lit("to")?;
        p.expect("(")?;
        let ubs = p.list(")", |p| p.value())?;
        p.expect_lit("step")?;
        p.expect("(")?;
        let steps = p.list(")", |p| p.value())?;
        let inits = if p.eat_kw("init") {
            p.expect("(")?;
            p.list(")", |p| p.value())?
        } else {
            Vec::new()
        };
        let results = if p.eat("->") { hand::result_types(p)? } else { Vec::new() };
        if results.len() != inits.len() {
            return p.err("expects the same number of results as initial values");
        }
        let body = p.region()?;
        let dict = p.opt_dict()?;
        p.close_region(body, "scf.reduce");
        let args = names.into_iter().map(|n| p.new_arg(n, Type::Index, None)).collect();
        p.set_entry_args(body, args);
        let props = vec![segments(&[lbs.len(), ubs.len(), steps.len(), inits.len()])];
        let mut inputs: Vec<Type<'a>> = (0..lbs.len() + ubs.len() + steps.len()).map(|_| Type::Index).collect();
        inputs.extend(results.iter().cloned());
        let operands: Vec<ValueId> = lbs.into_iter().chain(ubs).chain(steps).chain(inits).collect();
        let (properties, attributes) = split(p, "scf.parallel", props, dict);
        let loc = p.opt_loc()?;
        Ok(Operation { name: Str::Borrowed("scf.parallel"), operands, properties, attributes, regions: vec![body], ty: FunctionType { inputs, results }, loc, ..Operation::default() })
    }

    fn print_parallel(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
        let [body] = op.regions.as_slice() else { return None };
        let [nl, nu, ns, ni] = hand::sizes(op)?[..] else { return None };
        if nl != nu || nu != ns || nl + nu + ns + ni != op.operands.len() || op.ty.results.len() != ni {
            return None;
        }
        let args = p.entry_args(*body)?;
        if args.len() != nl {
            return None;
        }
        let (lbs, rest) = op.operands.split_at(nl);
        let (ubs, rest) = rest.split_at(nu);
        let (steps, inits) = rest.split_at(ns);
        let attrs = visible(op, &["operandSegmentSizes"]);
        Some((|| {
            p.op_name(&op.name)?;
            p.write_char(' ')?;
            write_ivs(p, &args)?;
            p.write_str(" = (")?;
            p.values(lbs, ", ")?;
            p.write_str(") to (")?;
            p.values(ubs, ", ")?;
            p.write_str(") step (")?;
            p.values(steps, ", ")?;
            p.write_char(')')?;
            if ni > 0 {
                p.write_str(" init (")?;
                p.values(inits, ", ")?;
                p.write_str(") -> ")?;
                hand::write_results(p, &op.ty.results)?;
            }
            p.write_char(' ')?;
            p.region(*body, false)?;
            p.attr_dict("", &attrs, &[])?;
            p.loc(&op.loc)
        })())
    }

    /// `scf.forall.in_parallel { .. }`
    fn parse_in_parallel<'a>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
        let body = p.region()?;
        p.ensure_block(body, "bb0");
        let dict = p.opt_dict()?;
        let (properties, attributes) = split(p, "scf.forall.in_parallel", Vec::new(), dict);
        let loc = p.opt_loc()?;
        Ok(Operation { name: Str::Borrowed("scf.forall.in_parallel"), properties, attributes, regions: vec![body], loc, ..Operation::default() })
    }

    fn print_in_parallel(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
        let [body] = op.regions.as_slice() else { return None };
        if !op.operands.is_empty() || hand::entry_has_args(p, *body) {
            return None;
        }
        let attrs = visible(op, &[]);
        Some((|| {
            p.op_name(&op.name)?;
            p.write_char(' ')?;
            p.region(*body, false)?;
            p.attr_dict("", &attrs, &[])?;
            p.loc(&op.loc)
        })())
    }
}

/// The ops of the dialect read and written by hand
pub(crate) fn hand_templates() -> alloc::vec::Vec<crate::Template> {
    by_hand::templates()
}
