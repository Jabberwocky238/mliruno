use super::*;

/// `linalg.depthwise_conv_1d_nwc_wcm`（OpDSL）
#[mlir::linalg_named(
    "linalg.depthwise_conv_1d_nwc_wcm",
    memo = ["(d0, d1, d2, d3, d4)[s0, s1, s2, s3, s4, s5, s6] -> (d0, d1 * s2 + d4 * s4, d2)", "(d0, d1, d2, d3, d4)[s0, s1, s2, s3, s4, s5, s6] -> (d4, d2, d3)", "(d0, d1, d2, d3, d4)[s0, s1, s2, s3, s4, s5, s6] -> (d0, d1, d2, d3)"],
    binds(s2 = strides[0], s4 = dilations[0]),
    body = "add(arg2, mul(cast_signed(arg0, arg2), cast_signed(arg1, arg2)))",
    attrs(dilations, strides)
)]
pub struct DepthwiseConv1dNwcWcm;
