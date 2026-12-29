//! 校验的报错 [`VerifyMsg`]。

use alloc::{format, string::String};

/// 校验报错：同上游 `emitOpError`（[`Op`](Self::Op)，报出时加 "'<op 名>' op " 前缀）或 `emitError`（[`Plain`](Self::Plain)，不加）。
/// `From<String>` 是 `Op`：约束直接返回文字即可；移植上游手写 verify 时，上游是 `emitError()` 的写 [`plain`](Self::plain)。
/// 报出的一行由 [`line`](Self::line) 拼出；`Display` 只是文字本身（不带前缀）
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VerifyMsg {
    /// 上游 `emitOpError`
    Op(String),
    /// 上游 `emitError()`
    Plain(String),
}

impl VerifyMsg {
    /// 同上游 `emitError()`：报出的一行不带 "'<op 名>' op "
    pub fn plain(msg: impl Into<String>) -> Self {
        Self::Plain(msg.into())
    }

    /// 文字本身（不带前缀）
    pub fn text(&self) -> &str {
        match self {
            Self::Op(m) | Self::Plain(m) => m,
        }
    }

    /// 报给 op `name` 的完整一行：`Op` 加 "'<op 名>' op " 前缀，`Plain` 原样
    pub fn line(&self, name: &str) -> String {
        match self {
            Self::Op(m) => format!("'{name}' op {m}"),
            Self::Plain(m) => m.clone(),
        }
    }
}

impl From<String> for VerifyMsg {
    fn from(m: String) -> Self {
        Self::Op(m)
    }
}

impl From<&str> for VerifyMsg {
    fn from(m: &str) -> Self {
        Self::Op(String::from(m))
    }
}

impl core::fmt::Display for VerifyMsg {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.text())
    }
}

#[cfg(test)]
mod tests {
    use super::VerifyMsg;

    #[test]
    fn verify_msg_prefix() {
        assert_eq!(VerifyMsg::from("has 0 operands").line("func.return"), "'func.return' op has 0 operands");
        assert_eq!(VerifyMsg::plain("type of return operand 0").line("func.return"), "type of return operand 0");
    }
}
