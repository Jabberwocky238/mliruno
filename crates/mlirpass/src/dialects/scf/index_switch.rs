//! `scf.index_switch`: its canonicalization patterns, the region branch patterns (upstream
//! `SCF.cpp`)

use mlirformat::scf;

use super::_canonicalize::ScfRegistry;
use crate::region_branch::{InlineRegionBranchOp, MakeRegionBranchOpSuccessorInputsDead, RemoveDeadRegionBranchOpSuccessorInputs, RemoveDuplicateSuccessorInputUses};
use crate::rewrite::Canonicalize;

impl<'a, O: ScfRegistry<'a>> Canonicalize<'a, O> for scf::IndexSwitch<'a> {
    type Patterns = (MakeRegionBranchOpSuccessorInputsDead<scf::IndexSwitch<'a>>, (RemoveDuplicateSuccessorInputUses<scf::IndexSwitch<'a>>, (RemoveDeadRegionBranchOpSuccessorInputs<scf::IndexSwitch<'a>>, (InlineRegionBranchOp<scf::IndexSwitch<'a>>, ()))));
}
