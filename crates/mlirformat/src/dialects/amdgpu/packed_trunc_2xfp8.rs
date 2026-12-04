#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.packed_trunc_2xfp8`: Round two floats into a packed vector of 8-bit floats
///
/// Round the inputs `sourceA` and `sourceB` (which is undefined if not
/// specified) into the low or high word (bottom two or top two) elements
/// of the returned vector, keeping the other two elements of `existing`
/// unchanged if present (or undefined if it was not passed in).
///
/// The reason for this odd signature is that AMD GPUs cannot easily work with
/// sub-registers, and so the conversion intrinsics (which are currently the
/// only way to work with 8-bit float types) take packed vectors of 4 8-bit
/// values.
#[mlir::op("amdgpu.packed_trunc_2xfp8", format = "attr-dict $sourceA `,` ($sourceB^):(`undef`)? `into` ($existing^):(`undef`)? `[` `word` $wordIndex `]` `:` type($sourceA) `to` type($res) (`into` type($existing)^)?", results(res), traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable), effects(), kinds(results = [K::Vector]))]
pub struct PackedTrunc2xFp8Op<'a> {
    #[slot(source_a_ty, name = "sourceA")]
    pub source_a: ValueId,
    #[slot(source_b_ty, name = "sourceB")]
    pub source_b: Vec<ValueId>,
    #[slot(existing_ty)]
    pub existing: Vec<ValueId>,
    #[attr(name = "wordIndex", int = "i32")]
    pub word_index: Attribute<'a>,
    #[dtype(is = f32)]
    pub source_a_ty: Type<'a>,
    #[dtype(is = f32)]
    pub source_b_ty: Type<'a>,
    pub existing_ty: Vec<Type<'a>>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept packed_trunc_2xfp8_upstream {
            input: r#"func.func @packed_trunc(%v: f32) -> vector<4xf8E4M3FN> {
  %ret = amdgpu.packed_trunc_2xfp8 %v, undef into undef[word 0] : f32 to vector<4xf8E4M3FN>
  func.return %ret : vector<4xf8E4M3FN>
}
"#,
            custom: r#"module {
  func.func @packed_trunc(%arg0: f32) -> vector<4xf8E4M3FN> {
    %0 = amdgpu.packed_trunc_2xfp8 %arg0, undef into undef[word 0] : f32 to vector<4xf8E4M3FN>
    return %0 : vector<4xf8E4M3FN>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> vector<4xf8E4M3FN>, sym_name = "packed_trunc"}> ({
  ^bb0(%arg0: f32):
    %0 = "amdgpu.packed_trunc_2xfp8"(%arg0) <{operandSegmentSizes = array<i32: 1, 0, 0>, wordIndex = 0 : i32}> : (f32) -> vector<4xf8E4M3FN>
    "func.return"(%0) : (vector<4xf8E4M3FN>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
