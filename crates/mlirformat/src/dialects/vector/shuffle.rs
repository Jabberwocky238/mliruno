#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;

// ---- from vector_ops.rs ----

#[mlir::op(
    "vector.shuffle",
    custom,
    results(vector),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("mask" = C::DenseArray {
        elem: Elem::Int(64),
        order: None,
        min: None
    }),
    kinds(
        operands = [
            K::Vector,
            K::Vector
        ],
        results = [K::Vector]
    ),
    types(
        "v1" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "v2" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "vector" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct Shuffle<'a> {
    #[slot(v1_ty)]
    pub v1: ValueId,
    #[slot(v2_ty)]
    pub v2: ValueId,
    #[attr(dense = "i64")]
    pub mask: Attribute<'a>,
    pub v1_ty: Type<'a>,
    pub v2_ty: Type<'a>,
    pub vector: Type<'a>,
}

impl Shuffle<'_> {
    pub(super) const MASK_BITS: u32 = 64;

    pub(super) fn inferred<'a>(v1: &Type<'a>, mask: usize) -> Option<Type<'a>> {
        let Type::Shaped(s) = v1 else { return None };
        if s.kind != ShapedKind::Vector {
            return None;
        }
        let mut shape = Vec::from([Dim::Static(mask.max(1) as i64)]);
        shape.extend(s.shape.iter().flatten().skip(1).cloned());
        Some(Type::Shaped(Box::new(crate::Shaped { kind: ShapedKind::Vector, shape: Some(shape), elem: s.elem.clone(), extras: Vec::new() })))
    }
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl Print for Shuffle<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let Attribute::DenseArray { values, .. } = &self.mask else { return self.print_generic(p) };
        if Self::inferred(&self.v1_ty, values.len()).as_ref() != Some(&self.vector) {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        let ids = p.ids();
        write!(p, " {}, {} [{}]", ids.v(self.v1), ids.v(self.v2), Sep(values, ", "))?;
        p.attr_dict("", &self.attrs, &[])?;
        write!(p, " : {}, {}", self.v1_ty, self.v2_ty)?;
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for Shuffle<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

impl<'a> Parse<'a> for Shuffle<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let v1 = p.value()?;
        p.expect(",")?;
        let v2 = p.value()?;
        p.expect("[")?;
        let values = p.list("]", |p| {
            let negative = p.eat("-");
            let n: i64 = p.number()?;
            Ok(Str::Owned(format!("{}", if negative { -n } else { n })))
        })?;
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let v1_ty = p.ty()?;
        p.expect(",")?;
        let v2_ty = p.ty()?;
        let Some(vector) = Self::inferred(&v1_ty, values.len()) else { return p.err(format!("vector.shuffle of {v1_ty}: expected a vector")) };
        let mask = Attribute::DenseArray { ty: Type::int(Self::MASK_BITS), values: values.into() };
        let (__v1, __v2, __mask, __v1_ty, __v2_ty, __vector, __attrs, __loc,) = (v1, v2, mask, v1_ty, v2_ty, vector, attrs, p.opt_loc()?,);
        let op = Shuffle { mask: __mask, ..Default::default() };
        let state = Shuffle::state(p, ShuffleParts { v1: __v1, v2: __v2, v1_ty: __v1_ty, v2_ty: __v2_ty, vector: __vector }, __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept shuffle_accept_0 {
            input: r#"func.func @shuffle(%v0 : vector<4xi32>, %v1: vector<4xi32>) -> vector<1xi32> {
  %shuffle = vector.shuffle %v0, %v1 [0] : vector<4xi32>, vector<4xi32>
  return %shuffle : vector<1xi32>
}
"#,
            custom: r#"module {
  func.func @shuffle(%arg0: vector<4xi32>, %arg1: vector<4xi32>) -> vector<1xi32> {
    %0 = vector.shuffle %arg0, %arg1 [0] : vector<4xi32>, vector<4xi32>
    return %0 : vector<1xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xi32>, vector<4xi32>) -> vector<1xi32>, sym_name = "shuffle"}> ({
  ^bb0(%arg0: vector<4xi32>, %arg1: vector<4xi32>):
    %0 = "vector.shuffle"(%arg0, %arg1) <{mask = array<i64: 0>}> : (vector<4xi32>, vector<4xi32>) -> vector<1xi32>
    "func.return"(%0) : (vector<1xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept shuffle_accept_1 {
            input: r#"func.func @shuffle(%v0 : vector<4xi32>, %v1: vector<4xi32>) -> vector<1xi32> {
  %shuffle = vector.shuffle %v0, %v1 [5] : vector<4xi32>, vector<4xi32>
  return %shuffle : vector<1xi32>
}
"#,
            custom: r#"module {
  func.func @shuffle(%arg0: vector<4xi32>, %arg1: vector<4xi32>) -> vector<1xi32> {
    %0 = vector.shuffle %arg0, %arg1 [5] : vector<4xi32>, vector<4xi32>
    return %0 : vector<1xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xi32>, vector<4xi32>) -> vector<1xi32>, sym_name = "shuffle"}> ({
  ^bb0(%arg0: vector<4xi32>, %arg1: vector<4xi32>):
    %0 = "vector.shuffle"(%arg0, %arg1) <{mask = array<i64: 5>}> : (vector<4xi32>, vector<4xi32>) -> vector<1xi32>
    "func.return"(%0) : (vector<1xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept shuffle_accept_2 {
            input: r#"func.func @shuffle(%v0 : vector<1xi32>, %v1: vector<1xi32>) -> vector<2xi32> {
  %shuffle = vector.shuffle %v0, %v1 [0, 1] : vector<1xi32>, vector<1xi32>
  return %shuffle : vector<2xi32>
}
"#,
            custom: r#"module {
  func.func @shuffle(%arg0: vector<1xi32>, %arg1: vector<1xi32>) -> vector<2xi32> {
    %0 = vector.shuffle %arg0, %arg1 [0, 1] : vector<1xi32>, vector<1xi32>
    return %0 : vector<2xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<1xi32>, vector<1xi32>) -> vector<2xi32>, sym_name = "shuffle"}> ({
  ^bb0(%arg0: vector<1xi32>, %arg1: vector<1xi32>):
    %0 = "vector.shuffle"(%arg0, %arg1) <{mask = array<i64: 0, 1>}> : (vector<1xi32>, vector<1xi32>) -> vector<2xi32>
    "func.return"(%0) : (vector<2xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
