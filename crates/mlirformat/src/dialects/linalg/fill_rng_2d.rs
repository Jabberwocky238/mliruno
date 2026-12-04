#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[doc = "`linalg.fill_rng_2d`（OpDSL）。"]
#[mlir::op("linalg.fill_rng_2d", custom, results(result_tensors))]
pub struct FillRng2d<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[slot(outputs_ty)]
    pub outputs: Vec<ValueId>,
    pub region: RegionId,
    pub inputs_ty: Vec<Type<'a>>,
    pub outputs_ty: Vec<Type<'a>>,
    pub result_tensors: Vec<Type<'a>>,
}

impl Print for FillRng2d<'_> {
    #[inline]
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        Named::print(p, &[], &self.attrs, (&self.inputs, &self.inputs_ty),
                (&self.outputs, &self.outputs_ty), &self.result_tensors,
                &[])?;
        p.loc(&self.loc)
    }
}

impl Parse for FillRng2d<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        #[allow(unused_mut, reason = "没有固有属性的 op 不从字典里拿")]
        let mut n = Named::parse(p)?;
        let all = n.attrs.clone();
        let Some(region) =
            n.region(p, &all, &[],
                &[Scalar::Cast(Cast::Signed, Ty::Arg(3),
                                &Scalar::Binary("add",
                                        &Scalar::Binary("mul",
                                                &Scalar::Binary("add",
                                                        &Scalar::Cast(Cast::Signed, Ty::Named("f64"),
                                                                &Scalar::Const("2147483647 : i64")),
                                                        &Scalar::Cast(Cast::Signed, Ty::Named("f64"),
                                                                &Scalar::Binary("add",
                                                                        &Scalar::Binary("mul",
                                                                                &Scalar::Binary("add",
                                                                                        &Scalar::Cast(Cast::Signed, Ty::Named("i32"),
                                                                                                &Scalar::Index(1)),
                                                                                        &Scalar::Binary("add",
                                                                                                &Scalar::Binary("mul",
                                                                                                        &Scalar::Binary("add",
                                                                                                                &Scalar::Cast(Cast::Signed, Ty::Named("i32"),
                                                                                                                        &Scalar::Index(0)), &Scalar::Arg(2)),
                                                                                                        &Scalar::Cast(Cast::Signed, Ty::Named("i32"),
                                                                                                                &Scalar::Const("1103515245 : i64"))),
                                                                                                &Scalar::Cast(Cast::Signed, Ty::Named("i32"),
                                                                                                        &Scalar::Const("12345 : i64")))),
                                                                                &Scalar::Cast(Cast::Signed, Ty::Named("i32"),
                                                                                        &Scalar::Const("1103515245 : i64"))),
                                                                        &Scalar::Cast(Cast::Signed, Ty::Named("i32"),
                                                                                &Scalar::Const("12345 : i64"))))),
                                                &Scalar::Binary("mul",
                                                        &Scalar::Binary("sub", &Scalar::Arg(1), &Scalar::Arg(0)),
                                                        &Scalar::Cast(Cast::Signed, Ty::Named("f64"),
                                                                &Scalar::Const("2.3283063999999999E-10 : f64")))),
                                        &Scalar::Arg(0)))]) else {
                return p.err("linalg.fill_rng_2d: the region builder cannot build a body for these types");
            };
        let op =
            FillRng2d {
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
