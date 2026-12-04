#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use crate::{AsmNamed, Operation};

/// `smt.bv.constant`: produce a constant bit-vector
///
/// This operation produces an SSA value equal to the bit-vector constant
/// specified by the 'value' attribute.
/// Refer to the `BitVectorAttr` documentation for more information about
/// the semantics of bit-vector constants, their format, and associated sort.
/// The result type always matches the attribute's type.
///
/// Examples:
/// ```mlir
/// %c92_bv8 = smt.bv.constant #smt.bv<92> : !smt.bv<8>
/// %c5_bv4 = smt.bv.constant #smt.bv<5> : !smt.bv<4>
/// ```
#[mlir::op(
    "smt.bv.constant",
    asm_names = names,
    format = "qualified($value) attr-dict",
    results(result),
    types("result" = Tp::Dialect("smt.bv"))
)]
pub struct BVConstantOp<'a> {
    #[attr(dialect = "smt.bv")]
    pub value: Attribute<'a>,
    #[dtype(of = value, strip = "smt.bv")]
    pub result: Type<'a>,
}

/// MLIR's `smt::BVConstantOp::getAsmResultNames`: `%c<value>_bv<width>` (the value as an `APInt`
/// prints, signed)
fn names<'a, O: crate::Registry<'a>>(op: &BVConstantOp<'a>, ssa: &mlircontext::SSA<'a, O>, id: mlircontext::OpId) -> AsmNamed {
    // `#smt.bv<5> : !smt.bv<32>`
    let text = crate::Op::prop(op, "value").as_ref().map(|a| format!("{a}")).unwrap_or_default();
    let value = text.split_once("bv<").and_then(|(_, r)| r.split_once('>')).map(|(v, _)| v.trim());
    let width = text.rsplit_once("bv<").and_then(|(_, r)| r.split_once('>')).and_then(|(w, _)| w.trim().parse::<u32>().ok());
    let name = match (value, width) {
        (Some(v), Some(w)) => {
            let lit = Attribute::Int { lit: crate::Str::Owned(String::from(v)), ty: None };
            format!("c{}_bv{w}", crate::asm_int(&lit, w).unwrap_or_else(|| String::from(v)))
        }
        _ => String::new(),
    };
    vec![Some(name)]
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept bv_constant_doc {
            input: r#"%c92_bv8 = smt.bv.constant #smt.bv<92> : !smt.bv<8>
%c5_bv4 = smt.bv.constant #smt.bv<5> : !smt.bv<4>
"#,
            custom: r#"module {
  %c92_bv8 = smt.bv.constant #smt.bv<92> : !smt.bv<8>
  %c5_bv4 = smt.bv.constant #smt.bv<5> : !smt.bv<4>
}

"#,
            generic: r#""builtin.module"() ({
  %0 = "smt.bv.constant"() <{value = #smt.bv<92> : !smt.bv<8>}> : () -> !smt.bv<8>
  %1 = "smt.bv.constant"() <{value = #smt.bv<5> : !smt.bv<4>}> : () -> !smt.bv<4>
}) : () -> ()

"#,
        }
    }
}
