use super::*;

/// `linalg.depthwise_conv_1d_nwc_wc`（OpDSL）
#[mlir::linalg_named(
    "linalg.depthwise_conv_1d_nwc_wc",
    memo = ["(d0, d1, d2, d3)[s0, s1, s2, s3, s4, s5] -> (d0, d1 * s2 + d3 * s4, d2)", "(d0, d1, d2, d3)[s0, s1, s2, s3, s4, s5] -> (d3, d2)", "(d0, d1, d2, d3)[s0, s1, s2, s3, s4, s5] -> (d0, d1, d2)"],
    binds(s2 = strides[0], s4 = dilations[0]),
    body = "add(arg2, mul(cast_signed(arg0, arg2), cast_signed(arg1, arg2)))",
    attrs(dilations, strides)
)]
pub struct DepthwiseConv1dNwcWc;
