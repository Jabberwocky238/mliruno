//! `expand_shape` / `collapse_shape` 的重组分组 `[[0, 1], [2]]`（上游 `getReassociationIndices`）。

use alloc::vec::Vec;

use mlircontext::Attribute;

pub(crate) struct Reassociation {
    groups: Vec<Vec<usize>>,
}

impl Reassociation {
    pub(crate) fn parse(a: &Attribute<'_>) -> Option<Self> {
        let Attribute::Array(groups) = a else { return None };
        let groups = groups
            .iter()
            .map(|g| match g {
                Attribute::Array(xs) => xs.iter().map(|x| if let Attribute::Int { lit, .. } = x { lit.trim().parse().ok() } else { None }).collect(),
                _ => None,
            })
            .collect::<Option<Vec<Vec<usize>>>>()?;
        Some(Self { groups })
    }

    pub(crate) fn groups(&self) -> &[Vec<usize>] {
        &self.groups
    }
}
