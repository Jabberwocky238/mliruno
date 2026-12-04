#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.expression %a, %b noinline : (t, u) -> r { .. }` (EmitC.cpp): when the operands are
/// distinct, the region's arguments take their names and its entry block is written without them
#[mlir::op("emitc.expression", custom, results(result), traits(HasOnlyGraphRegion, IsIsolatedFromAbove, SingleBlock, SingleBlockImplicitTerminator = crate::dialects::emitc::YieldOp), ods("do_not_inline" = C::Unit))]
pub struct ExpressionOp<'a> {
    #[slot(defs_ty)]
    pub defs: alloc::vec::Vec<crate::ValueId>,
    pub do_not_inline: bool,
    pub region: crate::RegionId,
    pub defs_ty: alloc::vec::Vec<crate::Type<'a>>,
    pub result: crate::Type<'a>,
}

impl Print for ExpressionOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        if !self.defs.is_empty() {
            p.write_char(' ')?;
            p.values(&self.defs, ", ")?;
        }
        if self.do_not_inline {
            p.write_str(" noinline")?;
        }
        let ty = crate::common::FunctionType { inputs: self.defs_ty.clone(), results: alloc::vec![self.result.clone()] };
        write!(p, " : {ty} ")?;
        let distinct = self.defs.iter().enumerate().all(|(i, v)| !self.defs[..i].contains(v));
        if distinct { p.region_shadowing(self.region, &self.defs, None) } else { p.region(self.region, true) }?;
        p.loc(&self.loc)
    }
}

impl Parse for ExpressionOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let (mut names, mut defs) = (alloc::vec::Vec::new(), alloc::vec::Vec::new());
        p.ws();
        while p.at(b'%') {
            let at = p.pos();
            defs.push(p.value()?);
            names.push(p.since(at));
            if !p.eat(",") {
                break;
            }
        }
        let do_not_inline = p.eat_kw("noinline");
        p.expect(":")?;
        let ty = p.fn_ty()?;
        if ty.inputs.len() != defs.len() {
            return p.err(alloc::format!("{} operands present, but expected {}", defs.len(), ty.inputs.len()));
        }
        let Ok([result]) = <[crate::Type<'_>; 1]>::try_from(ty.results) else { return p.err("expected single return type") };
        let distinct = names.iter().enumerate().all(|(i, n)| !names[..i].contains(n));
        let region = p.region()?;
        if distinct {
            if p.has_entry_args(region) {
                return p.err("entry block arguments were already defined");
            }
            let args = names.iter().zip(&ty.inputs).map(|(n, t)| p.new_arg(&n[1..], t.clone(), None)).collect();
            p.set_entry(region, args);
            p.shadow_region(region);
        } else if !p.has_entry_args(region) {
            return p.err("with recurring operands expected block arguments");
        }
        let op = ExpressionOp { defs, do_not_inline, region, defs_ty: ty.inputs, result, attrs: alloc::vec::Vec::new(), loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
