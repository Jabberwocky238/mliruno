#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from vector_ops.rs ----

#[mlir::op("vector.shuffle", custom, results(vector), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("mask" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }), kinds(operands = [K::Vector, K::Vector], results = [K::Vector]))]
pub struct Shuffle<'a> {
    #[slot(v1_ty)]
    pub v1: ValueId,
    #[slot(v2_ty)]
    pub v2: ValueId,
    #[attr(dense = "i64")]
    pub mask: Attribute<'a>,
    pub v1_ty: Type<'a>,
    pub v2_ty: Type<'a>,
    pub vector: Type<'a>,
}

impl Shuffle<'_> {
    pub(super) const MASK_BITS: u32 = 64;

    pub(super) fn inferred<'a>(v1: &Type<'a>, mask: usize) -> Option<Type<'a>> {
        let Type::Shaped(s) = v1 else { return None };
        if s.kind != ShapedKind::Vector {
            return None;
        }
        let mut shape = Vec::from([Dim::Static(mask.max(1) as i64)]);
        shape.extend(s.shape.iter().flatten().skip(1).cloned());
        Some(Type::Shaped(Box::new(crate::common::Shaped { kind: ShapedKind::Vector, shape: Some(shape), elem: s.elem.clone(), extras: Vec::new() })))
    }
}

impl Print for Shuffle<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let Attribute::DenseArray { values, .. } = &self.mask else { return self.print_generic(p) };
        if Self::inferred(&self.v1_ty, values.len()).as_ref() != Some(&self.vector) {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        let ids = p.ids();
        write!(p, " {}, {} [{}]", ids.v(self.v1), ids.v(self.v2), Sep(values, ", "))?;
        p.attr_dict("", &self.attrs, &[])?;
        write!(p, " : {}, {}", self.v1_ty, self.v2_ty)?;
        p.loc(&self.loc)
    }
}

impl Parse for Shuffle<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let v1 = p.value()?;
        p.expect(",")?;
        let v2 = p.value()?;
        p.expect("[")?;
        let values = p.list("]", |p| {
            let negative = p.eat("-");
            let n: i64 = p.number()?;
            Ok(Str::Owned(format!("{}", if negative { -n } else { n })))
        })?;
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let v1_ty = p.ty()?;
        p.expect(",")?;
        let v2_ty = p.ty()?;
        let Some(vector) = Self::inferred(&v1_ty, values.len()) else { return p.err(format!("vector.shuffle of {v1_ty}: expected a vector")) };
        let mask = Attribute::DenseArray { ty: Type::int(Self::MASK_BITS), values: values.into() };
        let op = Shuffle { v1, v2, mask, v1_ty, v2_ty, vector, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
