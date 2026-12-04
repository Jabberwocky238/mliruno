#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.scan`: Scan operation
///
/// Performs an inclusive/exclusive scan on an n-D vector along a single
/// dimension returning an n-D result vector using the given
/// operation (`add`/`mul`/`minsi`/`minui`/`maxsi`/`maxui`/`and`/`or`/`xor` for
/// integers, and `add`/`mul`/`minnumf`/`maxnumf`/`minimumf`/`maximumf` for
/// floats), and a specified value for the initial value. The operator returns
/// the result of scan as well as the result of the last reduction in the scan.
///
/// Example:
///
/// ```mlir
/// %1:2 = vector.scan <add>, %0, %acc {inclusive = false, reduction_dim = 1 : i64} :
///   vector<4x8x16x32xf32>, vector<4x16x32xf32>
/// ```
#[mlir::op(
    "vector.scan",
    format = "$kind `,` $source `,` $initial_value attr-dict `:` type($source) `,` type($initial_value)",
    results(
        dest,
        accumulated_value
    ),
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
        "reduction_dim" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "inclusive" = C::Bool
    ),
    kinds(
        operands = [
            K::Vector,
            K::Vector
        ],
        results = [
            K::Vector,
            K::Vector
        ]
    ),
    types(
        "source" = Tp::And(&[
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
        "initial_value" = Tp::And(&[
            Tp::Vector,
            Tp::Elem(&Tp::Not(&Tp::Int(
                Some(0),
                None
            )))
        ]),
        "dest" = Tp::And(&[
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
        "accumulated_value" = Tp::And(&[
            Tp::Vector,
            Tp::Elem(&Tp::Not(&Tp::Int(
                Some(0),
                None
            )))
        ])
    ),
    matches(
        "all of {source, dest} have same type" = Same(
            What::Type,
            &[
                "source",
                "dest"
            ]
        ),
        "all of {initial_value, accumulated_value} have same type" = Same(
            What::Type,
            &[
                "initial_value",
                "accumulated_value"
            ]
        )
    )
)]
pub struct ScanOp<'a> {
    #[slot(dest)]
    pub source: ValueId,
    #[slot(accumulated_value)]
    pub initial_value: ValueId,
    #[attr(dialect = "vector.kind")]
    pub kind: Attribute<'a>,
    #[attr(int = "i64")]
    pub reduction_dim: Attribute<'a>,
    pub inclusive: Attribute<'a>,
    pub dest: Type<'a>,
    pub accumulated_value: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept scan_accept_0 {
            input: r#"func.func @scan1d_inc(%arg0 : vector<2xi32>, %arg1 : vector<i32>) -> (vector<2xi32>, vector<i32>) {
  %0:2 = vector.scan <add>, %arg0, %arg1 {inclusive = true, reduction_dim = 0} :
    vector<2xi32>, vector<i32>
  return %0#0, %0#1 : vector<2xi32>, vector<i32>
}
"#,
            custom: r#"module {
  func.func @scan1d_inc(%arg0: vector<2xi32>, %arg1: vector<i32>) -> (vector<2xi32>, vector<i32>) {
    %dest, %accumulated_value = vector.scan <add>, %arg0, %arg1 {inclusive = true, reduction_dim = 0 : i64} : vector<2xi32>, vector<i32>
    return %dest, %accumulated_value : vector<2xi32>, vector<i32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2xi32>, vector<i32>) -> (vector<2xi32>, vector<i32>), sym_name = "scan1d_inc"}> ({
  ^bb0(%arg0: vector<2xi32>, %arg1: vector<i32>):
    %0:2 = "vector.scan"(%arg0, %arg1) <{inclusive = true, kind = #vector.kind<add>, reduction_dim = 0 : i64}> : (vector<2xi32>, vector<i32>) -> (vector<2xi32>, vector<i32>)
    "func.return"(%0#0, %0#1) : (vector<2xi32>, vector<i32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept scan_accept_1 {
            input: r#"func.func @scan1d_exc(%arg0 : vector<2xi32>, %arg1 : vector<i32>) -> (vector<2xi32>, vector<i32>) {
  %0:2 = vector.scan <add>, %arg0, %arg1 {inclusive = false, reduction_dim = 0} :
    vector<2xi32>, vector<i32>
  return %0#0, %0#1 : vector<2xi32>, vector<i32>
}
"#,
            custom: r#"module {
  func.func @scan1d_exc(%arg0: vector<2xi32>, %arg1: vector<i32>) -> (vector<2xi32>, vector<i32>) {
    %dest, %accumulated_value = vector.scan <add>, %arg0, %arg1 {inclusive = false, reduction_dim = 0 : i64} : vector<2xi32>, vector<i32>
    return %dest, %accumulated_value : vector<2xi32>, vector<i32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2xi32>, vector<i32>) -> (vector<2xi32>, vector<i32>), sym_name = "scan1d_exc"}> ({
  ^bb0(%arg0: vector<2xi32>, %arg1: vector<i32>):
    %0:2 = "vector.scan"(%arg0, %arg1) <{inclusive = false, kind = #vector.kind<add>, reduction_dim = 0 : i64}> : (vector<2xi32>, vector<i32>) -> (vector<2xi32>, vector<i32>)
    "func.return"(%0#0, %0#1) : (vector<2xi32>, vector<i32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept scan_accept_2 {
            input: r#"func.func @scan1d_inc_scalable(%arg0 : vector<[2]xi32>, %arg1 : vector<i32>) -> (vector<[2]xi32>, vector<i32>) {
  %0:2 = vector.scan <add>, %arg0, %arg1 {inclusive = true, reduction_dim = 0} :
    vector<[2]xi32>, vector<i32>
  return %0#0, %0#1 : vector<[2]xi32>, vector<i32>
}
"#,
            custom: r#"module {
  func.func @scan1d_inc_scalable(%arg0: vector<[2]xi32>, %arg1: vector<i32>) -> (vector<[2]xi32>, vector<i32>) {
    %dest, %accumulated_value = vector.scan <add>, %arg0, %arg1 {inclusive = true, reduction_dim = 0 : i64} : vector<[2]xi32>, vector<i32>
    return %dest, %accumulated_value : vector<[2]xi32>, vector<i32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[2]xi32>, vector<i32>) -> (vector<[2]xi32>, vector<i32>), sym_name = "scan1d_inc_scalable"}> ({
  ^bb0(%arg0: vector<[2]xi32>, %arg1: vector<i32>):
    %0:2 = "vector.scan"(%arg0, %arg1) <{inclusive = true, kind = #vector.kind<add>, reduction_dim = 0 : i64}> : (vector<[2]xi32>, vector<i32>) -> (vector<[2]xi32>, vector<i32>)
    "func.return"(%0#0, %0#1) : (vector<[2]xi32>, vector<i32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
