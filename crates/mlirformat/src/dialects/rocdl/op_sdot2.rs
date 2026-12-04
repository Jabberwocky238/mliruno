#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Packed intra-lane dot-product with optional result clamping (`clamp`).
/// Computes `res = sum_i a[i]*b[i] + c`, where `a` and `b` hold packed
/// 4/8/16-bit data (for `dot2`,`dot4`,`dot8`).
///
/// Example:
/// ```mlir
/// %r = rocdl.sdot2 %a, %b, %c {clamp = true} :
///      (vector<2xi16>, vector<2xi16>, i32) -> i32
/// ```
#[mlir::op(
    "rocdl.sdot2",
    format = "$a `,` $b `,` $c attr-dict `:` functional-type($a $b $c, $res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("clamp" = C::Int {
        width: 1,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
    kinds(operands = [
        K::Vector,
        K::Vector,
        K::Any
    ]),
    types(
        "a" = Tp::And(&[
            Tp::FixedVector,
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
            Tp::FixedVector,
            Tp::Elem(&Tp::Int(
                Some(16),
                Some(Sign::Signless)
            )),
            Tp::NumElements(
                Cmp::Eq,
                2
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
pub struct sdot2<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(c_ty)]
    pub c: ValueId,
    #[attr(int = "i1", default = "0")]
    pub clamp: Option<Attribute<'a>>,
    #[dtype(is = "vector<2xi16>")]
    pub a_ty: Type<'a>,
    #[dtype(is = "vector<2xi16>")]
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
        accept sdot2_accept_0 {
            input: r#"llvm.func @rocdl_dot_sdot_udot_family(%v2i16: vector<2xi16>, %i32: i32) -> i32 {
  %r0 = rocdl.sdot2 %v2i16, %v2i16, %i32 : (vector<2xi16>, vector<2xi16>, i32) -> i32
  %r0c = rocdl.sdot2 %v2i16, %v2i16, %i32 {clamp = true} : (vector<2xi16>, vector<2xi16>, i32) -> i32

  %r1 = rocdl.udot2 %v2i16, %v2i16, %i32 : (vector<2xi16>, vector<2xi16>, i32) -> i32
  %r1c = rocdl.udot2 %v2i16, %v2i16, %i32 {clamp = true} : (vector<2xi16>, vector<2xi16>, i32) -> i32

  %r2 = rocdl.sdot4 %i32, %i32, %i32 : (i32, i32, i32) -> i32
  %r2c = rocdl.sdot4 %i32, %i32, %i32 {clamp = true} : (i32, i32, i32) -> i32

  %r3 = rocdl.udot4 %i32, %i32, %i32 : (i32, i32, i32) -> i32
  %r3c = rocdl.udot4 %i32, %i32, %i32 {clamp = true} : (i32, i32, i32) -> i32

  %r4 = rocdl.sdot8 %i32, %i32, %i32 : (i32, i32, i32) -> i32
  %r4c = rocdl.sdot8 %i32, %i32, %i32 {clamp = true} : (i32, i32, i32) -> i32

  %r5 = rocdl.udot8 %i32, %i32, %i32 : (i32, i32, i32) -> i32
  %r5c = rocdl.udot8 %i32, %i32, %i32 {clamp = true} : (i32, i32, i32) -> i32

  llvm.return %r0 : i32
}
"#,
            custom: r#"module {
  llvm.func @rocdl_dot_sdot_udot_family(%arg0: vector<2xi16>, %arg1: i32) -> i32 {
    %0 = rocdl.sdot2 %arg0, %arg0, %arg1 : (vector<2xi16>, vector<2xi16>, i32) -> i32
    %1 = rocdl.sdot2 %arg0, %arg0, %arg1 {clamp = true} : (vector<2xi16>, vector<2xi16>, i32) -> i32
    %2 = rocdl.udot2 %arg0, %arg0, %arg1 : (vector<2xi16>, vector<2xi16>, i32) -> i32
    %3 = rocdl.udot2 %arg0, %arg0, %arg1 {clamp = true} : (vector<2xi16>, vector<2xi16>, i32) -> i32
    %4 = rocdl.sdot4 %arg1, %arg1, %arg1 : (i32, i32, i32) -> i32
    %5 = rocdl.sdot4 %arg1, %arg1, %arg1 {clamp = true} : (i32, i32, i32) -> i32
    %6 = rocdl.udot4 %arg1, %arg1, %arg1 : (i32, i32, i32) -> i32
    %7 = rocdl.udot4 %arg1, %arg1, %arg1 {clamp = true} : (i32, i32, i32) -> i32
    %8 = rocdl.sdot8 %arg1, %arg1, %arg1 : (i32, i32, i32) -> i32
    %9 = rocdl.sdot8 %arg1, %arg1, %arg1 {clamp = true} : (i32, i32, i32) -> i32
    %10 = rocdl.udot8 %arg1, %arg1, %arg1 : (i32, i32, i32) -> i32
    %11 = rocdl.udot8 %arg1, %arg1, %arg1 {clamp = true} : (i32, i32, i32) -> i32
    llvm.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (vector<2xi16>, i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl_dot_sdot_udot_family", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xi16>, %arg1: i32):
    %0 = "rocdl.sdot2"(%arg0, %arg0, %arg1) <{clamp = false}> : (vector<2xi16>, vector<2xi16>, i32) -> i32
    %1 = "rocdl.sdot2"(%arg0, %arg0, %arg1) <{clamp = true}> : (vector<2xi16>, vector<2xi16>, i32) -> i32
    %2 = "rocdl.udot2"(%arg0, %arg0, %arg1) <{clamp = false}> : (vector<2xi16>, vector<2xi16>, i32) -> i32
    %3 = "rocdl.udot2"(%arg0, %arg0, %arg1) <{clamp = true}> : (vector<2xi16>, vector<2xi16>, i32) -> i32
    %4 = "rocdl.sdot4"(%arg1, %arg1, %arg1) <{clamp = false}> : (i32, i32, i32) -> i32
    %5 = "rocdl.sdot4"(%arg1, %arg1, %arg1) <{clamp = true}> : (i32, i32, i32) -> i32
    %6 = "rocdl.udot4"(%arg1, %arg1, %arg1) <{clamp = false}> : (i32, i32, i32) -> i32
    %7 = "rocdl.udot4"(%arg1, %arg1, %arg1) <{clamp = true}> : (i32, i32, i32) -> i32
    %8 = "rocdl.sdot8"(%arg1, %arg1, %arg1) <{clamp = false}> : (i32, i32, i32) -> i32
    %9 = "rocdl.sdot8"(%arg1, %arg1, %arg1) <{clamp = true}> : (i32, i32, i32) -> i32
    %10 = "rocdl.udot8"(%arg1, %arg1, %arg1) <{clamp = false}> : (i32, i32, i32) -> i32
    %11 = "rocdl.udot8"(%arg1, %arg1, %arg1) <{clamp = true}> : (i32, i32, i32) -> i32
    "llvm.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
