#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use super::_verify::Affine as Rules;

// ---- from affine.gen.rs ----

/// `affine.delinearize_index`: delinearize an index
///
/// The `affine.delinearize_index` operation takes a single index value and
/// calculates the multi-index according to the given basis.
///
/// Example:
///
/// ```text
/// %indices:3 = affine.delinearize_index %linear_index into (%c16, %c224, %c224) : index, index, index
/// ```
///
/// In the above example, `%indices:3` conceptually holds the following:
///
/// ```text
/// #map0 = affine_map<()[s0] -> (s0 floordiv 50176)>
/// #map1 = affine_map<()[s0] -> ((s0 mod 50176) floordiv 224)>
/// #map2 = affine_map<()[s0] -> (s0 mod 224)>
/// %indices_0 = affine.apply #map0()[%linear_index]
/// %indices_1 = affine.apply #map1()[%linear_index]
/// %indices_2 = affine.apply #map2()[%linear_index]
/// ```
///
/// In other words, `%0:3 = affine.delinearize_index %x into (B, C)` produces
/// `%0 = {%x / (B * C), (%x mod (B * C)) / C, %x mod C}`.
///
/// The basis may either contain `N` or `N-1` elements, where `N` is the number of results.
/// If there are N basis elements, the first one will not be used during computations,
/// but may be used during analysis and canonicalization to eliminate terms from
/// the `affine.delinearize_index` or to enable conclusions about the total size of
/// `%linear_index`.
///
/// If the basis is fully provided, the delinearize_index operation is said to "have
/// an outer bound". The builders assume that an `affine.delinearize_index` has
/// an outer bound by default, as this is how the operation was initially defined.
///
/// That is, the example above could also have been written
/// ```mlir
/// %0:3 = affine.delinearize_index %linear_index into (244, 244) : index, index
/// ```
///
/// Note that, for symmetry with `getPaddedBasis()`, if `hasOuterBound` is `true`
/// when one of the `OpFoldResult` builders is called but the first element of the
/// basis is `nullptr`, that first element is ignored and the builder proceeds as if
/// there was no outer bound.
///
/// Due to the constraints of affine maps, all the basis elements must
/// be strictly positive. A dynamic basis element being 0 or negative causes
/// undefined behavior.
///
/// As with other affine operations, lowerings of delinearize_index may assume
/// that the underlying computations do not overflow the index type in a signed sense
/// - that is, the product of all basis elements is positive as an `index` as well.
#[mlir::op(
    "affine.delinearize_index",
    custom,
    format = "$linear_index `into` custom<DynamicIndexList>($dynamic_basis, $static_basis, \"{}\", \"::mlir::AsmParser::Delimiter::Paren\") attr-dict `:` type($multi_index)",
    results(multi_index),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        Elementwise
    ),
    effects(),
    ods("static_basis" = C::DenseArray {
        elem: Elem::Int(64),
        order: None,
        min: None
    }),
    types(
        "linear_index" = Tp::Or(&[
            Tp::Index,
            Tp::And(&[
                Tp::Vector,
                Tp::Elem(&Tp::Index)
            ])
        ]),
        "dynamic_basis" = Tp::Index,
        "multi_index" = Tp::Or(&[
            Tp::Index,
            Tp::And(&[
                Tp::Vector,
                Tp::Elem(&Tp::Index)
            ])
        ])
    ),
    verifier
)]
pub struct AffineDelinearizeIndexOp<'a> {
    #[slot(linear_index_ty)]
    pub linear_index: ValueId,
    #[slot(dynamic_basis_ty)]
    pub dynamic_basis: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub static_basis: Attribute<'a>,
    pub linear_index_ty: Type<'a>,
    #[dtype(is = index)]
    pub dynamic_basis_ty: Type<'a>,
    pub multi_index: Vec<Type<'a>>,
}

impl<'a> crate::VerifyOp<'a> for AffineDelinearizeIndexOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let Some(basis) = Rules::ints(v.ssa(), op, "static_basis") else { return Ok(()) };
            let n = v.ssa().results(op).len();
            if n != basis.len() && n != basis.len() + 1 {
                return Err("should return an index for each basis element and up to one extra index".into());
            }
            if basis.iter().any(|b| *b <= 0 && *b != i64::MIN) {
                return Err("no basis element may be statically non-positive".into());
            }
            Ok(())
        })
    }
}

