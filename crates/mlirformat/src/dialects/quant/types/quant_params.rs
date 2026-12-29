use alloc::string::String;
use alloc::vec::Vec;

/// 量化参数的排布
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuantParams {
    /// 每层：一对 scale / zero point
    Layer(String, i64),
    /// 每通道：通道轴，各通道的 scale / zero point
    Axis(usize, Vec<(String, i64)>),
    /// sub-channel：各维的块大小（维, 块大小），scale / zero point 张量的形状与元素
    Sub(Vec<(usize, i64)>, Vec<i64>, Vec<(String, i64)>),
}
