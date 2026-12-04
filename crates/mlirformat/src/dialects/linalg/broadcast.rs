#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[doc = "`linalg.broadcast`。"]
#[mlir::op("linalg.broadcast", asm_name = "broadcasted", custom, results(result), traits(ConditionallySpeculatable, HasRecursiveMemoryEffects, LinalgOp, SingleBlock, SingleBlockImplicitTerminator = Yield), effects(custom), ods("dimensions" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }))]
pub struct Broadcast<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(init_ty)]
    pub init: ValueId,
    #[attr(name = "dimensions")]
    pub dimensions: Attribute<'a>,
    pub region: RegionId,
    pub input_ty: Type<'a>,
    pub init_ty: Type<'a>,
    pub result: Vec<Type<'a>>,
}

impl Print for Broadcast<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        operands(p, "ins", &[self.input],
                core::slice::from_ref(&self.input_ty))?;
        operands(p, "outs", &[self.init],
                core::slice::from_ref(&self.init_ty))?;
        Dst::print_dense(p, "dimensions", &self.dimensions)?;
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

impl Parse for Broadcast<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let (Some((ins, ins_ty)), Some((outs, outs_ty))) =
            (p.eat_kw("ins").then(|| Generic::operands(p)).transpose()?,
                p.eat_kw("outs").then(||
                                Generic::operands(p)).transpose()?) else {
                return p.err("linalg.broadcast: ins(..) outs(..)");
            };
        let ([input], [input_ty], [init], [init_ty]) =
            (&ins[..], &ins_ty[..], &outs[..],
                &outs_ty[..]) else {
                return p.err("linalg.broadcast: one input, one init");
            };
        let dimensions = Dst::parse_dense(p, "dimensions")?;
        let attrs = p.opt_dict()?;
        let region =
            RegionBuilder::new(p, &[], &[],
                    &[input_ty.clone(), init_ty.clone()]).identity();
        let op =
            Broadcast {
                input: input.clone(),
                init: init.clone(),
                dimensions,
                region,
                input_ty: input_ty.clone(),
                init_ty: init_ty.clone(),
                result: Dst::results(&outs_ty),
                attrs,
                loc: p.opt_loc()?,
            };
        Self::owned(op, p)
    }
}
