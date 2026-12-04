#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Mixed-signedness packed dot-product with per-operand sign controls.
/// Computes `res = sum_i a[i]*b[i] + c`. Each lane of `a` is treated as
/// signed when `signA = true`; when `signA = false`, the unsigned lane
/// value is zero-extended into a wider signed integer. `signB` controls
/// the same for `b`. `clamp` controls result clamping.
///
/// These ops correspond to RDNA's unified mixed-sign `v_dot4_i32_iu8`
/// and `v_dot8_i32_iu4` instructions (gfx11+).
///
/// Example:
/// ```mlir
/// %r = rocdl.sudot8 %a, %b, %c
///        {signA = true, signB = false, clamp = true} :
///      (i32, i32, i32) -> i32
/// ```
#[mlir::op(
    "rocdl.sudot8",
    format = "$a `,` $b `,` $c attr-dict `:` functional-type($a $b $c, $res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods(
        "signA" = C::Int {
            width: 1,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "signB" = C::Int {
            width: 1,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "clamp" = C::Int {
            width: 1,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    ),
    kinds(
        operands = [
            K::Integer,
            K::Integer,
            K::Integer
        ],
        results = [K::Integer]
    ),
    types(
        "a" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "b" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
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
pub struct sudot8<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(c_ty)]
    pub c: ValueId,
    #[attr(name = "signA", int = "i1", default = "0")]
    pub sign_a: Option<Attribute<'a>>,
    #[attr(name = "signB", int = "i1", default = "0")]
    pub sign_b: Option<Attribute<'a>>,
    #[attr(int = "i1", default = "0")]
    pub clamp: Option<Attribute<'a>>,
    #[dtype(is = i32)]
    pub a_ty: Type<'a>,
    #[dtype(is = i32)]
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
        accept sudot8_accept_0 {
            input: r#"llvm.func @rocdl_dot_sudot_family(%i32: i32) -> i32 {
  %r0 = rocdl.sudot4 %i32, %i32, %i32 : (i32, i32, i32) -> i32
  %r0a = rocdl.sudot4 %i32, %i32, %i32 {signA = true, signB = false, clamp = false} : (i32, i32, i32) -> i32
  %r0b = rocdl.sudot4 %i32, %i32, %i32 {signA = false, signB = true, clamp = false} : (i32, i32, i32) -> i32
  %r0c = rocdl.sudot4 %i32, %i32, %i32 {signA = true, signB = true, clamp = true} : (i32, i32, i32) -> i32

  %r1 = rocdl.sudot8 %i32, %i32, %i32 : (i32, i32, i32) -> i32
  %r1a = rocdl.sudot8 %i32, %i32, %i32 {signA = true, signB = false, clamp = false} : (i32, i32, i32) -> i32
  %r1b = rocdl.sudot8 %i32, %i32, %i32 {signA = false, signB = true, clamp = false} : (i32, i32, i32) -> i32
  %r1c = rocdl.sudot8 %i32, %i32, %i32 {signA = true, signB = true, clamp = true} : (i32, i32, i32) -> i32

  llvm.return %r0 : i32
}
"#,
            custom: r#"module {
  llvm.func @rocdl_dot_sudot_family(%arg0: i32) -> i32 {
    %0 = rocdl.sudot4 %arg0, %arg0, %arg0 : (i32, i32, i32) -> i32
    %1 = rocdl.sudot4 %arg0, %arg0, %arg0 {signA = true} : (i32, i32, i32) -> i32
    %2 = rocdl.sudot4 %arg0, %arg0, %arg0 {signB = true} : (i32, i32, i32) -> i32
    %3 = rocdl.sudot4 %arg0, %arg0, %arg0 {clamp = true, signA = true, signB = true} : (i32, i32, i32) -> i32
    %4 = rocdl.sudot8 %arg0, %arg0, %arg0 : (i32, i32, i32) -> i32
    %5 = rocdl.sudot8 %arg0, %arg0, %arg0 {signA = true} : (i32, i32, i32) -> i32
    %6 = rocdl.sudot8 %arg0, %arg0, %arg0 {signB = true} : (i32, i32, i32) -> i32
    %7 = rocdl.sudot8 %arg0, %arg0, %arg0 {clamp = true, signA = true, signB = true} : (i32, i32, i32) -> i32
    llvm.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl_dot_sudot_family", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    %0 = "rocdl.sudot4"(%arg0, %arg0, %arg0) <{clamp = false, signA = false, signB = false}> : (i32, i32, i32) -> i32
    %1 = "rocdl.sudot4"(%arg0, %arg0, %arg0) <{clamp = false, signA = true, signB = false}> : (i32, i32, i32) -> i32
    %2 = "rocdl.sudot4"(%arg0, %arg0, %arg0) <{clamp = false, signA = false, signB = true}> : (i32, i32, i32) -> i32
    %3 = "rocdl.sudot4"(%arg0, %arg0, %arg0) <{clamp = true, signA = true, signB = true}> : (i32, i32, i32) -> i32
    %4 = "rocdl.sudot8"(%arg0, %arg0, %arg0) <{clamp = false, signA = false, signB = false}> : (i32, i32, i32) -> i32
    %5 = "rocdl.sudot8"(%arg0, %arg0, %arg0) <{clamp = false, signA = true, signB = false}> : (i32, i32, i32) -> i32
    %6 = "rocdl.sudot8"(%arg0, %arg0, %arg0) <{clamp = false, signA = false, signB = true}> : (i32, i32, i32) -> i32
    %7 = "rocdl.sudot8"(%arg0, %arg0, %arg0) <{clamp = true, signA = true, signB = true}> : (i32, i32, i32) -> i32
    "llvm.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
