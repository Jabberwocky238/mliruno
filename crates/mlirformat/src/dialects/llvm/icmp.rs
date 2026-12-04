#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "llvm.icmp",
    custom,
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameTypeOperands
    ),
    effects(),
    ods("predicate" = C::Int {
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
            9
        ])
    }),
    types(
        "lhs" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::Elem(&Tp::Int(
                None,
                Some(Sign::Signless)
            )),
            Tp::Dialect("llvm.ptr"),
            Tp::Elem(&Tp::Dialect("llvm.ptr"))
        ]),
        "rhs" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::Elem(&Tp::Int(
                None,
                Some(Sign::Signless)
            )),
            Tp::Dialect("llvm.ptr"),
            Tp::Elem(&Tp::Dialect("llvm.ptr"))
        ]),
        "res" = Tp::Or(&[
            Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ),
            Tp::Elem(&Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ))
        ])
    ),
    matches("result type has i1 element type and same shape as operands" = With(
        "lhs",
        "res",
        Xf::I1Shape
    ))
)]
pub struct ICmpOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(lhs_ty)]
    pub rhs: ValueId,
    #[attr(int = "i64")]
    pub predicate: ICmpPredicate,
    pub lhs_ty: Type<'a>,
    #[dtype(i1 = lhs_ty)]
    pub res: Type<'a>,
}

/// `llvm.icmp "pred" %a, %b {..} : t`
impl<'a> crate::Parse<'a> for ICmpOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let pred = p.string()?;
        let Some(index) = ICMP.iter().position(|n| *n == pred) else { return p.err(alloc::format!("'{pred}' is an incorrect value of the 'predicate' attribute")) };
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
        let mut op = ICmpOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        let parts = ICmpOpParts { lhs, rhs, lhs_ty, res };
        Ok((op, ICmpOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for ICmpOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = ICmpOp::parts(p.ssa(), op);
        let pred = match crate::Op::prop(self, "predicate") {
            Some(Attribute::Int { lit, .. }) => lit.trim().parse::<usize>().ok().and_then(|i| ICMP.get(i).copied()),
            _ => None,
        };
        let Some(pred) = pred else { return p.generic(op) };
        let mut elide = alloc::vec!["predicate"];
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
        accept icmp_accept_0 {
            input: r#"llvm.func @fold_icmp_eq(%arg0 : i32) -> i1 {
  %0 = llvm.icmp "eq" %arg0, %arg0 : i32
  llvm.return %0 : i1
}
"#,
            custom: r#"module {
  llvm.func @fold_icmp_eq(%arg0: i32) -> i1 {
    %0 = llvm.icmp "eq" %arg0, %arg0 : i32
    llvm.return %0 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i1 (i32)>, linkage = #llvm.linkage<external>, sym_name = "fold_icmp_eq", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    %0 = "llvm.icmp"(%arg0, %arg0) <{predicate = 0 : i64}> : (i32, i32) -> i1
    "llvm.return"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept icmp_accept_1 {
            input: r#"llvm.func @fold_icmp_ne(%arg0 : vector<2xi32>) -> vector<2xi1> {
  %0 = llvm.icmp "ne" %arg0, %arg0 : vector<2xi32>
  llvm.return %0 : vector<2xi1>
}
"#,
            custom: r#"module {
  llvm.func @fold_icmp_ne(%arg0: vector<2xi32>) -> vector<2xi1> {
    %0 = llvm.icmp "ne" %arg0, %arg0 : vector<2xi32>
    llvm.return %0 : vector<2xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<2xi1> (vector<2xi32>)>, linkage = #llvm.linkage<external>, sym_name = "fold_icmp_ne", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xi32>):
    %0 = "llvm.icmp"(%arg0, %arg0) <{predicate = 1 : i64}> : (vector<2xi32>, vector<2xi32>) -> vector<2xi1>
    "llvm.return"(%0) : (vector<2xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept icmp_accept_2 {
            input: r#"llvm.func @fold_icmp_alloca() -> i1 {
  %c0 = llvm.mlir.zero : !llvm.ptr
  %c1 = arith.constant 1 : i64
  %0 = llvm.alloca %c1 x i32 : (i64) -> !llvm.ptr
  %1 = llvm.icmp "ne" %c0, %0 : !llvm.ptr
  llvm.return %1 : i1
}
"#,
            custom: r#"module {
  llvm.func @fold_icmp_alloca() -> i1 {
    %0 = llvm.mlir.zero : !llvm.ptr
    %c1_i64 = arith.constant 1 : i64
    %1 = llvm.alloca %c1_i64 x i32 : (i64) -> !llvm.ptr
    %2 = llvm.icmp "ne" %0, %1 : !llvm.ptr
    llvm.return %2 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i1 ()>, linkage = #llvm.linkage<external>, sym_name = "fold_icmp_alloca", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.zero"() : () -> !llvm.ptr
    %1 = "arith.constant"() <{value = 1 : i64}> : () -> i64
    %2 = "llvm.alloca"(%1) <{elem_type = i32}> : (i64) -> !llvm.ptr
    %3 = "llvm.icmp"(%0, %2) <{predicate = 1 : i64}> : (!llvm.ptr, !llvm.ptr) -> i1
    "llvm.return"(%3) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
