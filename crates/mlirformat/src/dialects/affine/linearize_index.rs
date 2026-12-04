#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use super::_verify::Affine as Rules;

/// `affine.linearize_index`: linearize an index
///
/// The `affine.linearize_index` operation takes a sequence of index values and a
/// basis of the same length and linearizes the indices using that basis.
///
/// That is, for indices `%idx_0` to `%idx_{N-1}` and basis elements `b_0`
/// (or `b_1`) up to `b_{N-1}` it computes
///
/// ```text
/// sum(i = 0 to N-1) %idx_i * product(j = i + 1 to N-1) B_j
/// ```
///
/// In other words, `%0 = affine.linearize_index [%z, %y, %x] by (Z, Y, X)`
/// gives `%0 = %x + %y * X + %z * X * Y`, or `%0 = %x + X * (%y + Y * (%z))`.
///
/// The basis may either have `N` or `N-1` elements, where `N` is the number of
/// inputs to linearize_index. If `N` inputs are provided, the first one is not used
/// in computation, but may be used during analysis or canonicalization as a bound
/// on `%idx_0`.
///
/// If all `N` basis elements are provided, the linearize_index operation is said to
/// "have an outer bound".
///
/// As a convenience, and for symmetry with `getPaddedBasis()`, if the first
/// element of a set of `OpFoldResult`s passed to the builders of this operation is
/// `nullptr`, that element is ignored.
///
/// If the `disjoint` property is present, this is an optimization hint that,
/// for all `i`, `0 <= %idx_i < B_i` - that is, no index affects any other index,
/// except that `%idx_0` may be negative to make the index as a whole negative.
/// In addition, `disjoint` is an assertion that all bases elements are non-negative.
///
/// Note that the outputs of `affine.delinearize_index` are, by definition, `disjoint`.
///
/// As with other affine ops, undefined behavior occurs if the linearization
/// computation overflows in the signed sense.
///
/// Example:
///
/// ```mlir
/// %linear_index = affine.linearize_index [%index_0, %index_1, %index_2] by (2, 3, 5) : index
/// // Same effect
/// %linear_index = affine.linearize_index [%index_0, %index_1, %index_2] by (3, 5) : index
/// ```
///
/// In the above example, `%linear_index` conceptually holds the following:
///
/// ```mlir
/// #map = affine_map<()[s0, s1, s2] -> (s0 * 15 + s1 * 5 + s2)>
/// %linear_index = affine.apply #map()[%index_0, %index_1, %index_2]
/// ```
#[mlir::op(
    "affine.linearize_index",
    custom,
    format = "(`disjoint` $disjoint^)? ` ` `[` $multi_index `]` `by` custom<DynamicIndexList>($dynamic_basis, $static_basis, \"{}\", \"::mlir::AsmParser::Delimiter::Paren\") attr-dict `:` type($linear_index)",
    results(linear_index),
    traits(
        AlwaysSpeculatableImplTrait,
        AttrSizedOperandSegments,
        ConditionallySpeculatable,
        Elementwise
    ),
    effects(),
    ods(
        "static_basis" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        },
        "disjoint" = C::Unit
    ),
    types(
        "multi_index" = Tp::Or(&[
            Tp::Index,
            Tp::And(&[
                Tp::Vector,
                Tp::Elem(&Tp::Index)
            ])
        ]),
        "dynamic_basis" = Tp::Index,
        "linear_index" = Tp::Or(&[
            Tp::Index,
            Tp::And(&[
                Tp::Vector,
                Tp::Elem(&Tp::Index)
            ])
        ])
    ),
    matches("multi_index types must match result type" = With(
        "linear_index",
        "multi_index",
        Xf::Same
    )),
    verifier
)]
pub struct AffineLinearizeIndexOp<'a> {
    #[slot(linear_index)]
    pub multi_index: Vec<ValueId>,
    #[slot(dynamic_basis_ty)]
    pub dynamic_basis: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub static_basis: Attribute<'a>,
    #[attr(unit_prop)]
    pub disjoint: bool,
    #[dtype(is = index)]
    pub dynamic_basis_ty: Type<'a>,
    pub linear_index: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for AffineLinearizeIndexOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let (Some(basis), Some(sizes)) = (Rules::ints(v.ssa(), op, "static_basis"), Some((0..v.ssa().spec(op).operands.len()).map(|k| v.ssa().operand_group(op, k).len()).collect::<alloc::vec::Vec<usize>>())) else { return Ok(()) };
            let n = sizes.first().copied().unwrap_or(0);
            if n != basis.len() && n != basis.len() + 1 {
                return Err("should be passed a basis element for each index except possibly the first".into());
            }
            if basis.iter().any(|b| *b <= 0 && *b != i64::MIN) {
                return Err("no basis element may be statically non-positive".into());
            }
            Ok(())
        })
    }
}

