#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "llvm.fcmp",
    custom,
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameTypeOperands
    ),
    effects(),
    ods(
        "predicate" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: Some(&[
                0,
                1,
                2,
                3,
                4,
                5,
                6,
                7,
                8,
                9,
                10,
                11,
                12,
                13,
                14,
                15
            ])
        },
        "fastmathFlags" = C::Dialect("llvm.fastmath")
    ),
    types("res" = Tp::Or(&[
        Tp::Int(
            Some(1),
            Some(Sign::Signless)
        ),
        Tp::Elem(&Tp::Int(
            Some(1),
            Some(Sign::Signless)
        ))
    ])),
    matches("result type has i1 element type and same shape as operands" = With(
        "lhs",
        "res",
        Xf::I1Shape
    ))
)]
pub struct FCmpOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(lhs_ty)]
    pub rhs: ValueId,
    #[attr(int = "i64")]
    pub predicate: FCmpPredicate,
    #[attr(name = "fastmathFlags", dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'a>>,
    pub lhs_ty: Type<'a>,
    #[dtype(i1 = lhs_ty)]
    pub res: Type<'a>,
}

/// `llvm.fcmp "pred" %a, %b {..} : t`
impl<'a> crate::Parse<'a> for FCmpOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let pred = p.string()?;
        let Some(index) = FCMP.iter().position(|n| *n == pred) else { return p.err(alloc::format!("'{pred}' is an incorrect value of the 'predicate' attribute")) };
        let lhs = p.value()?;
        p.expect(",")?;
        let rhs = p.value()?;
        let mut dict = p.opt_dict()?;
        p.expect(":")?;
        let lhs_ty = p.ty()?;
        let res = match &lhs_ty {
            Type::Shaped(s) if s.kind == crate::ShapedKind::Vector => Type::Shaped(alloc::boxed::Box::new(crate::Shaped { elem: alloc::boxed::Box::new(Type::I1), ..(**s).clone() })),
            _ => Type::I1,
        };
        dict.push(crate::op::named("predicate", Attribute::i64(i64::try_from(index).unwrap_or(0))));
        if !dict.iter().any(|a| a.name == "fastmathFlags") {
            dict.push(crate::op::named("fastmathFlags", Attribute::dialect_with("llvm.fastmath", "none")));
        }
        let mut op = FCmpOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        let parts = FCmpOpParts { lhs, rhs, lhs_ty, res };
        Ok((op, FCmpOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for FCmpOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = FCmpOp::parts(p.ssa(), op);
        let pred = match crate::Op::prop(self, "predicate") {
            Some(Attribute::Int { lit, .. }) => lit.trim().parse::<usize>().ok().and_then(|i| FCMP.get(i).copied()),
            _ => None,
        };
        let Some(pred) = pred else { return p.generic(op) };
        let mut elide = alloc::vec!["predicate"];
        // the default `#llvm.fastmath<none>` is left out
        if self.fastmath_flags.as_ref().is_none_or(|a| a.case_of("llvm.fastmath") == Some("none")) {
            elide.push("fastmathFlags");
        }
        let attrs = crate::op::visible(p, op, &elide);
        let (a, b) = (p.value_text(parts.lhs), p.value_text(parts.rhs));
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        write!(p, " \"{pred}\" {a}, {b}")?;
        p.attr_dict("", &attrs, &[])?;
        write!(p, " : {}", parts.lhs_ty)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept fcmp_accept_0 {
            input: r#"llvm.func @omp_atomic_compare_float_neg_zero(%xf : !llvm.ptr, %ef : f32, %df : f32) {
  omp.atomic.compare %xf : !llvm.ptr {
  ^bb0(%xval : f32):
    %cmp = llvm.fcmp "oeq" %xval, %ef : f32
    %sel = llvm.select %cmp, %df, %xval : i1, f32
    omp.yield(%sel : f32)
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @omp_atomic_compare_float_neg_zero(%arg0: !llvm.ptr, %arg1: f32, %arg2: f32) {
    omp.atomic.compare %arg0 : !llvm.ptr {
    ^bb0(%arg3: f32):
      %0 = llvm.fcmp "oeq" %arg3, %arg1 : f32
      %1 = llvm.select %0, %arg2, %arg3 : i1, f32
      omp.yield(%1 : f32)
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "omp_atomic_compare_float_neg_zero", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: f32, %arg2: f32):
    "omp.atomic.compare"(%arg0) ({
    ^bb0(%arg3: f32):
      %0 = "llvm.fcmp"(%arg3, %arg1) <{fastmathFlags = #llvm.fastmath<none>, predicate = 1 : i64}> : (f32, f32) -> i1
      %1 = "llvm.select"(%0, %arg2, %arg3) <{fastmathFlags = #llvm.fastmath<none>}> : (i1, f32, f32) -> f32
      "omp.yield"(%1) : (f32) -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
