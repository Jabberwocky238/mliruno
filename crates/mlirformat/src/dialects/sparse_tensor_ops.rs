//! The sparse_tensor ops of a custom form of MLIR's C++ (`SparseTensorDialect.cpp`)

use crate::common::{Attribute, Op, Parse, Print, Str, Type};
use crate::mlir;
use crate::parser::{Parser, R};
use crate::printer::{Printer, Sep};
use crate::{RegionId, ValueId};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt::{self, Write};

/// The levels an iteration space type `!sparse_tensor.iter_space<#e, lvls = 0 to 2>` spans
fn space_dim(t: &Type<'_>) -> Option<usize> {
    let text = t.to_string();
    let lvls = text.split("lvls = ").nth(1)?;
    let lvls = lvls.trim_end_matches('>').trim();
    match lvls.split_once(" to ") {
        Some((lo, hi)) => hi.trim().parse::<usize>().ok()?.checked_sub(lo.trim().parse().ok()?),
        None => lvls.parse::<usize>().ok().map(|_| 1),
    }
}

/// The iterator type of an iteration space type
fn iterator_ty<'a>(p: &Parser<'a, '_>, space: &Type<'_>) -> R<Type<'a>> {
    let text = space.to_string().replacen("!sparse_tensor.iter_space<", "!sparse_tensor.iterator<", 1);
    match Type::try_from(text.as_str()) {
        Ok(t) => Ok(t.owned()),
        Err(e) => p.err(e.msg),
    }
}

/// `sparse_tensor.iterate %it in %space at(%c0, _) iter_args(%a = %init) : space_ty -> t { .. }`:
/// the entry block's arguments the iteration arguments, the coordinates used and the iterator, as
/// written before the region; the terminator written where there are iteration arguments
#[mlir::op("sparse_tensor.iterate", custom, results(results), traits(ConditionallySpeculatable, HasRecursiveMemoryEffects, RecursivelySpeculatableImplTrait, SingleBlock, SingleBlockImplicitTerminator = crate::dialects::sparse_tensor::YieldOp))]
pub struct IterateOp<'a> {
    #[slot(iter_space_ty, name = "iterSpace")]
    pub iter_space: ValueId,
    #[slot(init_args_ty, name = "initArgs")]
    pub init_args: Vec<ValueId>,
    #[attr(name = "crdUsedLvls")]
    pub crd_used_lvls: Attribute<'a>,
    pub region: RegionId,
    #[dtype(strip = "sparse_tensor.iter_space")]
    pub iter_space_ty: Type<'a>,
    pub init_args_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

