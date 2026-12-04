#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("linalg.map", asm_name = "mapped", custom, results(result), traits(ConditionallySpeculatable, HasRecursiveMemoryEffects, LinalgOp, SingleBlock, SingleBlockImplicitTerminator = Yield), effects(custom))]
pub struct Map<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[slot(init_ty)]
    pub init: ValueId,
    pub mapper: RegionId,
    pub inputs_ty: Vec<Type<'a>>,
    pub init_ty: Type<'a>,
    pub result: Vec<Type<'a>>,
}

impl Print for Map<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        let short = Dst::short(p, self.mapper, false, false);
        if let Some(payload) = &short {
            Dst::print_short(p, payload)?;
        }
        if !self.inputs.is_empty() {
            operands(p, "ins", &self.inputs, &self.inputs_ty)?;
        }
        operands(p, "outs", &[self.init], core::slice::from_ref(&self.init_ty))?;
        p.attr_dict("", &self.attrs, &[])?;
        if short.is_none() {
            Dst::print_long(p, self.mapper)?;
        }
        p.loc(&self.loc)
    }
}

impl Parse for Map<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let short = Dst::parse_short(p)?;
        let (inputs, inputs_ty) = if p.eat_kw("ins") { Generic::operands(p)? } else { (Vec::new(), Vec::new()) };
        let Some((outs, outs_ty)) = p.eat_kw("outs").then(|| Generic::operands(p)).transpose()? else { return p.err("linalg.map: outs(..)") };
        let ([init], [init_ty]) = (&outs[..], &outs_ty[..]) else { return p.err("linalg.map: one init") };
        let attrs = p.opt_dict()?;
        let mapper = match short {
            Some((name, given)) => {
                let types: Vec<Type<'_>> = inputs_ty.iter().chain([init_ty]).cloned().collect();
                RegionBuilder::new(p, &[], &[], &types).payload(&name, given, false, false)
            }
            None => Dst::parse_long(p)?,
        };
        let op = Map { inputs, init: init.clone(), mapper, inputs_ty, init_ty: init_ty.clone(), result: Dst::results(&outs_ty), attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
