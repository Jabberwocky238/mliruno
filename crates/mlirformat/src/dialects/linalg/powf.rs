#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[doc = "`linalg.powf`（OpDSL）。"]
#[mlir::op("linalg.powf", custom, results(result_tensors))]
pub struct Powf<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[slot(outputs_ty)]
    pub outputs: Vec<ValueId>,
    pub region: RegionId,
    pub inputs_ty: Vec<Type<'a>>,
    pub outputs_ty: Vec<Type<'a>>,
    pub result_tensors: Vec<Type<'a>>,
}

impl Print for Powf<'_> {
    #[inline]
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        Named::print(p, &[], &self.attrs, (&self.inputs, &self.inputs_ty),
                (&self.outputs, &self.outputs_ty), &self.result_tensors,
                &[])?;
        p.loc(&self.loc)
    }
}

impl Parse for Powf<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        #[allow(unused_mut, reason = "没有固有属性的 op 不从字典里拿")]
        let mut n = Named::parse(p)?;
        let all = n.attrs.clone();
        let Some(region) =
            n.region(p, &all, &[],
                &[Scalar::Binary("powf", &Scalar::Arg(0),
                                &Scalar::Arg(1))]) else {
                return p.err("linalg.powf: the region builder cannot build a body for these types");
            };
        let op =
            Powf {
                inputs: n.inputs,
                outputs: n.outputs,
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
