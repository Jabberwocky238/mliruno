//! The `quant` dialect, as upstream's `QuantOps.td` define it.

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use mlirformat::mlir;
use mlirformat::Attribute;
use mlirformat::BlockId;
use mlirformat::RegionId;
use mlirformat::Str;
use mlirformat::Type;
use mlirformat::ValueId;
use mlirformat::__Vec as Vec;

mod dcast;
pub use dcast::*;
mod qcast;
pub use qcast::*;
mod scast;
pub use scast::*;

/// The `quant` dialect.
#[mlir::dialect(
    "quant",
    ops = [
        DequantizeCastOp<'a>,
        QuantizeCastOp<'a>,
        StorageCastOp<'a>
    ],
    verifier
)]
pub enum QuantDialect<'a> {}

// the dialect's verification rules (registered with the dialect by MlirOpt::upstream)
mod _verify;
pub(crate) use _verify::Quant;

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept quant_combined_0 {
            input: r#"!qalias = !quant.uniform<u8:f32:{0:1,1:2},
    {{2.000000e+02:120,9.987200e-01:127}, {2.000000e+02,9.987200e-01}}>
func.func @sub_channel_quantization(%arg0: tensor<2x4xi8>) -> tensor<2x4xi8> {
  %0 = quant.scast %arg0 : tensor<2x4xi8> to tensor<2x4x!qalias>
  %1 = quant.dcast %0 : tensor<2x4x!qalias> to tensor<2x4xf32>
  %2 = quant.qcast %1 : tensor<2x4xf32> to tensor<2x4x!qalias>
  %3 = quant.scast %2 : tensor<2x4x!qalias> to tensor<2x4xi8>
  return %3 : tensor<2x4xi8>
}
"#,
            custom: r#"module {
  func.func @sub_channel_quantization(%arg0: tensor<2x4xi8>) -> tensor<2x4xi8> {
    %0 = quant.scast %arg0 : tensor<2x4xi8> to tensor<2x4x!quant.uniform<u8:f32:{0:1, 1:2}, {{2.000000e+02:120, 0.99871999:127}, {2.000000e+02, 0.99871999}}>>
    %1 = quant.dcast %0 : tensor<2x4x!quant.uniform<u8:f32:{0:1, 1:2}, {{2.000000e+02:120, 0.99871999:127}, {2.000000e+02, 0.99871999}}>> to tensor<2x4xf32>
    %2 = quant.qcast %1 : tensor<2x4xf32> to tensor<2x4x!quant.uniform<u8:f32:{0:1, 1:2}, {{2.000000e+02:120, 0.99871999:127}, {2.000000e+02, 0.99871999}}>>
    %3 = quant.scast %2 : tensor<2x4x!quant.uniform<u8:f32:{0:1, 1:2}, {{2.000000e+02:120, 0.99871999:127}, {2.000000e+02, 0.99871999}}>> to tensor<2x4xi8>
    return %3 : tensor<2x4xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<2x4xi8>) -> tensor<2x4xi8>, sym_name = "sub_channel_quantization"}> ({
  ^bb0(%arg0: tensor<2x4xi8>):
    %0 = "quant.scast"(%arg0) : (tensor<2x4xi8>) -> tensor<2x4x!quant.uniform<u8:f32:{0:1, 1:2}, {{2.000000e+02:120, 0.99871999:127}, {2.000000e+02, 0.99871999}}>>
    %1 = "quant.dcast"(%0) : (tensor<2x4x!quant.uniform<u8:f32:{0:1, 1:2}, {{2.000000e+02:120, 0.99871999:127}, {2.000000e+02, 0.99871999}}>>) -> tensor<2x4xf32>
    %2 = "quant.qcast"(%1) : (tensor<2x4xf32>) -> tensor<2x4x!quant.uniform<u8:f32:{0:1, 1:2}, {{2.000000e+02:120, 0.99871999:127}, {2.000000e+02, 0.99871999}}>>
    %3 = "quant.scast"(%2) : (tensor<2x4x!quant.uniform<u8:f32:{0:1, 1:2}, {{2.000000e+02:120, 0.99871999:127}, {2.000000e+02, 0.99871999}}>>) -> tensor<2x4xi8>
    "func.return"(%3) : (tensor<2x4xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept quant_combined_1 {
            input: r#"!qalias = !quant.uniform<i8:f32, 2.0:10>

func.func @inner_dcast_inlinable(%arg0: !qalias) -> f32 {
  %0 = quant.dcast %arg0 : !qalias to f32
  return %0 : f32
}

func.func @test_inline_dcast(%v: !qalias) -> f32 {
  %0 = call @inner_dcast_inlinable(%v) : (!qalias) -> f32
  return %0 : f32
}



func.func @inner_qcast_inlinable(%v: f32) -> !qalias {
  %1 = quant.qcast %v : f32 to !qalias
  return %1 : !qalias
}

func.func @test_inline_qcast(%v: f32) -> !qalias {
  %0 = call @inner_qcast_inlinable(%v) : (f32) -> !qalias
  return %0 : !qalias
}

func.func @inner_scast_inlinable(%v: i8) -> !qalias {
  %1 = quant.scast %v : i8 to !qalias
  return %1 : !qalias
}

func.func @test_inline_scast(%v: i8) -> !qalias {
  %0 = call @inner_scast_inlinable(%v) : (i8) -> !qalias
  return %0 : !qalias
}
"#,
            custom: r#"module {
  func.func @inner_dcast_inlinable(%arg0: !quant.uniform<i8:f32, 2.000000e+00:10>) -> f32 {
    %0 = quant.dcast %arg0 : !quant.uniform<i8:f32, 2.000000e+00:10> to f32
    return %0 : f32
  }
  func.func @test_inline_dcast(%arg0: !quant.uniform<i8:f32, 2.000000e+00:10>) -> f32 {
    %0 = call @inner_dcast_inlinable(%arg0) : (!quant.uniform<i8:f32, 2.000000e+00:10>) -> f32
    return %0 : f32
  }
  func.func @inner_qcast_inlinable(%arg0: f32) -> !quant.uniform<i8:f32, 2.000000e+00:10> {
    %0 = quant.qcast %arg0 : f32 to !quant.uniform<i8:f32, 2.000000e+00:10>
    return %0 : !quant.uniform<i8:f32, 2.000000e+00:10>
  }
  func.func @test_inline_qcast(%arg0: f32) -> !quant.uniform<i8:f32, 2.000000e+00:10> {
    %0 = call @inner_qcast_inlinable(%arg0) : (f32) -> !quant.uniform<i8:f32, 2.000000e+00:10>
    return %0 : !quant.uniform<i8:f32, 2.000000e+00:10>
  }
  func.func @inner_scast_inlinable(%arg0: i8) -> !quant.uniform<i8:f32, 2.000000e+00:10> {
    %0 = quant.scast %arg0 : i8 to !quant.uniform<i8:f32, 2.000000e+00:10>
    return %0 : !quant.uniform<i8:f32, 2.000000e+00:10>
  }
  func.func @test_inline_scast(%arg0: i8) -> !quant.uniform<i8:f32, 2.000000e+00:10> {
    %0 = call @inner_scast_inlinable(%arg0) : (i8) -> !quant.uniform<i8:f32, 2.000000e+00:10>
    return %0 : !quant.uniform<i8:f32, 2.000000e+00:10>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!quant.uniform<i8:f32, 2.000000e+00:10>) -> f32, sym_name = "inner_dcast_inlinable"}> ({
  ^bb0(%arg5: !quant.uniform<i8:f32, 2.000000e+00:10>):
    %5 = "quant.dcast"(%arg5) : (!quant.uniform<i8:f32, 2.000000e+00:10>) -> f32
    "func.return"(%5) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!quant.uniform<i8:f32, 2.000000e+00:10>) -> f32, sym_name = "test_inline_dcast"}> ({
  ^bb0(%arg4: !quant.uniform<i8:f32, 2.000000e+00:10>):
    %4 = "func.call"(%arg4) <{callee = @inner_dcast_inlinable}> : (!quant.uniform<i8:f32, 2.000000e+00:10>) -> f32
    "func.return"(%4) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> !quant.uniform<i8:f32, 2.000000e+00:10>, sym_name = "inner_qcast_inlinable"}> ({
  ^bb0(%arg3: f32):
    %3 = "quant.qcast"(%arg3) : (f32) -> !quant.uniform<i8:f32, 2.000000e+00:10>
    "func.return"(%3) : (!quant.uniform<i8:f32, 2.000000e+00:10>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> !quant.uniform<i8:f32, 2.000000e+00:10>, sym_name = "test_inline_qcast"}> ({
  ^bb0(%arg2: f32):
    %2 = "func.call"(%arg2) <{callee = @inner_qcast_inlinable}> : (f32) -> !quant.uniform<i8:f32, 2.000000e+00:10>
    "func.return"(%2) : (!quant.uniform<i8:f32, 2.000000e+00:10>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i8) -> !quant.uniform<i8:f32, 2.000000e+00:10>, sym_name = "inner_scast_inlinable"}> ({
  ^bb0(%arg1: i8):
    %1 = "quant.scast"(%arg1) : (i8) -> !quant.uniform<i8:f32, 2.000000e+00:10>
    "func.return"(%1) : (!quant.uniform<i8:f32, 2.000000e+00:10>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i8) -> !quant.uniform<i8:f32, 2.000000e+00:10>, sym_name = "test_inline_scast"}> ({
  ^bb0(%arg0: i8):
    %0 = "func.call"(%arg0) <{callee = @inner_scast_inlinable}> : (i8) -> !quant.uniform<i8:f32, 2.000000e+00:10>
    "func.return"(%0) : (!quant.uniform<i8:f32, 2.000000e+00:10>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept quant_combined_2 {
            input: r#"!qalias = !quant.uniform<u8:f32, 2.0:128>
func.func @dcast_fold(%arg0: tensor<4xf32>) -> tensor<4xf32> {
  %0 = quant.qcast %arg0 : tensor<4xf32> to tensor<4x!qalias>
  %1 = quant.dcast %0 : tensor<4x!qalias> to tensor<4xf32>
  return %1 : tensor<4xf32>
}
"#,
            custom: r#"module {
  func.func @dcast_fold(%arg0: tensor<4xf32>) -> tensor<4xf32> {
    %0 = quant.qcast %arg0 : tensor<4xf32> to tensor<4x!quant.uniform<u8:f32, 2.000000e+00:128>>
    %1 = quant.dcast %0 : tensor<4x!quant.uniform<u8:f32, 2.000000e+00:128>> to tensor<4xf32>
    return %1 : tensor<4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<4xf32>) -> tensor<4xf32>, sym_name = "dcast_fold"}> ({
  ^bb0(%arg0: tensor<4xf32>):
    %0 = "quant.qcast"(%arg0) : (tensor<4xf32>) -> tensor<4x!quant.uniform<u8:f32, 2.000000e+00:128>>
    %1 = "quant.dcast"(%0) : (tensor<4x!quant.uniform<u8:f32, 2.000000e+00:128>>) -> tensor<4xf32>
    "func.return"(%1) : (tensor<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl crate::VerifyDialect for QuantDialect<'_> {}
