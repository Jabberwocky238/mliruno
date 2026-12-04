#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// The omp ops of a custom form of MLIR's C++ (`OpenMPDialect.cpp`): their clauses, written in
// any order and printed in the order of the op's clause list, and the clauses that bind the
// arguments of the entry block (`private(@p %x -> %arg : t)`) before the region


// ---- from omp.gen.rs ----

/// `omp.affinity_entry`: OpenMP affinity clause entry value
#[mlir::op("omp.affinity_entry", format = "$addr `,` $len `:` `(` type($addr) `,` type($len) `)` `->` qualified(type($entry)) attr-dict", results(entry), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct AffinityEntryOp<'a> {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[slot(len_ty)]
    pub len: ValueId,
    pub addr_ty: Type<'a>,
    pub len_ty: Type<'a>,
    #[dtype(strip = "omp.affinity_entry_ty")]
    pub entry: Type<'a>,
}
