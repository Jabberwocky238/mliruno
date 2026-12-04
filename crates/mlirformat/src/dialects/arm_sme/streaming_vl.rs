#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sme.streaming_vl`: Query the streaming vector length
///
/// This operation returns the streaming vector length (SVL) for a given type
/// size. Unlike `vector.vscale` the value returned is invariant to the
/// streaming mode.
///
/// Example:
/// ```mlir
/// // Streaming vector length in:
/// // - bytes (8-bit, SVL.B)
/// %svl_b = arm_sme.streaming_vl <byte>
/// // - half words (16-bit, SVL.H)
/// %svl_h = arm_sme.streaming_vl <half>
/// // - words (32-bit, SVL.W)
/// %svl_w = arm_sme.streaming_vl <word>
/// // - double words (64-bit, SVL.D)
/// %svl_d = arm_sme.streaming_vl <double>
/// ```
#[mlir::op(
    "arm_sme.streaming_vl",
    format = "$type_size attr-dict",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("type_size" = C::DialectCases(
        "arm_sme.type_size",
        Pick::OneOf(&[
            "byte",
            "half",
            "word",
            "double"
        ])
    )),
    kinds(results = [K::Index])
)]
pub struct StreamingVLOp<'a> {
    #[attr(dialect = "arm_sme.type_size")]
    pub type_size: Attribute<'a>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept streaming_vl_accept_0 {
            input: r#"func.func @arm_sme_streaming_vl_bytes() -> index {
  %svl_b = arm_sme.streaming_vl <byte>
  return %svl_b : index
}
"#,
            custom: r#"module {
  func.func @arm_sme_streaming_vl_bytes() -> index {
    %0 = arm_sme.streaming_vl <byte>
    return %0 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> index, sym_name = "arm_sme_streaming_vl_bytes"}> ({
    %0 = "arm_sme.streaming_vl"() <{type_size = #arm_sme.type_size<byte>}> : () -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept streaming_vl_accept_1 {
            input: r#"func.func @arm_sme_streaming_vl_words() -> index {
  %svl_w = arm_sme.streaming_vl <word>
  return %svl_w : index
}
"#,
            custom: r#"module {
  func.func @arm_sme_streaming_vl_words() -> index {
    %0 = arm_sme.streaming_vl <word>
    return %0 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> index, sym_name = "arm_sme_streaming_vl_words"}> ({
    %0 = "arm_sme.streaming_vl"() <{type_size = #arm_sme.type_size<word>}> : () -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept streaming_vl_accept_2 {
            input: r#"func.func @arm_sme_streaming_vl_half_words() -> index {
  %svl_h = arm_sme.streaming_vl <half>
  return %svl_h : index
}
"#,
            custom: r#"module {
  func.func @arm_sme_streaming_vl_half_words() -> index {
    %0 = arm_sme.streaming_vl <half>
    return %0 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> index, sym_name = "arm_sme_streaming_vl_half_words"}> ({
    %0 = "arm_sme.streaming_vl"() <{type_size = #arm_sme.type_size<half>}> : () -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
