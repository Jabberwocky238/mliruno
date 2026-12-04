#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;

/// `shape.const_shape [1, 2] : tensor<2xindex>` (Shape.cpp): the extents of the `dense<..>` index
/// tensor the op holds
#[mlir::op(
    "shape.const_shape",
    custom,
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        ConstantLike
    ),
    effects(),
    ods("shape" = C::Elements {
        elem: Elem::Index,
        shape: None
    }),
    types("result" = Tp::Or(&[
        Tp::Dialect("shape.shape"),
        Tp::And(&[
            Tp::RankedTensor,
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                1
            ),
            Tp::Elem(&Tp::Index)
        ])
    ]))
)]
pub struct ConstShapeOp<'a> {
    pub shape: Attribute<'a>,
    pub result: Type<'a>,
}

impl ConstShapeOp<'_> {
    /// The extents of `dense<[1, 2]> : tensor<2xindex>`, of a splat `dense<1> : tensor<2xindex>`
    pub(super) fn extents(&self) -> Option<Vec<i128>> {
        let Attribute::Builtin { name, body, ty: Some(Type::Shaped(s)) } = &self.shape else { return None };
        if name != "dense" {
            return None;
        }
        let Some([crate::Dim::Static(n)]) = s.shape.as_deref() else { return None };
        let n = usize::try_from(*n).ok()?;
        let inner = body.strip_prefix('<')?.strip_suffix('>')?.trim();
        if inner.is_empty() {
            return (n == 0).then(Vec::new);
        }
        match inner.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            Some(list) if list.trim().is_empty() => (n == 0).then(Vec::new),
            Some(list) => list.split(',').map(|x| x.trim().parse().ok()).collect::<Option<Vec<i128>>>().filter(|v| v.len() == n),
            None => Some(alloc::vec![inner.parse().ok()?; n]),
        }
    }
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl Print for ConstShapeOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let Some(extents) = self.extents() else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.attr_dict("", &self.attrs, &["shape"])?;
        write!(p, "[{}] : {}", Sep(&extents, ", "), self.result)?;
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for ConstShapeOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

impl<'a> Parse<'a> for ConstShapeOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let attrs = p.opt_dict()?;
        p.expect("[")?;
        let extents = p.list("]", |p| {
            let neg = p.eat("-");
            let n: i128 = p.number()?;
            Ok(if neg { -n } else { n })
        })?;
        p.expect(":")?;
        let result = p.ty()?;
        let n = i64::try_from(extents.len()).unwrap_or(i64::MAX);
        let ty = Type::Shaped(alloc::boxed::Box::new(crate::Shaped { kind: crate::ShapedKind::Tensor, shape: Some(alloc::vec![crate::Dim::Static(n)]), elem: alloc::boxed::Box::new(Type::Index), extras: Vec::new() }));
        let body = match extents.as_slice() {
            [] => alloc::string::String::from("<>"),
            [first, rest @ ..] if rest.iter().all(|v| v == first) => alloc::format!("<{first}>"),
            _ => alloc::format!("<[{}]>", Sep(&extents, ", ")),
        };
        let shape = Attribute::Builtin { name: Str::Borrowed("dense"), body: Str::Owned(body), ty: Some(ty) };
        let (__shape, __result, __attrs, __loc,) = (shape, result, attrs, p.opt_loc()?,);
        let op = ConstShapeOp { shape: __shape, ..Default::default() };
        let state = ConstShapeOp::state(p, ConstShapeOpParts { result: __result }, __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept const_shape_accept_0 {
            input: r#"func.func @const_shape() -> tensor<3xindex> {
  %shape = shape.const_shape [1, 2, 3] : tensor<3xindex>
  return %shape : tensor<3xindex>
}
"#,
            custom: r#"module {
  func.func @const_shape() -> tensor<3xindex> {
    %0 = shape.const_shape [1, 2, 3] : tensor<3xindex>
    return %0 : tensor<3xindex>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> tensor<3xindex>, sym_name = "const_shape"}> ({
    %0 = "shape.const_shape"() <{shape = dense<[1, 2, 3]> : tensor<3xindex>}> : () -> tensor<3xindex>
    "func.return"(%0) : (tensor<3xindex>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept const_shape_accept_1 {
            input: r#"func.func @const_shape_zero_elements() -> tensor<0xindex> {
  %shape = shape.const_shape [] : tensor<0xindex>
  return %shape : tensor<0xindex>
}
"#,
            custom: r#"module {
  func.func @const_shape_zero_elements() -> tensor<0xindex> {
    %0 = shape.const_shape [] : tensor<0xindex>
    return %0 : tensor<0xindex>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> tensor<0xindex>, sym_name = "const_shape_zero_elements"}> ({
    %0 = "shape.const_shape"() <{shape = dense<> : tensor<0xindex>}> : () -> tensor<0xindex>
    "func.return"(%0) : (tensor<0xindex>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept const_shape_accept_2 {
            input: r#"func.func @fold_rank() -> index {
  %shape = shape.const_shape [3, 4, 5, 6, 7] : tensor<5xindex>
  %rank = shape.rank %shape : tensor<5xindex> -> index
  return %rank : index
}
"#,
            custom: r#"module {
  func.func @fold_rank() -> index {
    %0 = shape.const_shape [3, 4, 5, 6, 7] : tensor<5xindex>
    %1 = shape.rank %0 : tensor<5xindex> -> index
    return %1 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> index, sym_name = "fold_rank"}> ({
    %0 = "shape.const_shape"() <{shape = dense<[3, 4, 5, 6, 7]> : tensor<5xindex>}> : () -> tensor<5xindex>
    %1 = "shape.rank"(%0) : (tensor<5xindex>) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
