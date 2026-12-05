#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;

/// `memref.transpose %in (d0, d1) -> (d1, d0) {attrs} : t to u` (MemRefOps.cpp): the
/// permutation a bare affine map
#[mlir::op(
    "memref.transpose",
    asm_name = "transpose",
    custom,
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [K::MemRef],
        results = [K::MemRef]
    ),
    types("in" = Tp::And(&[
        Tp::MemRef,
        Tp::Elem(&Tp::Not(&Tp::Token))
    ]))
)]
pub struct TransposeOp<'a> {
    #[slot(in_ty, name = "in")]
    pub in_: ValueId,
    pub permutation: Attribute<'a>,
    pub in_ty: Type<'a>,
    pub result: Type<'a>,
}

impl<'a> crate::Print<'a> for TransposeOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = TransposeOp::parts(p.ssa(), op);
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        p.write_char(' ')?;
        p.value(parts.in_)?;
        let map = crate::op::map_shown(p, &self.permutation).ok_or(fmt::Error)?;
        write!(p, " {map}")?;
        p.attr_dict("", &p.attributes(op), &["permutation"])?;
        write!(p, " : {} to {}", parts.in_ty, parts.result)?;
        p.loc(&None)
    }
}

impl<'a> Parse<'a> for TransposeOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let in_ = p.value()?;
        p.ws();
        let dims = p.group()?;
        p.expect("->")?;
        p.ws();
        let results = p.group()?;
        // the dims by their place, as MLIR keeps the map (`(i, j) -> (j, i)` is `(d0, d1) -> (d1, d0)`)
        let text = alloc::format!("{dims} -> {results}");
        let text = mlircontext::AffineMap::parse(&text).map_or(text, |m| alloc::format!("{m}"));
        let permutation = crate::op::map_attr(p, &text);
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let in_ty = p.ty()?;
        p.expect_lit("to")?;
        let result = p.ty()?;
        let (__in_, __permutation, __in_ty, __result, __attrs, __loc,) = (in_, permutation, in_ty, result, attrs, p.opt_loc()?,);
        let op = TransposeOp { permutation: __permutation, ..Default::default() };
        let state = TransposeOp::state(TransposeOpParts { in_: __in_, in_ty: __in_ty, result: __result }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept transpose_accept_0 {
            input: r#"func.func @transpose(%arg0: memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>) {
  %0 = memref.transpose %arg0 (i, j, k) -> (k, i, j) : memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>> to memref<?x?x?xf32, strided<[1, ?, ?], offset: ?>>
  return
}
"#,
            custom: r#"module {
  func.func @transpose(%arg0: memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>) {
    %transpose = memref.transpose %arg0 (d0, d1, d2) -> (d2, d0, d1) : memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>> to memref<?x?x?xf32, strided<[1, ?, ?], offset: ?>>
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d2, d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>) -> (), sym_name = "transpose"}> ({
  ^bb0(%arg0: memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>):
    %0 = "memref.transpose"(%arg0) <{permutation = #map}> : (memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>) -> memref<?x?x?xf32, strided<[1, ?, ?], offset: ?>>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept transpose_accept_1 {
            input: r#"func.func @memref_transpose(%arg0: memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>) {
  %0 = memref.transpose %arg0 (i, j, k) -> (k, j, i) : memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>> to memref<?x?x?xf32, strided<[1, ?, ?], offset: ?>>
  return
}
"#,
            custom: r#"module {
  func.func @memref_transpose(%arg0: memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>) {
    %transpose = memref.transpose %arg0 (d0, d1, d2) -> (d2, d1, d0) : memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>> to memref<?x?x?xf32, strided<[1, ?, ?], offset: ?>>
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d2, d1, d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>) -> (), sym_name = "memref_transpose"}> ({
  ^bb0(%arg0: memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>):
    %0 = "memref.transpose"(%arg0) <{permutation = #map}> : (memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>) -> memref<?x?x?xf32, strided<[1, ?, ?], offset: ?>>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept transpose_accept_2 {
            input: r#"#transpose_map = affine_map<(d0, d1)[s0] -> (d0 + d1 * s0)>

func.func @cannot_fold_transpose_cast(%arg0: memref<?x4xf32>) -> memref<?x?xf32, #transpose_map> {
    %cast = memref.cast %arg0 : memref<?x4xf32> to memref<?x?xf32>
    %transpose = memref.transpose %cast (d0, d1) -> (d1, d0) : memref<?x?xf32> to memref<?x?xf32, #transpose_map>
    return %transpose : memref<?x?xf32, #transpose_map>
}
"#,
            custom: r#"#map = affine_map<(d0, d1)[s0] -> (d0 + d1 * s0)>
module {
  func.func @cannot_fold_transpose_cast(%arg0: memref<?x4xf32>) -> memref<?x?xf32, #map> {
    %cast = memref.cast %arg0 : memref<?x4xf32> to memref<?x?xf32>
    %transpose = memref.transpose %cast (d0, d1) -> (d1, d0) : memref<?x?xf32> to memref<?x?xf32, #map>
    return %transpose : memref<?x?xf32, #map>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1)[s0] -> (d0 + d1 * s0)>
#map1 = affine_map<(d0, d1) -> (d1, d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<?x4xf32>) -> memref<?x?xf32, #map>, sym_name = "cannot_fold_transpose_cast"}> ({
  ^bb0(%arg0: memref<?x4xf32>):
    %0 = "memref.cast"(%arg0) : (memref<?x4xf32>) -> memref<?x?xf32>
    %1 = "memref.transpose"(%0) <{permutation = #map1}> : (memref<?x?xf32>) -> memref<?x?xf32, #map>
    "func.return"(%1) : (memref<?x?xf32, #map>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
