use super::*;

/// `linalg.depthwise_conv_2d_nchw_chw`（OpDSL）
#[mlir::linalg_named(
    "linalg.depthwise_conv_2d_nchw_chw",
    memo = ["(d0, d1, d2, d3, d4, d5)[s0, s1, s2, s3, s4, s5, s6, s7, s8, s9] -> (d0, d3, d1 * s3 + d4 * s5, d2 * s7 + d5 * s9)", "(d0, d1, d2, d3, d4, d5)[s0, s1, s2, s3, s4, s5, s6, s7, s8, s9] -> (d3, d4, d5)", "(d0, d1, d2, d3, d4, d5)[s0, s1, s2, s3, s4, s5, s6, s7, s8, s9] -> (d0, d3, d1, d2)"],
    binds(s3 = strides[0], s5 = dilations[0], s7 = strides[1], s9 = dilations[1]),
    body = "add(arg2, mul(cast_signed(arg0, arg2), cast_signed(arg1, arg2)))",
    attrs(dilations, strides)
)]
pub struct DepthwiseConv2dNchwChw;