impl Print for IterateOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let used = self.crd_used_lvls.int().ok().and_then(|v| u64::try_from(v).ok());
        let args = p.entry_args(self.region);
        let (Some(used), Some(args), Some(dim)) = (used, args, space_dim(&self.iter_space_ty)) else { return self.print_generic(p) };
        let crds = used.count_ones() as usize;
        let n = self.init_args.len();
        if args.len() != n + crds + 1 || self.results.len() != n {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(args[n + crds].value)?;
        p.write_str(" in ")?;
        p.value(self.iter_space)?;
        if used != 0 {
            p.write_str(" at(")?;
            let mut next = n;
            for i in 0..dim {
                if i > 0 {
                    p.write_str(", ")?;
                }
                if used & (1 << i) != 0 {
                    p.value(args[next].value)?;
                    next += 1;
                } else {
                    p.write_char('_')?;
                }
            }
            p.write_char(')')?;
        }
        if n > 0 {
            p.write_str(" iter_args(")?;
            for (i, (a, v)) in args[..n].iter().zip(&self.init_args).enumerate() {
                if i > 0 {
                    p.write_str(", ")?;
                }
                p.value(a.value)?;
                p.write_str(" = ")?;
                p.value(*v)?;
            }
            p.write_char(')')?;
        }
        write!(p, " : {} ", self.iter_space_ty)?;
        match self.init_args_ty.as_slice() {
            [] => {}
            [t] if !matches!(t, Type::Function(_)) => write!(p, "-> {t}")?,
            ts => write!(p, "-> ({})", Sep(ts, ", "))?,
        }
        p.write_char(' ')?;
        if n > 0 { p.region(self.region, false)? } else { p.region_body(self.region, "sparse_tensor.yield")? }
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

impl Parse for IterateOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let iterator = String::from(p.sigil('%')?);
        p.expect_lit("in")?;
        let iter_space = p.value()?;
        let (mut used, mut crds) = (0u64, Vec::new());
        if p.eat_kw("at") {
            p.expect("(")?;
            let mut i = 0;
            let items = p.list(")", |p| {
                p.ws();
                let item = if p.eat_kw("_") { None } else { Some(String::from(p.sigil('%')?)) };
                Ok(item)
            })?;
            for item in items {
                if let Some(name) = item {
                    used |= 1 << i;
                    crds.push(name);
                }
                i += 1;
            }
        }
        let (names, init_args) = if p.eat_kw("iter_args") { p.bindings()? } else { (Vec::new(), Vec::new()) };
        p.expect(":")?;
        let iter_space_ty = p.ty()?;
        let init_args_ty = if init_args.is_empty() {
            Vec::new()
        } else {
            p.expect("->")?;
            p.results_ty()?
        };
        if init_args_ty.len() != init_args.len() {
            return p.err("a type for each iteration argument");
        }
        let region = p.region()?;
        p.close_region(region, "sparse_tensor.yield");
        let it_ty = iterator_ty(p, &iter_space_ty)?;
        let mut args = Vec::new();
        for (name, t) in names.into_iter().zip(&init_args_ty) {
            args.push(p.new_arg(name, t.clone(), None));
        }
        for name in crds {
            args.push(p.new_arg(name, Type::Index, None));
        }
        args.push(p.new_arg(iterator, it_ty, None));
        p.set_entry_args(region, args);
        let attrs = p.opt_dict()?;
        let crd_used_lvls = Attribute::Int { lit: Str::Owned(format!("{used}")), ty: Some(Type::int(64)) };
        let results = init_args_ty.clone();
        let op = IterateOp { iter_space, init_args, crd_used_lvls, region, iter_space_ty, init_args_ty, results, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

/// `_` or `%x` for each of `size` places, `, ` between: the bits of `set` the arguments `args` in
/// turn
fn print_defined(p: &mut Printer<'_, '_>, size: usize, args: &[ValueId], set: u64) -> fmt::Result {
    if set == 0 {
        return Ok(());
    }
    let mut next = args.iter();
    for i in 0..size {
        if i > 0 {
            p.write_str(", ")?;
        }
        match next.clone().next() {
            Some(a) if set & (1 << i) != 0 => {
                next.next();
                p.value(*a)?;
            }
            _ => p.write_char('_')?,
        }
    }
    Ok(())
}

/// `_` or `%x` items, `, ` between, up to `close` when it is given: the set of those named and
/// their names
fn parse_defined(p: &mut Parser<'_, '_>, close: Option<&str>) -> R<(u64, Vec<String>)> {
    let (mut set, mut names) = (0u64, Vec::new());
    if let Some(c) = close
        && p.eat(c)
    {
        return Ok((set, names));
    }
    p.ws();
    if close.is_none() && p.at(b'{') {
        return Ok((set, names));
    }
    let mut i = 0;
    loop {
        p.ws();
        if !p.eat_kw("_") {
            names.push(String::from(p.sigil('%')?));
            set |= 1 << i;
        }
        i += 1;
        if !p.eat(",") {
            break;
        }
    }
    if let Some(c) = close {
        p.expect(c)?;
    }
    Ok((set, names))
}

/// `sparse_tensor.coiterate (%s0, %s1) at(%c, _) iter_args(%a = %init) : (t0, t1) -> t` then a
/// `case %it0, _ { .. }` for each region: each region's arguments the iteration arguments, the
/// coordinates and the iterators of its case, those of the first region written; the terminators
/// written where there are iteration arguments; no attribute dictionary
#[mlir::op("sparse_tensor.coiterate", custom, results(results), traits(AttrSizedOperandSegments, HasRecursiveMemoryEffects, SingleBlock, SingleBlockImplicitTerminator = crate::dialects::sparse_tensor::YieldOp))]
pub struct CoIterateOp<'a> {
    #[slot(iter_spaces_ty, name = "iterSpaces")]
    pub iter_spaces: Vec<ValueId>,
    #[slot(init_args_ty, name = "initArgs")]
    pub init_args: Vec<ValueId>,
    #[attr(name = "crdUsedLvls")]
    pub crd_used_lvls: Attribute<'a>,
    pub cases: Attribute<'a>,
    #[region(name = "caseRegions")]
    pub case_regions: Vec<RegionId>,
    pub iter_spaces_ty: Vec<Type<'a>>,
    pub init_args_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

impl Print for CoIterateOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let bits = |a: &Attribute<'_>| a.int().ok().and_then(|v| u64::try_from(v).ok());
        let used = bits(&self.crd_used_lvls);
        let cases: Option<Vec<u64>> = match &self.cases {
            Attribute::Array(xs) => xs.iter().map(bits).collect(),
            _ => None,
        };
        let dim = self.iter_spaces_ty.first().and_then(space_dim);
        let (Some(used), Some(cases), Some(dim)) = (used, cases, dim) else { return self.print_generic(p) };
        let (n, crds) = (self.init_args.len(), used.count_ones() as usize);
        let args: Option<Vec<Vec<ValueId>>> = self.case_regions.iter().map(|r| p.entry_args(*r).map(|a| a.iter().map(|a| a.value).collect())).collect();
        let Some(args) = args else { return self.print_generic(p) };
        let fits = cases.len() == args.len() && args.iter().zip(&cases).all(|(a, c)| a.len() == n + crds + c.count_ones() as usize);
        if !fits || args.is_empty() || !self.attrs.is_empty() || self.results.len() != n {
            return self.print_generic(p);
        }
        let first = &args[0];
        p.op_name(Self::spec().name)?;
        p.write_str(" (")?;
        p.values(&self.iter_spaces, ", ")?;
        p.write_char(')')?;
        if used != 0 {
            p.write_str(" at(")?;
            print_defined(p, dim, &first[n..n + crds], used)?;
            p.write_char(')')?;
        }
        if n > 0 {
            p.write_str(" iter_args(")?;
            for (i, (a, v)) in first[..n].iter().zip(&self.init_args).enumerate() {
                if i > 0 {
                    p.write_str(", ")?;
                }
                p.value(*a)?;
                p.write_str(" = ")?;
                p.value(*v)?;
            }
            p.write_char(')')?;
        }
        write!(p, " : ({})", Sep(&self.iter_spaces_ty, ", "))?;
        match self.init_args_ty.as_slice() {
            [] => {}
            [t] if !matches!(t, Type::Function(_)) => write!(p, " -> {t}")?,
            ts => write!(p, " -> ({})", Sep(ts, ", "))?,
        }
        for ((r, a), c) in self.case_regions.iter().zip(&args).zip(&cases) {
            p.nl()?;
            p.write_str("case ")?;
            print_defined(p, self.iter_spaces.len(), &a[n + crds..], *c)?;
            p.write_char(' ')?;
            p.region_shadowing(*r, &first[..n + crds], (n == 0).then_some("sparse_tensor.yield"))?;
        }
        p.loc(&self.loc)
    }
}

