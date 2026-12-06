use super::*;

/// `linalg.pooling_nwc_max`（OpDSL）
#[mlir::linalg_named(
    "linalg.pooling_nwc_max",
    memo = ["(d0, d1, d2, d3)[s0, s1, s2, s3, s4, s5] -> (d0, d1 * s2 + d3 * s4, d2)", "(d0, d1, d2, d3)[s0, s1, s2, s3, s4, s5] -> (d3)", "(d0, d1, d2, d3)[s0, s1, s2, s3, s4, s5] -> (d0, d1, d2)"],
    binds(s2 = strides[0], s4 = dilations[0]),
    body = "max_signed(arg2, cast_signed(arg0, arg2))",
    attrs(dilations, strides)
)]
pub struct PoolingNwcMax;
