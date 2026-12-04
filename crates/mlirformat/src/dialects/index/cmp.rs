use super::*;

#[mlir::op("index.cmp", custom, results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("pred" = C::DialectCases("index.cmp_predicate", Pick::OneOf(&["eq", "ne", "slt", "sle", "sgt", "sge", "ult", "ule", "ugt", "uge"]))), kinds(operands = [K::Index, K::Index], results = [K::Integer]))]
pub struct CmpOp<'a> {
    pub pred: Attribute<'a>,
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    pub ty: Type<'a>,
    pub result: Type<'a>,
}

impl CmpOp<'_> {
    #[inline]
    pub(super) fn predicate(&self) -> Option<&str> {
        let Attribute::Extended { ext, ty: None } = &self.pred else { return None };
        let Extended { name, body: Some(body), .. } = &**ext else { return None };
        (name == "index").then_some(())?;
        body.strip_prefix("<cmp_predicate ")?.strip_suffix('>')
    }
}

impl Print for CmpOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        if self.ty != Type::Index || self.result != Type::I1 {
            return Err(fmt::Error);
        }
        p.op_name(Self::spec().name)?;
        let ids = p.ids();
        write!(p, " {}({}, {})", self.predicate().ok_or(fmt::Error)?, ids.v(self.lhs), ids.v(self.rhs))?;
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

impl Parse for CmpOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let predicate = p.ident()?;
        p.expect("(")?;
        let lhs = p.value()?;
        p.expect(",")?;
        let rhs = p.value()?;
        p.expect(")")?;
        let pred = Attribute::Extended { ext: alloc::boxed::Box::new(Extended { name: Str::Borrowed("index"), body: Some(Str::Owned(format!("<cmp_predicate {predicate}>"))), params: alloc::vec::Vec::new() }), ty: None };
        let op = CmpOp { pred, lhs, rhs, ty: Type::Index, result: Type::I1, attrs: p.opt_dict()?, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
