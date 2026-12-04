#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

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
