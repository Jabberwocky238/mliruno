//! 出口：守卫失败时离开代码的一处

use alloc::vec::Vec;

use super::ExitValue;

/// 代码的一个出口（SPEC 8.5.4）：守卫失败跳到冷块，冷块把活着的值写进调用方给的缓冲区，再返回出口编号。
/// 这里记的是编号对应的那些值在缓冲区里的位置和类型；怎么用它们重建帧由使用者定
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exit {
    pub(super) number: u32,
    values: Vec<ExitValue>,
}

impl Exit {
    /// 编号为 `number` 的出口（编号由使用者定，同一块里不重复），还没有值
    pub fn new(number: u32) -> Self {
        Self { number, values: Vec::new() }
    }

    /// 接着加一个活值
    pub fn value(mut self, v: ExitValue) -> Self {
        self.values.push(v);
        self
    }

    /// 出口编号
    pub fn number(&self) -> u32 {
        self.number
    }

    /// 各活值，按加入的顺序
    pub fn values(&self) -> &[ExitValue] {
        &self.values
    }
}
