#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.outerproduct`: vector outerproduct with optional fused add
///
/// Takes 2 1-D vectors and returns the 2-D vector containing the outer-product,
/// as illustrated below:
/// ```text
///  outer |   [c, d]
///  ------+------------
///    [a, | [ [a*c, a*d],
///     b] |   [b*c, b*d] ]
/// ```
/// This operation also accepts a 1-D vector lhs and a scalar rhs. In this
/// case a simple AXPY operation is performed, which returns a 1-D vector.
/// ```text
///     [a, b] * c = [a*c, b*c]
/// ```
///
/// An optional extra vector argument with the same shape as the output
/// vector may be specified in which case the operation returns the sum of
/// the outer-product and the extra vector. In this multiply-accumulate
/// scenario for floating-point arguments, the rounding mode is enforced
/// by guaranteeing that a fused-multiply add operation is emitted. When
/// lowered to the LLVMIR dialect, this form emits `llvm.intr.fma`, which
/// is guaranteed to lower to actual `fma` instructions on x86.
///
/// An optional kind attribute may be specified to be: `add`/`mul`/`minsi`
/// /`minui`/`maxsi`/`maxui`/`and`/`or`/`xor` for integers, and `add`/`mul`
/// /`minnumf`/`maxnumf`/`minimumf`/`maximumf` for floats. The default is
/// `add`.
///
/// Example:
///
/// ```text
/// %2 = vector.outerproduct %0, %1: vector<4xf32>, vector<8xf32>
/// return %2: vector<4x8xf32>
///
/// %3 = vector.outerproduct %0, %1, %2:
///   vector<4xf32>, vector<8xf32>, vector<4x8xf32>
/// return %3: vector<4x8xf32>
///
/// %4 = vector.outerproduct %0, %1, %2 {kind = #vector.kind<maxnumf>}:
///   vector<4xf32>, vector<8xf32>, vector<4x8xf32>
/// return %3: vector<4x8xf32>
///
/// %6 = vector.outerproduct %4, %5: vector<10xf32>, f32
/// return %6: vector<10xf32>
///
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "vector.outerproduct",
    custom,
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("kind" = C::DialectCases(
        "vector.kind",
        Pick::OneOf(&[
            "add",
            "mul",
            "minui",
            "minsi",
            "minnumf",
            "maxui",
            "maxsi",
            "maxnumf",
            "and",
            "or",
            "xor",
            "maximumf",
            "minimumf"
        ])
    )),
    kinds(results = [K::Vector]),
    types(
        "lhs" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Not(&Tp::Int(
                Some(0),
                None
            )))
        ]),
        "rhs" = Tp::Not(&Tp::Token),
        "acc" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Not(&Tp::Int(
                Some(0),
                None
            )))
        ])
    )
)]
pub struct OuterProductOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    #[slot(acc_ty)]
    pub acc: Vec<ValueId>,
    #[attr(dialect = "vector.kind", default = "<add>")]
    pub kind: Option<Attribute<'a>>,
    pub lhs_ty: Type<'a>,
    pub rhs_ty: Type<'a>,
    pub acc_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}

