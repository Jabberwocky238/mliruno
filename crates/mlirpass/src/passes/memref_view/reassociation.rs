//! `expand_shape` / `collapse_shape` 的重组分组 `[[0, 1], [2]]`（上游 `getReassociationIndices`）。

use alloc::vec::Vec;

use Attribute;

pub(crate) struct Reassociation {
    groups: Vec<Vec<usize>>,
}

impl Reassociation {
    pub(crate) fn parse(a: Attr) -> Option<Self> {
        let AttrData::Array(groups) = a else { return None };
        let groups = groups
            .iter()
            .map(|g| match g {
                AttrData::Array(xs) => xs.iter().map(|x| x.as_i64().and_then(|v| v.try_into().ok())).collect(),
                _ => None,
            })
            .collect::<Option<Vec<Vec<usize>>>>()?;
        Some(Self { groups })
    }

    pub(crate) fn groups(&self) -> &[Vec<usize>] {
        &self.groups
    }
}
