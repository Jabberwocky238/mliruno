use crate::common::{FunctionType, Op, Parse, Print, Type};
use crate::{RegionId, ValueId};
use crate::printer::{Printer, Sep, Signature};
use crate::mlir;
use crate::parser::{Parser, R};
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::{self, Write};

/// Whether `r` has at most `max` blocks, none with arguments
fn plain(p: &Printer<'_, '_>, r: RegionId, max: usize) -> bool {
    let blocks = p.blocks_of(r);
    blocks.len() <= max && blocks.iter().all(|b| p.args_of(*b).is_empty())
}

/// Writes `%arg = %init` pairs
fn bind(p: &mut Printer<'_, '_>, args: &[crate::BlockArg<'_>], inits: &[ValueId]) -> fmt::Result {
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

#[mlir::op("scf.for", custom, results(results), traits(AutomaticAllocationScope, ConditionallySpeculatable, HasRecursiveMemoryEffects, SingleBlock, SingleBlockImplicitTerminator = crate::dialects::scf::YieldOp))]
pub struct For<'a> {
    #[slot(lower_bound_ty, name = "lowerBound")]
    pub lower_bound: ValueId,
    #[slot(lower_bound_ty, name = "upperBound")]
    pub upper_bound: ValueId,
    #[slot(lower_bound_ty)]
    pub step: ValueId,
    #[slot(results, name = "initArgs")]
    pub init_args: Vec<ValueId>,
    #[attr(name = "unsignedCmp")]
    pub unsigned_cmp: bool,
    pub region: RegionId,
    #[dtype(name = "lowerBound_ty")]
    pub lower_bound_ty: Type<'a>,
    pub results: Vec<Type<'a>>,
}

impl Print for For<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let args = p.blocks_of(self.region).first().map(|b| p.args_of(*b));
        let Some(args) = args.filter(|a| a.len() == 1 + self.init_args.len() && self.results.len() == self.init_args.len()) else {
            return self.print_generic(p);
        };
        p.op_name(Self::spec().name)?;
        if self.unsigned_cmp {
            p.write_str(" unsigned")?;
        }
        p.write_char(' ')?;
        bind(p, &args[..1], &[self.lower_bound])?;
        p.write_str(" to ")?;
        p.value(self.upper_bound)?;
        p.write_str(" step ")?;
        p.value(self.step)?;
        if !self.init_args.is_empty() {
            p.write_str(" iter_args(")?;
            bind(p, &args[1..], &self.init_args)?;
            write!(p, ") -> ({})", Sep(&self.results, ", "))?;
        }
        p.write_char(' ')?;
        if self.lower_bound_ty != Type::Index {
            write!(p, " : {} ", self.lower_bound_ty)?;
        }
        p.region_body(self.region, "scf.yield")?;
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

impl Parse for For<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let unsigned_cmp = p.eat_kw("unsigned");
        let iv = String::from(p.sigil('%')?);
        p.expect("=")?;
        let lower_bound = p.value()?;
        p.expect_lit("to")?;
        let upper_bound = p.value()?;
        p.expect_lit("step")?;
        let step = p.value()?;
        let (mut names, mut init_args) = (Vec::new(), Vec::new());
        if p.eat_kw("iter_args") {
            p.expect("(")?;
            while !p.eat(")") {
                names.push(String::from(p.sigil('%')?));
                p.expect("=")?;
                init_args.push(p.value()?);
                p.eat(",");
            }
        }
        let results = match p.eat("->") {
            true => p.results_ty()?,
            false => Vec::new(),
        };
        let lower_bound_ty = match p.eat(":") {
            true => p.ty()?,
            false => Type::Index,
        };
        let region = p.region()?;
        let attrs = p.opt_dict()?;
        p.close_region(region, "scf.yield");
        let mut args = alloc::vec![p.new_arg(iv, lower_bound_ty.clone(), None)];
        for (name, ty) in names.into_iter().zip(&results) {
            args.push(p.new_arg(name, ty.clone(), None));
        }
        p.set_entry_args(region, args);
        let op = For { lower_bound, upper_bound, step, init_args, unsigned_cmp, region, lower_bound_ty, results, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

#[mlir::op("scf.if", custom, results(results), traits(ConditionallySpeculatable, HasRecursiveMemoryEffects, NoRegionArguments, RecursivelySpeculatableImplTrait, SingleBlock, SingleBlockImplicitTerminator = crate::dialects::scf::YieldOp))]
pub struct If<'a> {
    #[slot(condition_ty)]
    pub condition: ValueId,
    #[region(name = "thenRegion")]
    pub then_region: RegionId,
    #[region(name = "elseRegion")]
    pub else_region: RegionId,
    #[dtype(is = i1)]
    pub condition_ty: Type<'a>,
    pub results: Vec<Type<'a>>,
}

impl Print for If<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        if !plain(p, self.then_region, 1) || p.region_empty(self.then_region) || !plain(p, self.else_region, 1) {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.condition)?;
        if !self.results.is_empty() {
            write!(p, " -> ({})", Sep(&self.results, ", "))?;
        }
        p.write_char(' ')?;
        p.region_body(self.then_region, "scf.yield")?;
        if !p.region_empty(self.else_region) {
            p.write_str(" else ")?;
            p.region_body(self.else_region, "scf.yield")?;
        }
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

impl Parse for If<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let condition = p.value()?;
        let results = match p.eat("->") {
            true => p.results_ty()?,
            false => Vec::new(),
        };
        let then_region = p.region()?;
        p.close_region(then_region, "scf.yield");
        let else_region = match p.eat_kw("else") {
            true => {
                let r = p.region()?;
                p.close_region(r, "scf.yield");
                r
            }
            false => p.empty_region(),
        };
        let op = If { condition, then_region, else_region, condition_ty: Type::I1, results, attrs: p.opt_dict()?, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

#[mlir::op("scf.while", custom, results(results), traits(HasRecursiveMemoryEffects, SingleBlock))]
pub struct While<'a> {
    #[slot(inits_ty)]
    pub inits: Vec<ValueId>,
    pub before: RegionId,
    pub after: RegionId,
    pub inits_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

impl Print for While<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let args = p.blocks_of(self.before).first().map(|b| p.args_of(*b));
        let Some(args) = args.filter(|a| a.len() == self.inits.len()) else {
            return self.print_generic(p);
        };
        p.op_name(Self::spec().name)?;
        if !self.inits.is_empty() {
            p.write_str(" (")?;
            bind(p, &args, &self.inits)?;
            p.write_char(')')?;
        }
        write!(p, " : {} ", Signature(&self.inits_ty, &self.results))?;
        p.region(self.before, false)?;
        p.write_str(" do ")?;
        let after_args = p.blocks_of(self.after).first().is_some_and(|b| !p.args_of(*b).is_empty());
        p.region(self.after, after_args)?;
        p.attr_dict("attributes ", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

impl Parse for While<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let (mut names, mut inits) = (Vec::new(), Vec::new());
        if p.eat("(") {
            while !p.eat(")") {
                names.push(String::from(p.sigil('%')?));
                p.expect("=")?;
                inits.push(p.value()?);
                p.eat(",");
            }
        }
        p.expect(":")?;
        let FunctionType { inputs: inits_ty, results } = p.fn_ty()?;
        if inits_ty.len() != inits.len() {
            return p.err(alloc::format!("expected as many input types as operands (expected {} got {})", inits.len(), inits_ty.len()));
        }
        let before = p.region()?;
        if !names.is_empty() {
            let args = names.into_iter().zip(&inits_ty).map(|(name, ty)| p.new_arg(name, ty.clone(), None)).collect();
            p.set_entry_args(before, args);
        }
        p.expect_lit("do")?;
        let after = p.region()?;
        let attrs = if p.eat_kw("attributes") { p.dict()? } else { Vec::new() };
        let op = While { inits, before, after, inits_ty, results, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

#[mlir::op("scf.index_switch", custom, results(results), traits(HasRecursiveMemoryEffects, SingleBlock, SingleBlockImplicitTerminator = crate::dialects::scf::YieldOp))]
pub struct IndexSwitch<'a> {
    #[slot(arg_ty)]
    pub arg: ValueId,
    #[attr(dense = "i64")]
    pub cases: crate::common::Attribute<'a>,
    #[region(name = "defaultRegion")]
    pub default_region: RegionId,
    #[region(name = "caseRegions")]
    pub case_regions: Vec<RegionId>,
    #[dtype(is = index)]
    pub arg_ty: Type<'a>,
    pub results: Vec<Type<'a>>,
}

impl Print for IndexSwitch<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let values = self.cases.dense_values().unwrap_or_default();
        let one = |r: RegionId| plain(p, r, 1) && !p.region_empty(r);
        if values.len() != self.case_regions.len() || !self.case_regions.iter().all(|r| one(*r)) || !one(self.default_region) {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.arg)?;
        p.attr_dict("", &self.attrs, &[])?;
        if !self.results.is_empty() {
            write!(p, " -> {}", Sep(&self.results, ", "))?;
        }
        p.write_char(' ')?;
        for (v, r) in values.iter().zip(&self.case_regions) {
            p.nl()?;
            write!(p, "case {v} ")?;
            p.region(*r, false)?;
        }
        p.nl()?;
        p.write_str("default ")?;
        p.region_body(self.default_region, "scf.yield")?;
        p.loc(&self.loc)
    }
}

impl Parse for IndexSwitch<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let arg = p.value()?;
        let attrs = p.opt_dict()?;
        let results = match p.eat("->") {
            true => {
                let mut tys = alloc::vec![p.ty()?];
                while p.eat(",") {
                    tys.push(p.ty()?);
                }
                tys
            }
            false => Vec::new(),
        };
        let (mut values, mut case_regions) = (Vec::new(), Vec::new());
        while p.eat_kw("case") {
            let negative = p.eat("-");
            let v: i64 = p.number()?;
            values.push(if negative { -v } else { v });
            let r = p.region()?;
            p.close_region(r, "scf.yield");
            case_regions.push(r);
        }
        p.expect_lit("default")?;
        let default_region = p.region()?;
        p.close_region(default_region, "scf.yield");
        let op = IndexSwitch { arg, cases: crate::common::Attribute::dense_i64(&values), default_region, case_regions, arg_ty: Type::Index, results, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

#[mlir::op("scf.execute_region", custom, results(result), traits(HasRecursiveMemoryEffects))]
pub struct ExecuteRegion<'a> {
    pub no_inline: bool,
    pub region: RegionId,
    pub result: Vec<Type<'a>>,
}

impl Print for ExecuteRegion<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        match self.result.as_slice() {
            [] => {}
            [one] if !matches!(one, Type::Function(_)) => write!(p, " -> {one}")?,
            many => write!(p, " -> ({})", Sep(many, ", "))?,
        }
        p.write_char(' ')?;
        if self.no_inline {
            p.write_str("no_inline ")?;
        }
        p.region(self.region, false)?;
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

impl Parse for ExecuteRegion<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let result = match p.eat("->") {
            true => p.results_ty()?,
            false => Vec::new(),
        };
        let no_inline = p.eat_kw("no_inline");
        let region = p.region()?;
        let op = ExecuteRegion { no_inline, region, result, attrs: p.opt_dict()?, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

/// The scf ops of a custom form of MLIR's C++ over their generated structs: `scf.forall` and
/// `scf.parallel`
pub mod by_hand {
    use crate::common::{Attribute, FunctionType, Operation, Str, Template, Type};
    use crate::dialects::hand::{self, by_hand, prop, segments, split, visible};
    use crate::parser::{Parser, R};
    use crate::printer::{Printer, Sep};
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
        let normalized = nl == 0 && ns == 0 && lb.iter().all(|x| *x == 0) && st.iter().all(|x| *x == 1);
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