/// `affine.linearize_index disjoint [%a, %b] by (4, %n) : index`
impl<'a> crate::Parse<'a> for AffineLinearizeIndexOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let disjoint = p.eat_kw("disjoint");
        p.expect("[")?;
        let multi_index = p.list("]", |p| p.value())?;
        p.expect_lit("by")?;
        let (basis, dynamic_basis) = crate::op::mixed(p, "(", ")")?;
        let mut dict = p.opt_dict()?;
        p.expect(":")?;
        let linear_index = p.ty()?;
        dict.push(crate::op::named("static_basis", basis));
        let mut op = AffineLinearizeIndexOp { disjoint, ..Default::default() };
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        let parts = AffineLinearizeIndexOpParts { multi_index, dynamic_basis, dynamic_basis_ty: crate::Type::Index, linear_index };
        Ok((op, AffineLinearizeIndexOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for AffineLinearizeIndexOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = AffineLinearizeIndexOp::parts(p.ssa(), op);
        let Some(statics) = self.static_basis.dense_values() else { return p.generic(op) };
        if statics.iter().filter(|s| **s == i64::MIN).count() != parts.dynamic_basis.len() {
            return p.generic(op);
        }
        let attrs = crate::op::visible(p, op, &["static_basis", "operandSegmentSizes", "disjoint"]);
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        p.write_str(if self.disjoint { " disjoint [" } else { " [" })?;
        p.values(&parts.multi_index, ", ")?;
        p.write_str("] by ")?;
        crate::op::write_mixed(p, "(", ")", &statics, &parts.dynamic_basis)?;
        p.attr_dict("", &attrs, &[])?;
        write!(p, " : {}", parts.linear_index)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept linearize_index_accept_0 {
            input: r#"func.func @linearize_fold_empty_basis(%arg0: index) -> index {
  %ret = affine.linearize_index [%arg0] by () : index
  return %ret : index
}
"#,
            custom: r#"module {
  func.func @linearize_fold_empty_basis(%arg0: index) -> index {
    %0 = affine.linearize_index [%arg0] by () : index
    return %0 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> index, sym_name = "linearize_fold_empty_basis"}> ({
  ^bb0(%arg0: index):
    %0 = "affine.linearize_index"(%arg0) <{disjoint = false, operandSegmentSizes = array<i32: 1, 0>, static_basis = array<i64>}> : (index) -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linearize_index_accept_1 {
            input: r#"func.func @linearize_fold_only_outer_bound(%arg0: index) -> index {
  %ret = affine.linearize_index [%arg0] by (2) : index
  return %ret : index
}
"#,
            custom: r#"module {
  func.func @linearize_fold_only_outer_bound(%arg0: index) -> index {
    %0 = affine.linearize_index [%arg0] by (2) : index
    return %0 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> index, sym_name = "linearize_fold_only_outer_bound"}> ({
  ^bb0(%arg0: index):
    %0 = "affine.linearize_index"(%arg0) <{disjoint = false, operandSegmentSizes = array<i32: 1, 0>, static_basis = array<i64: 2>}> : (index) -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linearize_index_accept_2 {
            input: r#"func.func @linearize_one_element_basis(%arg0: index, %arg1: index) -> index {
  %ret = affine.linearize_index [%arg0] by (%arg1) : index
  return %ret : index
}
"#,
            custom: r#"module {
  func.func @linearize_one_element_basis(%arg0: index, %arg1: index) -> index {
    %0 = affine.linearize_index [%arg0] by (%arg1) : index
    return %0 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> index, sym_name = "linearize_one_element_basis"}> ({
  ^bb0(%arg0: index, %arg1: index):
    %0 = "affine.linearize_index"(%arg0, %arg1) <{disjoint = false, operandSegmentSizes = array<i32: 1, 1>, static_basis = array<i64: -9223372036854775808>}> : (index, index) -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify linearize_index_reject_verify_3 {
            input: r#"func.func @linearize(%idx: index, %basis0: index, %basis1 :index) -> index {
  %0 = affine.linearize_index [%idx] by (%basis0, %basis1) : index
  return %0 : index
}
"#,
            error: r#"'affine.linearize_index' op should be passed a basis element for each index except possibly the first"#,
        }
        accept linearize_index_cover_0 {
            input: r#"func.func @drop_unit_linearize_vector(%v0: vector<8xindex>, %v1: vector<8xindex>) -> vector<8xindex> {
  %0 = affine.linearize_index disjoint [%v0, %v1] by (4, 1) : vector<8xindex>
  return %0 : vector<8xindex>
}
"#,
            custom: r#"module {
  func.func @drop_unit_linearize_vector(%arg0: vector<8xindex>, %arg1: vector<8xindex>) -> vector<8xindex> {
    %0 = affine.linearize_index disjoint [%arg0, %arg1] by (4, 1) : vector<8xindex>
    return %0 : vector<8xindex>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<8xindex>, vector<8xindex>) -> vector<8xindex>, sym_name = "drop_unit_linearize_vector"}> ({
  ^bb0(%arg0: vector<8xindex>, %arg1: vector<8xindex>):
    %0 = "affine.linearize_index"(%arg0, %arg1) <{disjoint, operandSegmentSizes = array<i32: 2, 0>, static_basis = array<i64: 4, 1>}> : (vector<8xindex>, vector<8xindex>) -> vector<8xindex>
    "func.return"(%0) : (vector<8xindex>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linearize_index_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> index, sym_name = "linearize_fold_empty_basis"}> ({
  ^bb0(%arg0: index):
    %0 = "affine.linearize_index"() <{disjoint = false, operandSegmentSizes = array<i32: 0, 0>, static_basis = array<i64>}> : () -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @linearize_fold_empty_basis(%arg0: index) -> index {
    %0 = affine.linearize_index [] by () : index
    return %0 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> index, sym_name = "linearize_fold_empty_basis"}> ({
  ^bb0(%arg0: index):
    %0 = "affine.linearize_index"() <{disjoint = false, operandSegmentSizes = array<i32: 0, 0>, static_basis = array<i64>}> : () -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
