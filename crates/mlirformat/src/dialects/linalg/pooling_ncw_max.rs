use super::*;

/// `linalg.pooling_ncw_max`（OpDSL）
#[mlir::linalg_named(
    "linalg.pooling_ncw_max",
    memo = ["(d0, d1, d2, d3)[s0, s1, s2, s3, s4, s5] -> (d0, d1, d2 * s3 + d3 * s5)", "(d0, d1, d2, d3)[s0, s1, s2, s3, s4, s5] -> (d3)", "(d0, d1, d2, d3)[s0, s1, s2, s3, s4, s5] -> (d0, d1, d2)"],
    binds(s3 = strides[0], s5 = dilations[0]),
    body = "max_signed(arg2, cast_signed(arg0, arg2))",
    attrs(dilations, strides)
)]
pub struct PoolingNcwMax;