impl Parse for CoIterateOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        p.expect("(")?;
        let iter_spaces = p.list(")", Parser::value)?;
        let (used, crds) = if p.eat_kw("at") {
            p.expect("(")?;
            parse_defined(p, Some(")"))?
        } else {
            (0, Vec::new())
        };
        let (names, init_args) = if p.eat_kw("iter_args") { p.bindings()? } else { (Vec::new(), Vec::new()) };
        p.expect(":")?;
        p.expect("(")?;
        let iter_spaces_ty = p.list(")", Parser::ty)?;
        if iter_spaces_ty.len() != iter_spaces.len() {
            return p.err("mismatch in number of iteration space operands and iteration space types");
        }
        let results = if init_args.is_empty() {
            Vec::new()
        } else {
            p.expect("->")?;
            p.arrow_types()?
        };
        if results.len() != init_args.len() {
            return p.err("mismatch in number of iteration arguments and return values");
        }
        let (mut cases, mut case_regions) = (Vec::new(), Vec::new());
        while p.eat_kw("case") {
            let (set, its) = parse_defined(p, None)?;
            if its.len() > iter_spaces.len() || set >> iter_spaces.len() != 0 {
                return p.err("parsed more value than expected.");
            }
            let region = p.region()?;
            p.close_region(region, "sparse_tensor.yield");
            let mut args = Vec::new();
            for (name, t) in names.iter().zip(&results) {
                args.push(p.new_arg(name.clone(), t.clone(), None));
            }
            for name in &crds {
                args.push(p.new_arg(name.clone(), Type::Index, None));
            }
            let mut defined = (0..iter_spaces.len()).filter(|i| set & (1 << i) != 0);
            for name in its {
                let Some(i) = defined.next() else { break };
                let t = iterator_ty(p, &iter_spaces_ty[i])?;
                args.push(p.new_arg(name, t, None));
            }
            p.set_entry_args(region, args);
            // (an i64 in an array, written untyped)
            cases.push(Attribute::Int { lit: Str::Owned(format!("{set}")), ty: None });
            case_regions.push(region);
        }
        let attrs = p.opt_dict()?;
        let crd_used_lvls = Attribute::Int { lit: Str::Owned(format!("{used}")), ty: Some(Type::int(64)) };
        let op = CoIterateOp { iter_spaces, init_args, crd_used_lvls, cases: Attribute::Array(cases), case_regions, iter_spaces_ty, init_args_ty: results.clone(), results, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
