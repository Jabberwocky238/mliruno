/// op 的原始状态：没有类型可言。`SSACFG` 中存放的就是它；
/// 结构化的 op 结构体通过 `TryFrom<&Operation>` 从它转换而来。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Operation {
    name: String,
}

impl Operation {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }

    /// 完整 op 名（`dialect.op`）。
    pub fn name(&self) -> &str {
        &self.name
    }
}
