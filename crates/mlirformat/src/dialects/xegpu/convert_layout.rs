#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xegpu.convert_layout`: Convert the layout of the input operand
///
/// `convert_layout` redistribute data across subgroups and/or lanes from the `input_layout` to
/// the `target_layout`. Both `input_layout` and `target_layout` must correspond to the same programming
/// scope, such as workgroup level (wg) or subgroup level (sg) code. This operation is not valid once
/// the IR is lowered to WI level because that is the end result of all distributions.
///
/// This operation serves as an anchor through which users assign a layout attribute
/// to govern computation distribution.
///
/// Arguments:
/// - `source`: The input vector whose data is to be redistributed. The source and
/// result types must match.
/// - `input_layout`: The layout attribute describing the current distribution of `source`
/// across subgroups and/or lanes.
/// - `target_layout`: The layout attribute describing the desired distribution of the result
/// across subgroups and/or lanes.
///
/// Example (Subgroup level):
/// ```mlir
///     %coop_a = xegpu.convert_layout %a <{
///           input_layout = #xegpu.layout<sg_layout = [8, 8], sg_data = [16, 128]>,
///           target_layout = #xegpu.layout<sg_layout = [8, 8], sg_data = [16, 16]>}>
///       : vector<128x128xf16>
/// ```
#[mlir::op(
    "xegpu.convert_layout",
    format = "$source prop-dict attr-dict `:` type($source)",
    results(result),
    effects(
        read(op),
        write(op)
    ),
    types(
        "source" = Tp::Or(&[
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(1),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(4),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(8),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(16),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(32),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(64),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(1),
                        Some(Sign::Signed)
                    ),
                    Tp::Int(
                        Some(8),
                        Some(Sign::Signed)
                    ),
                    Tp::Int(
                        Some(16),
                        Some(Sign::Signed)
                    ),
                    Tp::Int(
                        Some(32),
                        Some(Sign::Signed)
                    ),
                    Tp::Int(
                        Some(64),
                        Some(Sign::Signed)
                    ),
                    Tp::Int(
                        Some(1),
                        Some(Sign::Unsigned)
                    ),
                    Tp::Int(
                        Some(8),
                        Some(Sign::Unsigned)
                    ),
                    Tp::Int(
                        Some(16),
                        Some(Sign::Unsigned)
                    ),
                    Tp::Int(
                        Some(32),
                        Some(Sign::Unsigned)
                    ),
                    Tp::Int(
                        Some(64),
                        Some(Sign::Unsigned)
                    ),
                    Tp::Float(FloatKind::F4E2M1FN),
                    Tp::Float(FloatKind::F8E4M3FN),
                    Tp::Float(FloatKind::F8E5M2),
                    Tp::Float(FloatKind::F8E8M0FNU),
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::F32),
                    Tp::Float(FloatKind::F64),
                    Tp::Float(FloatKind::BF16),
                    Tp::Float(FloatKind::TF32),
                    Tp::Index
                ])),
                Tp::Or(&[
                    Tp::Rank(
                        Cmp::Eq,
                        1
                    ),
                    Tp::Rank(
                        Cmp::Eq,
                        2
                    ),
                    Tp::Rank(
                        Cmp::Eq,
                        3
                    ),
                    Tp::Rank(
                        Cmp::Eq,
                        4
                    ),
                    Tp::Rank(
                        Cmp::Eq,
                        5
                    ),
                    Tp::Rank(
                        Cmp::Eq,
                        6
                    ),
                    Tp::Rank(
                        Cmp::Eq,
                        7
                    ),
                    Tp::Rank(
                        Cmp::Eq,
                        8
                    )
                ])
            ]),
            Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(4),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(8),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(16),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(1),
                Some(Sign::Signed)
            ),
            Tp::Int(
                Some(8),
                Some(Sign::Signed)
            ),
            Tp::Int(
                Some(16),
                Some(Sign::Signed)
            ),
            Tp::Int(
                Some(32),
                Some(Sign::Signed)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signed)
            ),
            Tp::Int(
                Some(1),
                Some(Sign::Unsigned)
            ),
            Tp::Int(
                Some(8),
                Some(Sign::Unsigned)
            ),
            Tp::Int(
                Some(16),
                Some(Sign::Unsigned)
            ),
            Tp::Int(
                Some(32),
                Some(Sign::Unsigned)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Unsigned)
            ),
            Tp::Float(FloatKind::F4E2M1FN),
            Tp::Float(FloatKind::F8E4M3FN),
            Tp::Float(FloatKind::F8E5M2),
            Tp::Float(FloatKind::F8E8M0FNU),
            Tp::Float(FloatKind::F16),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64),
            Tp::Float(FloatKind::BF16),
            Tp::Float(FloatKind::TF32)
        ]),
        "result" = Tp::Or(&[
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(1),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(4),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(8),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(16),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(32),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(64),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(1),
                        Some(Sign::Signed)
                    ),
                    Tp::Int(
                        Some(8),
                        Some(Sign::Signed)
                    ),
                    Tp::Int(
                        Some(16),
                        Some(Sign::Signed)
                    ),
                    Tp::Int(
                        Some(32),
                        Some(Sign::Signed)
                    ),
                    Tp::Int(
                        Some(64),
                        Some(Sign::Signed)
                    ),
                    Tp::Int(
                        Some(1),
                        Some(Sign::Unsigned)
                    ),
                    Tp::Int(
                        Some(8),
                        Some(Sign::Unsigned)
                    ),
                    Tp::Int(
                        Some(16),
                        Some(Sign::Unsigned)
                    ),
                    Tp::Int(
                        Some(32),
                        Some(Sign::Unsigned)
                    ),
                    Tp::Int(
                        Some(64),
                        Some(Sign::Unsigned)
                    ),
                    Tp::Float(FloatKind::F4E2M1FN),
                    Tp::Float(FloatKind::F8E4M3FN),
                    Tp::Float(FloatKind::F8E5M2),
                    Tp::Float(FloatKind::F8E8M0FNU),
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::F32),
                    Tp::Float(FloatKind::F64),
                    Tp::Float(FloatKind::BF16),
                    Tp::Float(FloatKind::TF32),
                    Tp::Index
                ])),
                Tp::Or(&[
                    Tp::Rank(
                        Cmp::Eq,
                        1
                    ),
                    Tp::Rank(
                        Cmp::Eq,
                        2
                    ),
                    Tp::Rank(
                        Cmp::Eq,
                        3
                    ),
                    Tp::Rank(
                        Cmp::Eq,
                        4
                    ),
                    Tp::Rank(
                        Cmp::Eq,
                        5
                    ),
                    Tp::Rank(
                        Cmp::Eq,
                        6
                    ),
                    Tp::Rank(
                        Cmp::Eq,
                        7
                    ),
                    Tp::Rank(
                        Cmp::Eq,
                        8
                    )
                ])
            ]),
            Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(4),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(8),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(16),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(1),
                Some(Sign::Signed)
            ),
            Tp::Int(
                Some(8),
                Some(Sign::Signed)
            ),
            Tp::Int(
                Some(16),
                Some(Sign::Signed)
            ),
            Tp::Int(
                Some(32),
                Some(Sign::Signed)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signed)
            ),
            Tp::Int(
                Some(1),
                Some(Sign::Unsigned)
            ),
            Tp::Int(
                Some(8),
                Some(Sign::Unsigned)
            ),
            Tp::Int(
                Some(16),
                Some(Sign::Unsigned)
            ),
            Tp::Int(
                Some(32),
                Some(Sign::Unsigned)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Unsigned)
            ),
            Tp::Float(FloatKind::F4E2M1FN),
            Tp::Float(FloatKind::F8E4M3FN),
            Tp::Float(FloatKind::F8E5M2),
            Tp::Float(FloatKind::F8E8M0FNU),
            Tp::Float(FloatKind::F16),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64),
            Tp::Float(FloatKind::BF16),
            Tp::Float(FloatKind::TF32)
        ])
    ),
    matches("all of {source, result} have same type" = Same(
        What::Type,
        &[
            "source",
            "result"
        ]
    ))
)]
pub struct ConvertLayoutOp<'a> {
    #[slot(result)]
    pub source: ValueId,
    pub input_layout: Attribute<'a>,
    pub target_layout: Attribute<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept convert_layout_accept_0 {
            input: r#"gpu.module @test_kernel {
  gpu.func @convert_layout_drop_slice_inst_data_to_null(%arg0: vector<1xf32>) -> vector<1xf32> {
    %0 = xegpu.convert_layout %arg0 <{input_layout = #xegpu.layout<inst_data = [1]>, target_layout = #xegpu.slice<#xegpu.layout<inst_data = [1, 1, 16]>, dims = [1, 2]>}> : vector<1xf32>
    gpu.return %0 : vector<1xf32>
  }
}
"#,
            custom: r#"module {
  gpu.module @test_kernel {
    gpu.func @convert_layout_drop_slice_inst_data_to_null(%arg0: vector<1xf32>) -> vector<1xf32> {
      %0 = xegpu.convert_layout %arg0 <{input_layout = #xegpu.layout<inst_data = [1]>, target_layout = #xegpu.slice<#xegpu.layout<inst_data = [1, 1, 16]>, dims = [1, 2]>}> : vector<1xf32>
      gpu.return %0 : vector<1xf32>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_kernel"}> ({
    "gpu.func"() <{function_type = (vector<1xf32>) -> vector<1xf32>}> ({
    ^bb0(%arg0: vector<1xf32>):
      %0 = "xegpu.convert_layout"(%arg0) <{input_layout = #xegpu.layout<inst_data = [1]>, target_layout = #xegpu.slice<#xegpu.layout<inst_data = [1, 1, 16]>, dims = [1, 2]>}> : (vector<1xf32>) -> vector<1xf32>
      "gpu.return"(%0) : (vector<1xf32>) -> ()
    }) {sym_name = "convert_layout_drop_slice_inst_data_to_null"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept convert_layout_accept_1 {
            input: r#"gpu.module @xevm_module {
gpu.func @constant_wrap_around_dim() {
  %0 = arith.constant dense<1.0> : vector<16x1xf16>
  %cl0 = xegpu.convert_layout %0
    <{
      input_layout = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>,
      target_layout = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>
    }> : vector<16x1xf16>
  gpu.return
}
}
"#,
            custom: r#"module {
  gpu.module @xevm_module {
    gpu.func @constant_wrap_around_dim() {
      %cst = arith.constant dense<1.000000e+00> : vector<16x1xf16>
      %0 = xegpu.convert_layout %cst <{input_layout = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>, target_layout = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>}> : vector<16x1xf16>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "xevm_module"}> ({
    "gpu.func"() <{function_type = () -> ()}> ({
      %0 = "arith.constant"() <{value = dense<1.000000e+00> : vector<16x1xf16>}> : () -> vector<16x1xf16>
      %1 = "xegpu.convert_layout"(%0) <{input_layout = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>, target_layout = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>}> : (vector<16x1xf16>) -> vector<16x1xf16>
      "gpu.return"() : () -> ()
    }) {sym_name = "constant_wrap_around_dim"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept convert_layout_accept_2 {
            input: r#"gpu.module @xevm_module {
gpu.func @vector_step_slice_multi_dist() {
  %0 = vector.step : vector<16xindex>
  %cl0 = xegpu.convert_layout %0
    <{
      input_layout = #xegpu.slice<#xegpu.layout<lane_layout = [2, 4, 2], lane_data = [1, 2, 1]>, dims = [0, 2]>,
      target_layout = #xegpu.slice<#xegpu.layout<lane_layout = [2, 4, 2], lane_data = [1, 2, 1]>, dims = [0, 2]>
    }> : vector<16xindex>
  gpu.return
}
}
"#,
            custom: r#"module {
  gpu.module @xevm_module {
    gpu.func @vector_step_slice_multi_dist() {
      %0 = vector.step : vector<16xindex>
      %1 = xegpu.convert_layout %0 <{input_layout = #xegpu.slice<#xegpu.layout<lane_layout = [2, 4, 2], lane_data = [1, 2, 1]>, dims = [0, 2]>, target_layout = #xegpu.slice<#xegpu.layout<lane_layout = [2, 4, 2], lane_data = [1, 2, 1]>, dims = [0, 2]>}> : vector<16xindex>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "xevm_module"}> ({
    "gpu.func"() <{function_type = () -> ()}> ({
      %0 = "vector.step"() : () -> vector<16xindex>
      %1 = "xegpu.convert_layout"(%0) <{input_layout = #xegpu.slice<#xegpu.layout<lane_layout = [2, 4, 2], lane_data = [1, 2, 1]>, dims = [0, 2]>, target_layout = #xegpu.slice<#xegpu.layout<lane_layout = [2, 4, 2], lane_data = [1, 2, 1]>, dims = [0, 2]>}> : (vector<16xindex>) -> vector<16xindex>
      "gpu.return"() : () -> ()
    }) {sym_name = "vector_step_slice_multi_dist"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify convert_layout_reject_verify_3 {
            input: r#"func.func @convert_layout_unmatch(%a: vector<32x64xf16>) {
  %2 = xegpu.convert_layout %a <{input_layout = #xegpu.layout<sg_layout = [2, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>,
                                target_layout = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>}> : vector<32x64xf16>
  gpu.return
}
"#,
            error: r#"'xegpu.convert_layout' op expected input layout and target layout be WgLayout or SgLayout at the same time."#,
        }
    }
}
