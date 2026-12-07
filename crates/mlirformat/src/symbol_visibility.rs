//! [`SymbolVisibility`]：符号在符号表里的可见性（MLIR 的 `sym_visibility`）

/// 符号可见性：`public`（缺省）、`private`（只在所在符号表里）、`nested`（外层符号表也能看见，但不出模块）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SymbolVisibility {
    #[default]
    Public,
    Private,
    Nested,
}

impl SymbolVisibility {
    /// `sym_visibility` 的取值；没有该属性或不认识时为 `Public`
    #[inline]
    pub fn from_word(w: Option<&str>) -> Self {
        match w {
            Some("private") => SymbolVisibility::Private,
            Some("nested") => SymbolVisibility::Nested,
            _ => SymbolVisibility::Public,
        }
    }
}
