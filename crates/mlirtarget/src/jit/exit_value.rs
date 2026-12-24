//! 出口的一个活值

/// 出口的一个活值：在缓冲区里的位置和类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExitValue {
    offset: u32,
    ty: ExitType,
}

impl ExitValue {
    /// 缓冲区第 `offset` 字节起、类型为 `ty` 的值
    pub fn new(offset: u32, ty: ExitType) -> Self {
        Self { offset, ty }
    }

    /// 在缓冲区里的字节偏移
    pub fn offset(&self) -> u32 {
        self.offset
    }

    /// 类型
    pub fn ty(&self) -> ExitType {
        self.ty
    }
}

/// 活值的机器类型（语言里的类型由使用者按出口编号自己记）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ExitType {
    /// 这么多位的整数
    Int(u32),
    /// 这么多位的浮点数
    Float(u32),
    /// 指针
    Ptr,
}
