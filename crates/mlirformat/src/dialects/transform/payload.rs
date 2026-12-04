#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.payload`: Optional container for transform payloads
///
/// Contains payload operations on which transforms operate and serves as a
/// storage location for information between multiple transform invocations.
///
/// The operations contained in this payload must satisfy the normal forms specified by the `normal_forms` attribute.
#[mlir::op(
    "transform.payload",
    format = "attr-dict-with-keyword $body",
    traits(
        NoRegionArguments,
        NoTerminator
    )
)]
pub struct PayloadOp<'a> {
    pub normal_forms: Attribute<'a>,
    pub body: RegionId,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept payload_hand {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.payload attributes {normal_forms = []} {
    builtin.module {
    }
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.payload attributes {normal_forms = []} {
    builtin.module {
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.payload"() <{normal_forms = []}> ({
    "builtin.module"() ({
    ^bb0:
    }) : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
