#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[doc = "`linalg.conv_2d_nhwc_fhwc_q`（OpDSL）。"]
#[mlir::op("linalg.conv_2d_nhwc_fhwc_q", custom, results(result_tensors), ods("strides" = C::Elements { elem: Elem::Int(64), shape: Some(&[2]) }, "dilations" = C::Elements { elem: Elem::Int(64), shape: Some(&[2]) }))]
pub struct Conv2dNhwcFhwcQ<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[slot(outputs_ty)]
    pub outputs: Vec<ValueId>,
    #[attr(name = "strides")]
    pub strides: Option<Attribute<'a>>,
    #[attr(name = "dilations")]
    pub dilations: Option<Attribute<'a>>,
    pub region: RegionId,
    pub inputs_ty: Vec<Type<'a>>,
    pub outputs_ty: Vec<Type<'a>>,
    pub result_tensors: Vec<Type<'a>>,
}

impl Print for Conv2dNhwcFhwcQ<'_> {
    #[inline]
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        Named::print(p,
                &[("strides", self.strides.as_ref()),
                            ("dilations", self.dilations.as_ref())], &self.attrs,
                (&self.inputs, &self.inputs_ty),
                (&self.outputs, &self.outputs_ty), &self.result_tensors,
                &[])?;
        p.loc(&self.loc)
    }
}

impl Parse for Conv2dNhwcFhwcQ<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        #[allow(unused_mut, reason = "没有固有属性的 op 不从字典里拿")]
        let mut n = Named::parse(p)?;
        let all = n.attrs.clone();
        let strides = n.take("strides");
        let dilations = n.take("dilations");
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
                return p.err("linalg.conv_2d_nhwc_fhwc_q: the region builder cannot build a body for these types");
            };
        let op =
            Conv2dNhwcFhwcQ {
                inputs: n.inputs,
                outputs: n.outputs,
                strides,
                dilations,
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

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept conv_2d_nhwc_fhwc_q_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.conv_2d_nhwc_fhwc", "linalg.conv_2d_nhwc_fhwc_q"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %1 = transform.structured.transpose_conv2d %0 : (!transform.any_op) -> (!transform.any_op)
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.conv_2d_nhwc_fhwc", "linalg.conv_2d_nhwc_fhwc_q"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.structured.transpose_conv2d %0 : (!transform.any_op) -> !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.conv_2d_nhwc_fhwc", "linalg.conv_2d_nhwc_fhwc_q"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.structured.transpose_conv2d"(%0) : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