/// `vector.outerproduct %a, %b[, %acc {..}] : ta, tb`
impl<'a> crate::Parse<'a> for OuterProductOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let operands = crate::op::values(p)?;
        let (lhs, rhs, acc) = match operands[..] {
            [a, b] => (a, b, alloc::vec::Vec::new()),
            [a, b, c] => (a, b, alloc::vec![c]),
            _ => return p.err("expected two or three operands"),
        };
        let dict = p.opt_dict()?;
        p.expect(":")?;
        let lhs_ty = p.ty()?;
        p.expect(",")?;
        let rhs_ty = p.ty()?;
        let Some(l) = lhs_ty.shaped().filter(|s| s.kind == crate::ShapedKind::Vector) else { return p.err("expected vector type for operand #1") };
        let result = match rhs_ty.shaped().and_then(|s| s.shape.as_ref()) {
            Some(r) => crate::Type::Shaped(alloc::boxed::Box::new(crate::Shaped { kind: crate::ShapedKind::Vector, shape: Some(l.shape.clone().unwrap_or_default().into_iter().chain(r.iter().cloned()).collect()), elem: l.elem.clone(), extras: alloc::vec::Vec::new() })),
            None => lhs_ty.clone(),
        };
        let acc_ty = acc.iter().map(|_| result.clone()).collect();
        let mut op = OuterProductOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        let parts = OuterProductOpParts { lhs, rhs, acc, lhs_ty, rhs_ty, acc_ty, result };
        Ok((op, OuterProductOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for OuterProductOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = OuterProductOp::parts(p.ssa(), op);
        let attrs = crate::op::visible(p, op, &[]);
        let operands = p.ssa().operands(op).to_vec();
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        p.write_char(' ')?;
        p.values(&operands, ", ")?;
        if operands.len() == 3 {
            p.attr_dict("", &attrs, &[])?;
        }
        write!(p, " : {}, {}", parts.lhs_ty, parts.rhs_ty)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept outerproduct_accept_0 {
            input: r#"func.func @outerproduct(%arg0: vector<2xf32>, %arg1: vector<3xf32>) -> vector<2x3xf32> {
  %2 = vector.outerproduct %arg0, %arg1 : vector<2xf32>, vector<3xf32>
  return %2 : vector<2x3xf32>
}
"#,
            custom: r#"module {
  func.func @outerproduct(%arg0: vector<2xf32>, %arg1: vector<3xf32>) -> vector<2x3xf32> {
    %0 = vector.outerproduct %arg0, %arg1 : vector<2xf32>, vector<3xf32>
    return %0 : vector<2x3xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2xf32>, vector<3xf32>) -> vector<2x3xf32>, sym_name = "outerproduct"}> ({
  ^bb0(%arg0: vector<2xf32>, %arg1: vector<3xf32>):
    %0 = "vector.outerproduct"(%arg0, %arg1) <{kind = #vector.kind<add>}> : (vector<2xf32>, vector<3xf32>) -> vector<2x3xf32>
    "func.return"(%0) : (vector<2x3xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept outerproduct_accept_1 {
            input: r#"func.func @outerproduct_scalable(%arg0: vector<2xf32>, %arg1: vector<[3]xf32>) -> vector<2x[3]xf32> {
  %2 = vector.outerproduct %arg0, %arg1 : vector<2xf32>, vector<[3]xf32>
  return %2 : vector<2x[3]xf32>
}
"#,
            custom: r#"module {
  func.func @outerproduct_scalable(%arg0: vector<2xf32>, %arg1: vector<[3]xf32>) -> vector<2x[3]xf32> {
    %0 = vector.outerproduct %arg0, %arg1 : vector<2xf32>, vector<[3]xf32>
    return %0 : vector<2x[3]xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2xf32>, vector<[3]xf32>) -> vector<2x[3]xf32>, sym_name = "outerproduct_scalable"}> ({
  ^bb0(%arg0: vector<2xf32>, %arg1: vector<[3]xf32>):
    %0 = "vector.outerproduct"(%arg0, %arg1) <{kind = #vector.kind<add>}> : (vector<2xf32>, vector<[3]xf32>) -> vector<2x[3]xf32>
    "func.return"(%0) : (vector<2x[3]xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept outerproduct_accept_2 {
            input: r#"func.func @outerproduct_index(%arg0: vector<2xindex>, %arg1: vector<3xindex>) -> vector<2x3xindex> {
  %2 = vector.outerproduct %arg0, %arg1 : vector<2xindex>, vector<3xindex>
  return %2 : vector<2x3xindex>
}
"#,
            custom: r#"module {
  func.func @outerproduct_index(%arg0: vector<2xindex>, %arg1: vector<3xindex>) -> vector<2x3xindex> {
    %0 = vector.outerproduct %arg0, %arg1 : vector<2xindex>, vector<3xindex>
    return %0 : vector<2x3xindex>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2xindex>, vector<3xindex>) -> vector<2x3xindex>, sym_name = "outerproduct_index"}> ({
  ^bb0(%arg0: vector<2xindex>, %arg1: vector<3xindex>):
    %0 = "vector.outerproduct"(%arg0, %arg1) <{kind = #vector.kind<add>}> : (vector<2xindex>, vector<3xindex>) -> vector<2x3xindex>
    "func.return"(%0) : (vector<2x3xindex>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept outerproduct_cover_0 {
            input: r#"func.func @axpy_fp_add(%arg0: vector<16xf32>, %arg1: f32, %arg2 : vector<16xf32>) -> vector<16xf32> {
  %0 = vector.outerproduct %arg0, %arg1, %arg2: vector<16xf32>, f32
  return %0: vector<16xf32>
}
"#,
            custom: r#"module {
  func.func @axpy_fp_add(%arg0: vector<16xf32>, %arg1: f32, %arg2: vector<16xf32>) -> vector<16xf32> {
    %0 = vector.outerproduct %arg0, %arg1, %arg2 {kind = #vector.kind<add>} : vector<16xf32>, f32
    return %0 : vector<16xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<16xf32>, f32, vector<16xf32>) -> vector<16xf32>, sym_name = "axpy_fp_add"}> ({
  ^bb0(%arg0: vector<16xf32>, %arg1: f32, %arg2: vector<16xf32>):
    %0 = "vector.outerproduct"(%arg0, %arg1, %arg2) <{kind = #vector.kind<add>}> : (vector<16xf32>, f32, vector<16xf32>) -> vector<16xf32>
    "func.return"(%0) : (vector<16xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