/// `affine.delinearize_index %i into (4, %n) {..} : index, index`
impl<'a> crate::Parse<'a> for AffineDelinearizeIndexOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let linear_index = p.value()?;
        p.expect_lit("into")?;
        let (basis, dynamic_basis) = crate::op::mixed(p, "(", ")")?;
        let mut dict = p.opt_dict()?;
        p.expect(":")?;
        let multi_index = crate::op::types(p)?;
        let linear_index_ty = multi_index.first().cloned().unwrap_or(crate::Type::Index);
        dict.push(crate::op::named("static_basis", basis));
        let mut op = AffineDelinearizeIndexOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        let parts = AffineDelinearizeIndexOpParts { linear_index, dynamic_basis, linear_index_ty, dynamic_basis_ty: crate::Type::Index, multi_index };
        Ok((op, AffineDelinearizeIndexOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for AffineDelinearizeIndexOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = AffineDelinearizeIndexOp::parts(p.ssa(), op);
        let Some(statics) = self.static_basis.dense_values() else { return p.generic(op) };
        if statics.iter().filter(|s| **s == i64::MIN).count() != parts.dynamic_basis.len() || parts.multi_index.is_empty() {
            return p.generic(op);
        }
        let attrs = crate::op::visible(p, op, &["static_basis"]);
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        p.write_char(' ')?;
        p.value(parts.linear_index)?;
        p.write_str(" into ")?;
        crate::op::write_mixed(p, "(", ")", &statics, &parts.dynamic_basis)?;
        p.attr_dict("", &attrs, &[])?;
        write!(p, " : {}", crate::Sep(&parts.multi_index, ", "))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept delinearize_index_accept_0 {
            input: r#"func.func @delinearize_empty_basis(%arg0: index) -> index {
  %0 = affine.delinearize_index %arg0 into () : index
  return %0 : index
}
"#,
            custom: r#"module {
  func.func @delinearize_empty_basis(%arg0: index) -> index {
    %0 = affine.delinearize_index %arg0 into () : index
    return %0 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> index, sym_name = "delinearize_empty_basis"}> ({
  ^bb0(%arg0: index):
    %0 = "affine.delinearize_index"(%arg0) <{static_basis = array<i64>}> : (index) -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept delinearize_index_accept_1 {
            input: r#"func.func @delinearize_non_loop_like(%arg0: memref<?xi32>, %i : index) -> index {
  %2 = affine.delinearize_index %i into (1024) : index
  return %2 : index
}
"#,
            custom: r#"module {
  func.func @delinearize_non_loop_like(%arg0: memref<?xi32>, %arg1: index) -> index {
    %0 = affine.delinearize_index %arg1 into (1024) : index
    return %0 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xi32>, index) -> index, sym_name = "delinearize_non_loop_like"}> ({
  ^bb0(%arg0: memref<?xi32>, %arg1: index):
    %0 = "affine.delinearize_index"(%arg1) <{static_basis = array<i64: 1024>}> : (index) -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept delinearize_index_accept_2 {
            input: r#"func.func @input_not_linearize(%x: index) -> (index, index) {
  %0:2 = affine.delinearize_index %x into (4, 8) : index, index
  return %0#0, %0#1 : index, index
}
"#,
            custom: r#"module {
  func.func @input_not_linearize(%arg0: index) -> (index, index) {
    %0:2 = affine.delinearize_index %arg0 into (4, 8) : index, index
    return %0#0, %0#1 : index, index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (index, index), sym_name = "input_not_linearize"}> ({
  ^bb0(%arg0: index):
    %0:2 = "affine.delinearize_index"(%arg0) <{static_basis = array<i64: 4, 8>}> : (index) -> (index, index)
    "func.return"(%0#0, %0#1) : (index, index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify delinearize_index_reject_verify_3 {
            input: r#"func.func @delinearize(%idx: index) {
  %1:2 = affine.delinearize_index %idx into (2, -2) : index, index
  return
}
"#,
            error: r#"'affine.delinearize_index' op no basis element may be statically non-positive"#,
        }
        reject_verify delinearize_index_reject_verify_4 {
            input: r#"func.func @delinearize(%idx: index, %basis0: index, %basis1 :index) {
  %1 = affine.delinearize_index %idx into (%basis0, %basis1) : index
  return
}
"#,
            error: r#"'affine.delinearize_index' op should return an index for each basis element and up to one extra index"#,
        }
        accept delinearize_index_cover_0 {
            input: r#"func.func @delinearize(%linear_idx: index, %basis0: index, %basis1 :index) -> (index, index) {
  %1:2 = affine.delinearize_index %linear_idx into (%basis0, %basis1) : index, index
  return %1#0, %1#1 : index, index
}
"#,
            custom: r#"module {
  func.func @delinearize(%arg0: index, %arg1: index, %arg2: index) -> (index, index) {
    %0:2 = affine.delinearize_index %arg0 into (%arg1, %arg2) : index, index
    return %0#0, %0#1 : index, index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index) -> (index, index), sym_name = "delinearize"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index):
    %0:2 = "affine.delinearize_index"(%arg0, %arg1, %arg2) <{static_basis = array<i64: -9223372036854775808, -9223372036854775808>}> : (index, index, index) -> (index, index)
    "func.return"(%0#0, %0#1) : (index, index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

