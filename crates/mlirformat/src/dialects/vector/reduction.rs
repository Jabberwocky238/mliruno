#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.reduction`: reduction operation
///
/// Reduces an 1-D vector "horizontally" into a scalar using the given
/// operation: `add`/`mul`/`minsi`/`minui`/`maxsi`/`maxui`/`and`/`or`/`xor` for
/// integers, and `add`/`mul`/`minnumf`/`maxnumf`/`minimumf`/`maximumf` for
/// floats. Reductions also allow an optional fused accumulator.
///
/// Note that these operations are restricted to 1-D vectors to remain
/// close to the corresponding LLVM intrinsics:
///
/// http://llvm.org/docs/LangRef.html#vector-reduction-intrinsics
///
/// Example:
///
/// ```mlir
/// %1 = vector.reduction <add>, %0 : vector<16xf32> into f32
///
/// %3 = vector.reduction <xor>, %2 : vector<4xi32> into i32
///
/// %4 = vector.reduction <mul>, %0, %1 : vector<16xf32> into f32
/// ```
#[mlir::op(
    "vector.reduction",
    format = "$kind `,` $vector (`,` $acc^)? (`fastmath` `` $fastmath^)? attr-dict `:` type($vector) `into` type($dest)",
    results(dest),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods(
        "kind" = C::DialectCases(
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
        ),
        "fastmath" = C::Dialect("arith.fastmath")
    ),
    types(
        "vector" = Tp::And(&[
            Tp::Vector,
            Tp::Elem(&Tp::Not(&Tp::Int(
                Some(0),
                None
            )))
        ]),
        "acc" = Tp::Not(&Tp::Token),
        "dest" = Tp::Not(&Tp::Token)
    ),
    matches("dest and acc have the same type" = With(
        "dest",
        "acc",
        Xf::Same
    ))
)]
pub struct ReductionOp<'a> {
    #[slot(vector_ty)]
    pub vector: ValueId,
    #[slot(dest)]
    pub acc: Vec<ValueId>,
    #[attr(dialect = "vector.kind")]
    pub kind: Attribute<'a>,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub vector_ty: Type<'a>,
    pub dest: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept reduction_accept_0 {
            input: r#"func.func @reduce_i8(%arg0: vector<16xi8>) -> i8 {
  %0 = vector.reduction <add>, %arg0 : vector<16xi8> into i8
  return %0 : i8
}
"#,
            custom: r#"module {
  func.func @reduce_i8(%arg0: vector<16xi8>) -> i8 {
    %0 = vector.reduction <add>, %arg0 : vector<16xi8> into i8
    return %0 : i8
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<16xi8>) -> i8, sym_name = "reduce_i8"}> ({
  ^bb0(%arg0: vector<16xi8>):
    %0 = "vector.reduction"(%arg0) <{fastmath = #arith.fastmath<none>, kind = #vector.kind<add>}> : (vector<16xi8>) -> i8
    "func.return"(%0) : (i8) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept reduction_accept_1 {
            input: r#"func.func @reduce_0d_f32(%arg0: vector<f32>) -> f32 {
  %0 = vector.reduction <add>, %arg0 : vector<f32> into f32
  return %0 : f32
}
"#,
            custom: r#"module {
  func.func @reduce_0d_f32(%arg0: vector<f32>) -> f32 {
    %0 = vector.reduction <add>, %arg0 : vector<f32> into f32
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<f32>) -> f32, sym_name = "reduce_0d_f32"}> ({
  ^bb0(%arg0: vector<f32>):
    %0 = "vector.reduction"(%arg0) <{fastmath = #arith.fastmath<none>, kind = #vector.kind<add>}> : (vector<f32>) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept reduction_accept_2 {
            input: r#"func.func @vector_reduction(%v : vector<8xf32>) -> f32 {
  %0 = vector.reduction <add>, %v : vector<8xf32> into f32
  return %0 : f32
}
"#,
            custom: r#"module {
  func.func @vector_reduction(%arg0: vector<8xf32>) -> f32 {
    %0 = vector.reduction <add>, %arg0 : vector<8xf32> into f32
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<8xf32>) -> f32, sym_name = "vector_reduction"}> ({
  ^bb0(%arg0: vector<8xf32>):
    %0 = "vector.reduction"(%arg0) <{fastmath = #arith.fastmath<none>, kind = #vector.kind<add>}> : (vector<8xf32>) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept reduction_cover_0 {
            input: r#"func.func @reduction_mul(%v : vector<3xf32>, %s: f32) -> f32 {
  %reduce = vector.reduction <mul>, %v, %s : vector<3xf32> into f32
  return %reduce : f32
}
"#,
            custom: r#"module {
  func.func @reduction_mul(%arg0: vector<3xf32>, %arg1: f32) -> f32 {
    %0 = vector.reduction <mul>, %arg0, %arg1 : vector<3xf32> into f32
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<3xf32>, f32) -> f32, sym_name = "reduction_mul"}> ({
  ^bb0(%arg0: vector<3xf32>, %arg1: f32):
    %0 = "vector.reduction"(%arg0, %arg1) <{fastmath = #arith.fastmath<none>, kind = #vector.kind<mul>}> : (vector<3xf32>, f32) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
