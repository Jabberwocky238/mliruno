#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("linalg.reduce", asm_name = "reduced", custom, results(result), traits(ConditionallySpeculatable, HasRecursiveMemoryEffects, LinalgOp, SingleBlock, SingleBlockImplicitTerminator = Yield), effects(custom), ods("dimensions" = C::DenseArray { elem: Elem::Int(64), order: Some(Order::Increasing), min: None }))]
pub struct Reduce<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub dimensions: Attribute<'a>,
    pub combiner: RegionId,
    pub operands_ty: Vec<Type<'a>>,
    pub result: Vec<Type<'a>>,
}

impl Print for Reduce<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let half = self.operands.len() / 2;
        p.op_name(Self::spec().name)?;
        let short = Dst::short(p, self.combiner, true, true);
        if let Some(payload) = &short {
            Dst::print_short(p, payload)?;
        }
        let (ins, outs) = self.operands.split_at(half);
        let (ins_ty, outs_ty) = self.operands_ty.split_at(half);
        operands(p, "ins", ins, ins_ty)?;
        operands(p, "outs", outs, outs_ty)?;
        Dst::print_dense(p, "dimensions", &self.dimensions)?;
        p.attr_dict("", &self.attrs, &[])?;
        if short.is_none() {
            Dst::print_long(p, self.combiner)?;
        }
        p.loc(&self.loc)
    }
}

impl Parse for Reduce<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let short = Dst::parse_short(p)?;
        let (Some((mut operands, mut operands_ty)), Some((inits, inits_ty))) = (p.eat_kw("ins").then(|| Generic::operands(p)).transpose()?, p.eat_kw("outs").then(|| Generic::operands(p)).transpose()?) else {
            return p.err("linalg.reduce: ins(..) outs(..)");
        };
        let dimensions = Dst::parse_dense(p, "dimensions")?;
        let attrs = p.opt_dict()?;
        let result = Dst::results(&inits_ty);
        operands.extend(inits);
        operands_ty.extend(inits_ty);
        let combiner = match short {
            Some((name, given)) => RegionBuilder::new(p, &[], &[], &operands_ty).payload(&name, given, true, true),
            None => Dst::parse_long(p)?,
        };
        let op = Reduce { operands, dimensions, combiner, operands_ty, result, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
