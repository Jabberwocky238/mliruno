#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("scf.for", custom, results(results), traits(AutomaticAllocationScope, ConditionallySpeculatable, HasRecursiveMemoryEffects, SingleBlock, SingleBlockImplicitTerminator = crate::dialects::scf::YieldOp), ods("unsignedCmp" = C::Unit))]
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
