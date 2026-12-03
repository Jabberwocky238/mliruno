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

#[mlir::op("scf.for", custom, results(results))]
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
        p.op_name(Self::NAME)?;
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
        p.attr_dict("", &self.attrs, &[])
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

#[mlir::op("scf.if", custom, results(results))]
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
        p.op_name(Self::NAME)?;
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
        p.attr_dict("", &self.attrs, &[])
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

#[mlir::op("scf.while", custom, results(results))]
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
        p.op_name(Self::NAME)?;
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
        p.attr_dict("attributes ", &self.attrs, &[])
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

#[mlir::op("scf.index_switch", custom, results(results))]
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
        p.op_name(Self::NAME)?;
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
        p.region_body(self.default_region, "scf.yield")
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

#[mlir::op("scf.execute_region", custom, results(result))]
pub struct ExecuteRegion<'a> {
    pub no_inline: bool,
    pub region: RegionId,
    pub result: Vec<Type<'a>>,
}

impl Print for ExecuteRegion<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::NAME)?;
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
        p.attr_dict("", &self.attrs, &[])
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
