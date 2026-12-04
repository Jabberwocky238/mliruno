#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.ImageQuerySize`: Query the dimensions of Image, with no level of detail.
///
/// Result Type must be an integer type scalar or vector. The number of
/// components must be:
///
/// 1 for the 1D and Buffer dimensionalities,
///
/// 2 for the 2D, Cube, and Rect dimensionalities,
///
/// 3 for the 3D dimensionality,
///
/// plus 1 more if the image type is arrayed. This vector is filled in with
/// (width [, height] [, elements]) where elements is the number of layers
/// in an image array or the number of cubes in a cube-map array.
///
/// Image must be an object whose type is OpTypeImage. Its Dim operand must
/// be one of those listed under Result Type, above. Additionally, if its
/// Dim is 1D, 2D, 3D, or Cube, it must also have either an MS of 1 or a
/// Sampled of 0 or 2. There is no implicit level-of-detail consumed by this
/// instruction. See OpImageQuerySizeLod for querying images having level of
/// detail. This operation is allowed on an image decorated as NonReadable.
/// See the client API specification for additional image type restrictions.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %3 = spirv.ImageQuerySize %0 : !spirv.image<i32, Dim1D, NoDepth, NonArrayed, SingleSampled, NoSampler, Unknown> -> i32
/// %4 = spirv.ImageQuerySize %1 : !spirv.image<i32, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, Unknown> -> vector<2xi32>
/// %5 = spirv.ImageQuerySize %2 : !spirv.image<i32, Dim2D, NoDepth, Arrayed, SingleSampled, NoSampler, Unknown> -> vector<3xi32>
/// ```
#[mlir::op(
    "spirv.ImageQuerySize",
    format = "$image attr-dict `:` type($image) `->` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "image" = Tp::Dialect("spirv.image"),
        "result" = Tp::Or(&[
            Tp::Int(
                Some(8),
                None
            ),
            Tp::Int(
                Some(16),
                None
            ),
            Tp::Int(
                Some(32),
                None
            ),
            Tp::Int(
                Some(64),
                None
            ),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::FixedVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(8),
                        None
                    ),
                    Tp::Int(
                        Some(16),
                        None
                    ),
                    Tp::Int(
                        Some(32),
                        None
                    ),
                    Tp::Int(
                        Some(64),
                        None
                    )
                ])),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        2
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        3
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        4
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    )
                ])
            ])
        ])
    )
)]
pub struct ImageQuerySizeOp<'a> {
    #[slot(image_ty)]
    pub image: ValueId,
    pub image_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept imagequerysize_accept_0 {
            input: r#"func.func @image_query_size(%arg0 : !spirv.image<f32, Dim1D, NoDepth, NonArrayed, SingleSampled, NoSampler, Unknown>) -> () {
  %0 = spirv.ImageQuerySize %arg0 : !spirv.image<f32, Dim1D, NoDepth, NonArrayed, SingleSampled, NoSampler, Unknown> -> i32
  spirv.Return
}
"#,
            custom: r#"module {
  func.func @image_query_size(%arg0: !spirv.image<f32, Dim1D, NoDepth, NonArrayed, SingleSampled, NoSampler, Unknown>) {
    %0 = spirv.ImageQuerySize %arg0 : !spirv.image<f32, Dim1D, NoDepth, NonArrayed, SingleSampled, NoSampler, Unknown> -> i32
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!spirv.image<f32, Dim1D, NoDepth, NonArrayed, SingleSampled, NoSampler, Unknown>) -> (), sym_name = "image_query_size"}> ({
  ^bb0(%arg0: !spirv.image<f32, Dim1D, NoDepth, NonArrayed, SingleSampled, NoSampler, Unknown>):
    %0 = "spirv.ImageQuerySize"(%arg0) : (!spirv.image<f32, Dim1D, NoDepth, NonArrayed, SingleSampled, NoSampler, Unknown>) -> i32
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
