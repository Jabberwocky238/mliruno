#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.for %i = %lb to %ub step %s  : t { .. } {attrs}` (EmitC.cpp): the induction variable
/// written before the region, `: t` when it is no `index`, the `emitc.yield` left out
#[mlir::op("emitc.for", default_dialect = "emitc", custom, traits(HasRecursiveMemoryEffects, SingleBlock, SingleBlockImplicitTerminator = crate::dialects::emitc::YieldOp), matches("all of {lowerBound, upperBound, step} have same type" = Same(What::Type, &["lowerBound", "upperBound", "step"])))]
pub struct ForOp<'a> {
    #[slot(lower_bound_ty, name = "lowerBound")]
    pub lower_bound: crate::ValueId,
    #[slot(lower_bound_ty, name = "upperBound")]
    pub upper_bound: crate::ValueId,
    #[slot(lower_bound_ty)]
    pub step: crate::ValueId,
    pub region: crate::RegionId,
    pub lower_bound_ty: crate::Type<'a>,
}

impl Print for ForOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let Some([iv]) = p.entry_args(self.region).and_then(|a| <[_; 1]>::try_from(a).ok()) else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(iv.value)?;
        p.write_str(" = ")?;
        p.value(self.lower_bound)?;
        p.write_str(" to ")?;
        p.value(self.upper_bound)?;
        p.write_str(" step ")?;
        p.value(self.step)?;
        p.write_char(' ')?;
        if iv.ty != crate::Type::Index {
            write!(p, " : {} ", iv.ty)?;
        }
        p.region_body(self.region, "emitc.yield")?;
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

impl Parse for ForOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let iv = p.sigil('%')?;
        p.expect("=")?;
        let lower_bound = p.value()?;
        p.expect_lit("to")?;
        let upper_bound = p.value()?;
        p.expect_lit("step")?;
        let step = p.value()?;
        let ty = if p.eat(":") { p.ty()? } else { crate::Type::Index };
        let region = p.region()?;
        if p.has_entry_args(region) {
            return p.err("entry block arguments were already defined");
        }
        p.close_region(region, "emitc.yield");
        let arg = p.new_arg(iv, ty.clone(), None);
        p.set_entry_args(region, alloc::vec![arg]);
        let attrs = p.opt_dict()?;
        let op = ForOp { lower_bound, upper_bound, step, region, lower_bound_ty: ty, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept for_upstream {
            input: r#"func.func @test_for(%arg0 : index, %arg1 : index, %arg2 : index) {
  emitc.for %i0 = %arg0 to %arg1 step %arg2 {
    %0 = emitc.call_opaque "func_const"(%i0) : (index) -> i32
  }
  return
}
"#,
            custom: r#"module {
  func.func @test_for(%arg0: index, %arg1: index, %arg2: index) {
    emitc.for %arg3 = %arg0 to %arg1 step %arg2 {
      %0 = call_opaque "func_const"(%arg3)  : (index) -> i32
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "test_for"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index):
    "emitc.for"(%arg0, %arg1, %arg2) ({
    ^bb0(%arg3: index):
      %0 = "emitc.call_opaque"(%arg3) <{callee = "func_const"}> : (index) -> i32
      "emitc.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
