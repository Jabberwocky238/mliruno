#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.dot.accumulate.2way`: Two-way 16-bit to 8-bit dot product-accumulate instruction
///
/// Performs a two-way 16-bit to 8-bit dot-product which is accumulated in a
/// 32-bit result.
/// Operand `a` is a vector of two 16-bit elements and operand `b` a vector
/// of four 8-bit elements between which the dot product is computed.
///
/// The `a_type` and `b_type` attributes specify the type of the elements in `a`
/// and `b` respectively.
/// If `a_type` or `b_type` is `s`, then the elements in the corresponding
/// vector are sign-extended to 32-bit before the dot product is computed.
/// If `a_type` or `b_type` is `u`, then the elements in the corresponding
/// vector are zero-extended to 32-bit instead.
///
/// The `b_hi` boolean attribute specifies which two bytes of `b` are used for
/// the dot product. If `b_hi` is true, then the dot product is computed
/// between  `a` and elements at indices 2 and 3 of `b`. If `b_hi` is false,
/// then the dot product is computed between `a` and elements at indices 0 and
/// 1 of `b`.
///
/// Operand `c` is a 32-bit integer to which the result is accumulated. It is
/// treated as holding a signed integer if any of `a_type` or `b_type` is
/// signed.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#integer-arithmetic-instructions-dp2a)
#[mlir::op(
    "nvvm.dot.accumulate.2way",
    format = "$a $a_type `,` $b $b_type `,` $c attr-dict `:` type($a) `,` type($b)",
    results(res),
    ods(
        "a_type" = C::DialectCases(
            "nvvm.dot_accumulate_type",
            Pick::OneOf(&[
                "signed",
                "unsigned"
            ])
        ),
        "b_type" = C::DialectCases(
            "nvvm.dot_accumulate_type",
            Pick::OneOf(&[
                "signed",
                "unsigned"
            ])
        ),
        "b_hi" = C::Bool
    ),
    kinds(
        operands = [
            K::Vector,
            K::Vector,
            K::Integer
        ],
        results = [K::Integer]
    ),
    types(
        "a" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Int(
                Some(16),
                Some(Sign::Signless)
            )),
            Tp::NumElements(
                Cmp::Eq,
                2
            )
        ]),
        "b" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Int(
                Some(8),
                Some(Sign::Signless)
            )),
            Tp::NumElements(
                Cmp::Eq,
                4
            )
        ]),
        "c" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "res" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    )
)]
pub struct DotAccumulate2WayOp<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(c_ty)]
    pub c: ValueId,
    #[attr(dialect = "nvvm.dot_accumulate_type")]
    pub a_type: Attribute<'a>,
    #[attr(dialect = "nvvm.dot_accumulate_type")]
    pub b_type: Attribute<'a>,
    pub b_hi: Attribute<'a>,
    pub a_ty: Type<'a>,
    pub b_ty: Type<'a>,
    #[dtype(is = i32)]
    pub c_ty: Type<'a>,
    #[dtype(is = i32)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept dot_accumulate_2way_accept_0 {
            input: r#"llvm.func @nvvm_dot_accumulate_2way(%a: vector<2xi16>, %b: vector<4xi8>, %c: i32) {
  %0 = nvvm.dot.accumulate.2way %a <unsigned>, %b <unsigned>, %c {b_hi = false} : vector<2xi16>, vector<4xi8>
  %1 = nvvm.dot.accumulate.2way %a <unsigned>, %b <unsigned>, %c {b_hi = true}: vector<2xi16>, vector<4xi8>
  %2 = nvvm.dot.accumulate.2way %a <signed>, %b <unsigned>, %c {b_hi = false}: vector<2xi16>, vector<4xi8>
  %3 = nvvm.dot.accumulate.2way %a <signed>, %b <unsigned>, %c {b_hi = true}: vector<2xi16>, vector<4xi8>
  %4 = nvvm.dot.accumulate.2way %a <unsigned>, %b <signed>, %c {b_hi = false}: vector<2xi16>, vector<4xi8>
  %5 = nvvm.dot.accumulate.2way %a <unsigned>, %b <signed>, %c {b_hi = true}: vector<2xi16>, vector<4xi8>
  %6 = nvvm.dot.accumulate.2way %a <signed>, %b <signed>, %c {b_hi = false}: vector<2xi16>, vector<4xi8>
  %7 = nvvm.dot.accumulate.2way %a <signed>, %b <signed>, %c {b_hi = true}: vector<2xi16>, vector<4xi8>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_dot_accumulate_2way(%arg0: vector<2xi16>, %arg1: vector<4xi8>, %arg2: i32) {
    %0 = nvvm.dot.accumulate.2way %arg0 <unsigned>, %arg1 <unsigned>, %arg2 {b_hi = false} : vector<2xi16>, vector<4xi8>
    %1 = nvvm.dot.accumulate.2way %arg0 <unsigned>, %arg1 <unsigned>, %arg2 {b_hi = true} : vector<2xi16>, vector<4xi8>
    %2 = nvvm.dot.accumulate.2way %arg0 <signed>, %arg1 <unsigned>, %arg2 {b_hi = false} : vector<2xi16>, vector<4xi8>
    %3 = nvvm.dot.accumulate.2way %arg0 <signed>, %arg1 <unsigned>, %arg2 {b_hi = true} : vector<2xi16>, vector<4xi8>
    %4 = nvvm.dot.accumulate.2way %arg0 <unsigned>, %arg1 <signed>, %arg2 {b_hi = false} : vector<2xi16>, vector<4xi8>
    %5 = nvvm.dot.accumulate.2way %arg0 <unsigned>, %arg1 <signed>, %arg2 {b_hi = true} : vector<2xi16>, vector<4xi8>
    %6 = nvvm.dot.accumulate.2way %arg0 <signed>, %arg1 <signed>, %arg2 {b_hi = false} : vector<2xi16>, vector<4xi8>
    %7 = nvvm.dot.accumulate.2way %arg0 <signed>, %arg1 <signed>, %arg2 {b_hi = true} : vector<2xi16>, vector<4xi8>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xi16>, vector<4xi8>, i32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_dot_accumulate_2way", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xi16>, %arg1: vector<4xi8>, %arg2: i32):
    %0 = "nvvm.dot.accumulate.2way"(%arg0, %arg1, %arg2) <{a_type = #nvvm.dot_accumulate_type<unsigned>, b_hi = false, b_type = #nvvm.dot_accumulate_type<unsigned>}> : (vector<2xi16>, vector<4xi8>, i32) -> i32
    %1 = "nvvm.dot.accumulate.2way"(%arg0, %arg1, %arg2) <{a_type = #nvvm.dot_accumulate_type<unsigned>, b_hi = true, b_type = #nvvm.dot_accumulate_type<unsigned>}> : (vector<2xi16>, vector<4xi8>, i32) -> i32
    %2 = "nvvm.dot.accumulate.2way"(%arg0, %arg1, %arg2) <{a_type = #nvvm.dot_accumulate_type<signed>, b_hi = false, b_type = #nvvm.dot_accumulate_type<unsigned>}> : (vector<2xi16>, vector<4xi8>, i32) -> i32
    %3 = "nvvm.dot.accumulate.2way"(%arg0, %arg1, %arg2) <{a_type = #nvvm.dot_accumulate_type<signed>, b_hi = true, b_type = #nvvm.dot_accumulate_type<unsigned>}> : (vector<2xi16>, vector<4xi8>, i32) -> i32
    %4 = "nvvm.dot.accumulate.2way"(%arg0, %arg1, %arg2) <{a_type = #nvvm.dot_accumulate_type<unsigned>, b_hi = false, b_type = #nvvm.dot_accumulate_type<signed>}> : (vector<2xi16>, vector<4xi8>, i32) -> i32
    %5 = "nvvm.dot.accumulate.2way"(%arg0, %arg1, %arg2) <{a_type = #nvvm.dot_accumulate_type<unsigned>, b_hi = true, b_type = #nvvm.dot_accumulate_type<signed>}> : (vector<2xi16>, vector<4xi8>, i32) -> i32
    %6 = "nvvm.dot.accumulate.2way"(%arg0, %arg1, %arg2) <{a_type = #nvvm.dot_accumulate_type<signed>, b_hi = false, b_type = #nvvm.dot_accumulate_type<signed>}> : (vector<2xi16>, vector<4xi8>, i32) -> i32
    %7 = "nvvm.dot.accumulate.2way"(%arg0, %arg1, %arg2) <{a_type = #nvvm.dot_accumulate_type<signed>, b_hi = true, b_type = #nvvm.dot_accumulate_type<signed>}> : (vector<2xi16>, vector<4xi8>, i32) -> i32
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
