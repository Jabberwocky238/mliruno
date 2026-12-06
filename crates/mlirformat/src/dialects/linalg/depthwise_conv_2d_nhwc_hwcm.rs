use super::*;

/// `linalg.depthwise_conv_2d_nhwc_hwcm`（OpDSL）
#[mlir::linalg_named(
    "linalg.depthwise_conv_2d_nhwc_hwcm",
    memo = ["(d0, d1, d2, d3, d4, d5, d6)[s0, s1, s2, s3, s4, s5, s6, s7, s8, s9, s10] -> (d0, d1 * s2 + d5 * s4, d2 * s6 + d6 * s8, d3)", "(d0, d1, d2, d3, d4, d5, d6)[s0, s1, s2, s3, s4, s5, s6, s7, s8, s9, s10] -> (d5, d6, d3, d4)", "(d0, d1, d2, d3, d4, d5, d6)[s0, s1, s2, s3, s4, s5, s6, s7, s8, s9, s10] -> (d0, d1, d2, d3, d4)"],
    binds(s2 = strides[0], s4 = dilations[0], s6 = strides[1], s8 = dilations[1]),
    body = "add(arg2, mul(cast_signed(arg0, arg2), cast_signed(arg1, arg2)))",
    attrs(dilations, strides)
)]
pub struct DepthwiseConv2dNhwcHwcm;
