use super::*;

/// `linalg.depthwise_conv_1d_ncw_cw`（OpDSL）
#[mlir::linalg_named(
    "linalg.depthwise_conv_1d_ncw_cw",
    memo = ["(d0, d1, d2, d3)[s0, s1, s2, s3, s4, s5] -> (d0, d2, d1 * s3 + d3 * s5)", "(d0, d1, d2, d3)[s0, s1, s2, s3, s4, s5] -> (d2, d3)", "(d0, d1, d2, d3)[s0, s1, s2, s3, s4, s5] -> (d0, d2, d1)"],
    binds(s3 = strides[0], s5 = dilations[0]),
    body = "add(arg2, mul(cast_signed(arg0, arg2), cast_signed(arg1, arg2)))",
    attrs(dilations, strides)
)]
pub struct DepthwiseConv1dNcwCw;
