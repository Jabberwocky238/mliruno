#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[doc = "`linalg.batch_reduce_matmul`。"]
#[mlir::op("linalg.batch_reduce_matmul", custom, results(result_tensors), traits(AttrSizedOperandSegments, ConditionallySpeculatable, HasRecursiveMemoryEffects, LinalgOp, SingleBlock, SingleBlockImplicitTerminator = Yield), effects(custom), ods("cast" = C::DialectCases("linalg.type_fn", Pick::OneOf(&["cast_signed", "cast_unsigned"]))))]
pub struct BatchReduceMatmul<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[slot(outputs_ty)]
    pub outputs: Vec<ValueId>,
    pub indexing_maps: Option<Attribute<'a>>,
    pub cast: Option<Attribute<'a>>,
    pub region: RegionId,
    pub inputs_ty: Vec<Type<'a>>,
    pub outputs_ty: Vec<Type<'a>>,
    pub result_tensors: Vec<Type<'a>>,
}

impl Print for BatchReduceMatmul<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let Some(maps) =
            &self.indexing_maps else { return self.print_generic(p) };
        let shown =
            Maps::Keyword == Maps::Always ||
                !Contraction::is_default(p, maps,
                        &["(d0, d1, d2, d3) -> (d0, d1, d3)",
                                    "(d0, d1, d2, d3) -> (d0, d3, d2)",
                                    "(d0, d1, d2, d3) -> (d1, d2)"]);
        p.op_name(Self::spec().name)?;
        if shown { write!(p, " indexing_maps = {maps}")?; }
        Named::print(p, &[("cast", self.cast.as_ref())], &self.attrs,
                (&self.inputs, &self.inputs_ty),
                (&self.outputs, &self.outputs_ty), &self.result_tensors,
                &["indexing_maps"])?;
        p.loc(&self.loc)
    }
}

impl Parse for BatchReduceMatmul<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let given =
            if p.eat_kw("indexing_maps") {
                p.expect("=")?;
                Some(p.attr()?)
            } else { None };
        let Some(indexing_maps) =
            given.or_else(||
                    Contraction::defaults(&["(d0, d1, d2, d3) -> (d0, d1, d3)",
                                    "(d0, d1, d2, d3) -> (d0, d3, d2)",
                                    "(d0, d1, d2, d3) -> (d1, d2)"])) else {
                return p.err("linalg.batch_reduce_matmul: expected \'indexing_maps\' attribute");
            };
        let mut n = Named::parse(p)?;
        let all = n.attrs.clone();
        let cast = n.take("cast");
        let Some(region) =
            n.region(p, &all, &[("cast", "cast_signed")],
                &Contraction::body(false)) else {
                return p.err("linalg.batch_reduce_matmul: the region builder cannot build a body for these types");
            };
        let op =
            BatchReduceMatmul {
                inputs: n.inputs,
                outputs: n.outputs,
                indexing_maps: Some(indexing_maps),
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
