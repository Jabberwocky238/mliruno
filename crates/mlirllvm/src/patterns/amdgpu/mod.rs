mod buffer_to_rocdl;
mod cvt_to_rocdl;
mod mem_to_rocdl;
mod mma_to_rocdl;
mod to_rocdl;
pub use to_rocdl::AmdgpuToRocdl;

#[derive(Debug, Clone, Copy)]
pub struct AmdgpuRocdlOptions {
    pub llvm: crate::LlvmOptions,
    pub chipset: crate::AmdChipset,
}

struct AmdgpuOperands<'o> {
    groups: alloc::vec::Vec<&'o [alloc::vec::Vec<crate::ValueId>]>,
}

impl<'o> AmdgpuOperands<'o> {
    fn new(cr: &crate::ConversionRewriter<'_, '_, '_>, op: crate::OpId, operands: &'o [alloc::vec::Vec<crate::ValueId>]) -> Self {
        let Some(sizes) = crate::targets::operand_segments(cr.rw.body, op) else { return Self { groups: alloc::vec![&operands[..1.min(operands.len())], &operands[1.min(operands.len())..]] } };
        let mut rest = operands;
        let groups = sizes.into_iter().map(|n| {
            let (g, r) = rest.split_at(n.min(rest.len()));
            rest = r;
            g
        }).collect();
        Self { groups }
    }

    fn group(&self, k: usize) -> impl Iterator<Item = crate::ValueId> + '_ {
        self.groups.get(k).into_iter().flat_map(|g| g.iter().filter_map(|v| v.first().copied()))
    }

    fn one(&self, k: usize) -> Option<crate::ValueId> {
        self.group(k).next()
    }

    fn int(cr: &crate::ConversionRewriter<'_, '_, '_>, op: crate::OpId, name: &str) -> Option<i64> {
        match cr.rw.body[op].get(name)? {
            mlirformat::Attribute::Int { lit, .. } => lit.parse().ok(),
            _ => None,
        }
    }
}
