#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[doc = "`linalg.copy`（OpDSL）。"]
#[mlir::op("linalg.copy", custom, results(result_tensors), ods("cast" = C::DialectCases("linalg.type_fn", Pick::OneOf(&["cast_signed", "cast_unsigned"]))))]
pub struct Copy<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[slot(outputs_ty)]
    pub outputs: Vec<ValueId>,
    #[attr(name = "cast")]
    pub cast: Option<Attribute<'a>>,
    pub region: RegionId,
    pub inputs_ty: Vec<Type<'a>>,
    pub outputs_ty: Vec<Type<'a>>,
    pub result_tensors: Vec<Type<'a>>,
}

impl Print for Copy<'_> {
    #[inline]
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        Named::print(p, &[("cast", self.cast.as_ref())], &self.attrs,
                (&self.inputs, &self.inputs_ty),
                (&self.outputs, &self.outputs_ty), &self.result_tensors,
                &[])?;
        p.loc(&self.loc)
    }
}

impl Parse for Copy<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        #[allow(unused_mut, reason = "没有固有属性的 op 不从字典里拿")]
        let mut n = Named::parse(p)?;
        let all = n.attrs.clone();
        let cast = n.take("cast");
        let Some(region) =
            n.region(p, &all, &[("cast", "cast_signed")],
                &[Scalar::Cast(Cast::Attr("cast"), Ty::Arg(1),
                                &Scalar::Arg(0))]) else {
                return p.err("linalg.copy: the region builder cannot build a body for these types");
            };
        let op =
            Copy {
                inputs: n.inputs,
                outputs: n.outputs,
                cast,
                region,
                inputs_ty: n.inputs_ty,
                outputs_ty: n.outputs_ty,
                result_tensors: n.results,
                attrs: n.attrs,
                loc: p.opt_loc()?,
            };
        Self::owned(op, p)
    }
}
