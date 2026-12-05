//! mlirpass's side of MLIR 23.1.5's `mpi` dialect: the canonicalization patterns of its ops (one
//! file each, sharing `_canonicalize.rs`); no folds, no constants made

use mlircontext::Contains;
use mlirformat::mpi::{CommRankOp, CommSizeOp, SendOp, RecvOp, ISendOp, IRecvOp};

use crate::rewrite::{BothPatterns, Canonicalize, DialectRewrites, NoConstants};

mod _canonicalize;
mod comm_rank;
mod comm_size;
mod irecv;
mod isend;
mod recv;
mod send;

use _canonicalize::MpiRegistry;

impl<'a, O: MpiRegistry<'a> + Contains<CommRankOp<'a>> + Contains<CommSizeOp<'a>> + Contains<SendOp<'a>> + Contains<RecvOp<'a>> + Contains<ISendOp<'a>> + Contains<IRecvOp<'a>>> DialectRewrites<'a, O> for mlirformat::mpi::MpiDialect<'a> {
    type Folds = ();
    type Canonicalizations = BothPatterns<<CommRankOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<CommSizeOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<SendOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<RecvOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<ISendOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<IRecvOp<'a> as Canonicalize<'a, O>>::Patterns, ()>>>>>>;
    type Constants = NoConstants;
}

// The dialect's ops of mlirpass's interfaces (none listed yet)
mlirpass::interfaces!(mlirformat::mpi::MpiDialect {});
