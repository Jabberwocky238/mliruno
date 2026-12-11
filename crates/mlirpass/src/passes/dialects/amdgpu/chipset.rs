//! `Chipset`：AMD GPU 型号 `gfxMMms`（MLIR 的 `amdgpu::Chipset`）

/// `gfx90a` = (9, 0, 0xa)：主版本是去掉末两位后的十进制，次版本与 stepping 各是一位十六进制
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Chipset {
    pub major: u32,
    pub minor: u32,
    pub stepping: u32,
}

impl Chipset {
    pub const fn new(major: u32, minor: u32, stepping: u32) -> Self {
        Self { major, minor, stepping }
    }

    /// `gfx942` 之类；格式不对时为 `None`（MLIR 的 `Chipset::parse`）
    pub fn parse(name: &str) -> Option<Self> {
        let name = name.strip_prefix("gfx")?;
        if name.len() < 3 || !name.is_ascii() {
            return None;
        }
        let (major, rest) = name.split_at(name.len() - 2);
        let (minor, stepping) = rest.split_at(1);
        Some(Self { major: major.parse().ok()?, minor: u32::from_str_radix(minor, 16).ok()?, stepping: u32::from_str_radix(stepping, 16).ok()? })
    }
}

#[cfg(test)]
mod tests {
    use super::Chipset;

    #[test]
    fn parse() {
        assert_eq!(Chipset::parse("gfx90a"), Some(Chipset::new(9, 0, 0xa)));
        assert_eq!(Chipset::parse("gfx1100"), Some(Chipset::new(11, 0, 0)));
        assert_eq!(Chipset::parse("gfx942"), Some(Chipset::new(9, 4, 2)));
        assert_eq!(Chipset::parse("sm_90"), None);
        assert!(Chipset::parse("gfx908").unwrap() < Chipset::new(9, 0, 0xa));
    }
}
