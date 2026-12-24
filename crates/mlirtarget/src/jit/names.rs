//! 一块里定义的名字

use std::collections::HashMap;

use super::CodeBlock;

/// 名字不多于这么多时直接比（每个函数一块时只有一两个名字，建表反而慢）
const FEW: usize = 8;

/// 一块里定义的名字（对外的在前、只在块内用的在后，同名取先出现的）→（块内偏移，是否只在块内用）
pub(super) enum Names<'b> {
    Few(&'b CodeBlock),
    Many(HashMap<&'b str, (u64, bool)>),
}

/// 一块的全部名字
fn all(b: &CodeBlock) -> impl Iterator<Item = (&str, (u64, bool))> {
    let public = b.symbols.iter().map(|(n, off)| (n.as_str(), (*off, false)));
    public.chain(b.locals.iter().map(|(n, off)| (n.as_str(), (*off, true))))
}

impl<'b> From<&'b CodeBlock> for Names<'b> {
    fn from(b: &'b CodeBlock) -> Self {
        let n = b.symbols.len() + b.locals.len();
        if n <= FEW {
            return Self::Few(b);
        }
        let mut map = HashMap::with_capacity(n);
        for (name, at) in all(b) {
            map.entry(name).or_insert(at);
        }
        Self::Many(map)
    }
}

impl Names<'_> {
    /// `name` 的（块内偏移，是否只在块内用）
    pub(super) fn get(&self, name: &str) -> Option<(u64, bool)> {
        match self {
            Self::Few(b) => all(b).find(|&(n, _)| n == name).map(|(_, at)| at),
            Self::Many(m) => m.get(name).copied(),
        }
    }
}
