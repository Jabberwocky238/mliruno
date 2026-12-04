#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[doc = "`linalg.quantized_batch_matmul`（OpDSL）。"]
#[mlir::op("linalg.quantized_batch_matmul", custom, results(result_tensors))]
pub struct QuantizedBatchMatmul<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[slot(outputs_ty)]
    pub outputs: Vec<ValueId>,
    pub region: RegionId,
    pub inputs_ty: Vec<Type<'a>>,
    pub outputs_ty: Vec<Type<'a>>,
    pub result_tensors: Vec<Type<'a>>,
}

impl Print for QuantizedBatchMatmul<'_> {
    #[inline]
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        Named::print(p, &[], &self.attrs, (&self.inputs, &self.inputs_ty),
                (&self.outputs, &self.outputs_ty), &self.result_tensors,
                &[])?;
        p.loc(&self.loc)
    }
}

impl Parse for QuantizedBatchMatmul<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        #[allow(unused_mut, reason = "没有固有属性的 op 不从字典里拿")]
        let mut n = Named::parse(p)?;
        let all = n.attrs.clone();
        let Some(region) =
            n.region(p, &all, &[],
                &[Scalar::Binary("add", &Scalar::Arg(4),
                                &Scalar::Binary("mul",
                                        &Scalar::Binary("sub",
                                                &Scalar::Cast(Cast::Signed, Ty::Arg(4), &Scalar::Arg(0)),
                                                &Scalar::Cast(Cast::Signed, Ty::Arg(4), &Scalar::Arg(2))),
                                        &Scalar::Binary("sub",
                                                &Scalar::Cast(Cast::Signed, Ty::Arg(4), &Scalar::Arg(1)),
                                                &Scalar::Cast(Cast::Signed, Ty::Arg(4),
                                                        &Scalar::Arg(3)))))]) else {
                return p.err("linalg.quantized_batch_matmul: the region builder cannot build a body for these types");
            };
        let op =
            QuantizedBatchMatmul {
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
