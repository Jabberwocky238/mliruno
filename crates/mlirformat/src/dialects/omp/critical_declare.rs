#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.critical.declare`: declares a named critical section.
///
/// Declares a named critical section.
///
/// The `sym_name` can be used in `omp.critical` constructs in the dialect.
///
/// `hint` is the value of hint (as specified in the hint clause). It is a
/// compile time constant. As the name suggests, this is just a hint for
/// optimization.
///
#[mlir::op(
    "omp.critical.declare",
    custom,
    ods(
        "sym_name" = C::Str,
        "hint" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    )
)]
pub struct CriticalDeclareOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    #[attr(int = "i64", default = "0", optional)]
    pub hint: Option<Attribute<'a>>,
}

impl<'a> crate::Parse<'a> for CriticalDeclareOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let (mut r, region) = super::parse_construct(p, <Self as mlircontext::Op>::SPEC.name)?;

        if let Some(g) = r.left() {
            return p.err(alloc::format!("`omp.critical.declare` has no operands `{g}`"));
        }
        let mut props = core::mem::take(&mut r.props);
        props.extend(p.opt_dict()?);
        let mut op = CriticalDeclareOp::default();
        let attrs = op.take_inherent(props);
        let loc = p.opt_loc()?;
        let parts = CriticalDeclareOpParts { __lifetime: core::marker::PhantomData };
        Ok((op, CriticalDeclareOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for CriticalDeclareOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = CriticalDeclareOp::parts(p.ssa(), op);
        let v = super::View::new(p, op, &[]);
        super::print_construct(&v, op, p, <Self as mlircontext::Op>::SPEC.name, None)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept critical_declare_accept_0 {
            input: r#"omp.critical.declare @mutex hint(contended, speculative)

func.func @critical_declare() {
  omp.critical(@mutex) {
    omp.terminator
  }
  return
}
"#,
            custom: r#"module {
  omp.critical.declare @mutex hint(contended, speculative)
  func.func @critical_declare() {
    omp.critical(@mutex) {
      omp.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.critical.declare"() <{hint = 10 : i64, sym_name = "mutex"}> : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "critical_declare"}> ({
    "omp.critical"() <{name = @mutex}> ({
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::SymbolOpInterface<'a> for CriticalDeclareOp<'a> {}
