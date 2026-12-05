#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use alloc::vec;
use super::*;
use crate::Registry;
use mlircontext::OperationState;
use mlircontext::{OpId, SSA, Dim};

/// `scf.forall`: evaluate a block multiple times in parallel
///
/// `scf.forall` is a target-independent multi-dimensional parallel
/// region application operation. It has exactly one block that represents the
/// parallel body and it takes index operands that specify lower bounds, upper
/// bounds and steps.
///
/// The op also takes a variadic number of tensor operands (`shared_outs`).
/// The future buffers corresponding to these tensors are shared among all
/// threads. Shared tensors should be accessed via their corresponding block
/// arguments. If multiple threads write to a shared buffer in a racy
/// fashion, these writes will execute in some unspecified order. Tensors that
/// are not shared can be used inside the body (i.e., the op is not isolated
/// from above); however, if a use of such a tensor bufferizes to a memory
/// write, the tensor is privatized, i.e., a thread-local copy of the tensor is
/// used. This ensures that memory side effects of a thread are not visible to
/// other threads (or in the parent body), apart from explicitly shared tensors.
///
/// The name "thread" conveys the fact that the parallel execution is mapped
/// (i.e. distributed) to a set of virtual threads of execution, one function
/// application per thread. Further lowerings are responsible for specifying
/// how this is materialized on concrete hardware resources.
///
/// An optional `mapping` is an attribute array that specifies processing units
/// with their dimension, how it remaps 1-1 to a set of concrete processing
/// element resources (e.g. a CUDA grid dimension or a level of concrete nested
/// async parallelism). It is expressed via any attribute that implements the
/// device mapping interface. It is the reponsibility of the lowering mechanism
/// to interpret the `mapping` attributes in the context of the concrete target
/// the op is lowered to, or to ignore it when the specification is ill-formed
/// or unsupported for a particular target.
///
/// The only allowed terminator is `scf.forall.in_parallel`.
/// `scf.forall` returns one value per `shared_out` operand. The
/// actions of the `scf.forall.in_parallel` terminators specify how to combine the
/// partial results of all parallel invocations into a full value, in some
/// unspecified order. The "destination" of each such op must be a `shared_out`
/// block argument of the `scf.forall` op.
///
/// The actions involved in constructing the return values are further described
/// by `tensor.parallel_insert_slice`.
///
/// `scf.forall` acts as an implicit synchronization point.
///
/// When the parallel function body has side effects, their order is unspecified
/// across threads.
///
/// `scf.forall` can be printed in two different ways depending on
/// whether the loop is normalized or not. The loop is 'normalized' when all
/// lower bounds are equal to zero and steps are equal to one. In that case,
/// `lowerBound` and `step` operands will be omitted during printing.
///
/// Normalized loop example:
///
/// ```mlir
/// //
/// // Sequential context.
/// //
/// %matmul_and_pointwise:2 = scf.forall (%thread_id_1, %thread_id_2) in
///     (%num_threads_1, %numthread_id_2) shared_outs(%o1 = %C, %o2 = %pointwise)
///   -> (tensor<?x?xT>, tensor<?xT>) {
///   //
///   // Parallel context, each thread with id = (%thread_id_1, %thread_id_2)
///   // runs its version of the code.
///   //
///   %sA = tensor.extract_slice %A[f((%thread_id_1, %thread_id_2))]:
///     tensor<?x?xT> to tensor<?x?xT>
///   %sB = tensor.extract_slice %B[g((%thread_id_1, %thread_id_2))]:
///     tensor<?x?xT> to tensor<?x?xT>
///   %sC = tensor.extract_slice %o1[h((%thread_id_1, %thread_id_2))]:
///     tensor<?x?xT> to tensor<?x?xT>
///   %sD = linalg.matmul
///     ins(%sA, %sB : tensor<?x?xT>, tensor<?x?xT>)
///     outs(%sC : tensor<?x?xT>)
///
///   %spointwise = subtensor %o2[i((%thread_id_1, %thread_id_2))]:
///     tensor<?xT> to tensor<?xT>
///   %sE = linalg.add ins(%spointwise : tensor<?xT>) outs(%sD : tensor<?xT>)
///
///   scf.forall.in_parallel {
///     tensor.parallel_insert_slice %sD into %o1[h((%thread_id_1, %thread_id_2))]:
///       tensor<?x?xT> into tensor<?x?xT>
///
///     tensor.parallel_insert_slice %spointwise into %o2[i((%thread_id_1, %thread_id_2))]:
///       tensor<?xT> into tensor<?xT>
///   }
/// }
/// // Implicit synchronization point.
/// // Sequential context.
/// //
/// ```
///
/// Loop with loop bounds example:
///
/// ```mlir
/// //
/// // Sequential context.
/// //
/// %pointwise = scf.forall (%i, %j) = (0, 0) to (%dim1, %dim2)
///   step (%tileSize1, %tileSize2) shared_outs(%o1 = %out)
///   -> (tensor<?x?xT>, tensor<?xT>) {
///   //
///   // Parallel context.
///   //
///   %sA = tensor.extract_slice %A[%i, %j][%tileSize1, %tileSize2][1, 1]
///     : tensor<?x?xT> to tensor<?x?xT>
///   %sB = tensor.extract_slice %B[%i, %j][%tileSize1, %tileSize2][1, 1]
///     : tensor<?x?xT> to tensor<?x?xT>
///   %sC = tensor.extract_slice %o[%i, %j][%tileSize1, %tileSize2][1, 1]
///     : tensor<?x?xT> to tensor<?x?xT>
///
///   %add = linalg.map {"arith.addf"}
///     ins(%sA, %sB : tensor<?x?xT>, tensor<?x?xT>)
///     outs(%sC : tensor<?x?xT>)
///
///   scf.forall.in_parallel {
///     tensor.parallel_insert_slice %add into
///       %o[%i, %j][%tileSize1, %tileSize2][1, 1]
///       : tensor<?x?xT> into tensor<?x?xT>
///   }
/// }
/// // Implicit synchronization point.
/// // Sequential context.
/// //
/// ```
///
/// Example with mapping attribute:
///
/// ```mlir
/// //
/// // Sequential context. Here `mapping` is expressed as GPU thread mapping
/// // attributes
/// //
/// %matmul_and_pointwise:2 = scf.forall (%thread_id_1, %thread_id_2) in
///     (%num_threads_1, %numthread_id_2) shared_outs(...)
///   -> (tensor<?x?xT>, tensor<?xT>) {
///   //
///   // Parallel context, each thread with id = **(%thread_id_2, %thread_id_1)**
///   // runs its version of the code.
///   //
///    scf.forall.in_parallel {
///      ...
///   }
/// } { mapping = [#gpu.thread<y>, #gpu.thread<x>] }
/// // Implicit synchronization point.
/// // Sequential context.
/// //
/// ```
///
/// Example with privatized tensors:
///
/// ```mlir
/// %t0 = ...
/// %t1 = ...
/// %r = scf.forall ... shared_outs(%o = t0) -> tensor<?xf32> {
///   // %t0 and %t1 are privatized. %t0 is definitely copied for each thread
///   // because the scf.forall op's %t0 use bufferizes to a memory
///   // write. In the absence of other conflicts, %t1 is copied only if there
///   // are uses of %t1 in the body that bufferize to a memory read and to a
///   // memory write.
///   "some_use"(%t0)
///   "some_use"(%t1)
/// }
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "scf.forall",
    custom,
    results(results),
    traits(
        AttrSizedOperandSegments,
        AutomaticAllocationScope,
        HasParallelRegion,
        HasRecursiveMemoryEffects,
        SingleBlock,
        SingleBlockImplicitTerminator = InParallelOp
    ),
    ods(
        "staticLowerBound" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        },
        "staticUpperBound" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        },
        "staticStep" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        }
    ),
    types(
        "dynamicLowerBound" = Tp::Index,
        "dynamicUpperBound" = Tp::Index,
        "dynamicStep" = Tp::Index,
        "outputs" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "results" = Tp::Not(&Tp::Token)
    )
)]
pub struct ForallOp<'a> {
    #[slot(dynamic_lower_bound_ty, name = "dynamicLowerBound")]
    pub dynamic_lower_bound: Vec<ValueId>,
    #[slot(dynamic_upper_bound_ty, name = "dynamicUpperBound")]
    pub dynamic_upper_bound: Vec<ValueId>,
    #[slot(dynamic_step_ty, name = "dynamicStep")]
    pub dynamic_step: Vec<ValueId>,
    #[slot(outputs_ty)]
    pub outputs: Vec<ValueId>,
    #[attr(name = "staticLowerBound", dense = "i64")]
    pub static_lower_bound: Attribute<'a>,
    #[attr(name = "staticUpperBound", dense = "i64")]
    pub static_upper_bound: Attribute<'a>,
    #[attr(name = "staticStep", dense = "i64")]
    pub static_step: Attribute<'a>,
    pub mapping: Option<Attribute<'a>>,
    pub region: RegionId,
    #[dtype(is = index)]
    pub dynamic_lower_bound_ty: Type<'a>,
    #[dtype(is = index)]
    pub dynamic_upper_bound_ty: Type<'a>,
    #[dtype(is = index)]
    pub dynamic_step_ty: Type<'a>,
    pub outputs_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

/// `scf.forall (%i) in (%n) [shared_outs(%o = %x) -> (t)] { .. } {..}`, or with
/// `= (lbs) to (ubs) step (steps)`
impl<'a> Parse<'a> for ForallOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let names = ivs(p)?;
        let n = names.len();
        let zeros = || Attribute::DenseArray { ty: Type::int(64), values: vec![Str::Borrowed("0"); n].into() };
        let ones = || Attribute::DenseArray { ty: Type::int(64), values: vec![Str::Borrowed("1"); n].into() };
        let ((lb, lbs), (ub, ubs), (st, steps)) = if p.eat_kw("in") {
            ((zeros(), Vec::new()), crate::op::mixed(p, "(", ")")?, (ones(), Vec::new()))
        } else {
            p.expect("=")?;
            let lower = crate::op::mixed(p, "(", ")")?;
            p.expect_lit("to")?;
            let upper = crate::op::mixed(p, "(", ")")?;
            p.expect_lit("step")?;
            (lower, upper, crate::op::mixed(p, "(", ")")?)
        };
        let (out_names, outs) = if p.eat_kw("shared_outs") { crate::op::bindings(p)? } else { Default::default() };
        let results = if p.eat("->") { crate::op::result_types(p)? } else { Vec::new() };
        if results.len() != outs.len() {
            return p.err("expected as many result types as shared outputs");
        }
        let mut args: Vec<(Str<'a>, Type<'a>, Option<Str<'a>>)> = names.into_iter().map(|n| (Str::from(n), Type::Index, None)).collect();
        for (name, t) in out_names.into_iter().zip(&results) {
            args.push((Str::from(name), t.clone(), None));
        }
        let region = p.region_with_entry(args)?;
        let dict = p.opt_dict()?;
        p.close_region(region, "scf.forall.in_parallel")?;
        let mut op = ForallOp { static_lower_bound: lb, static_upper_bound: ub, static_step: st, ..Default::default() };
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        let parts = ForallOpParts { dynamic_lower_bound: lbs, dynamic_upper_bound: ubs, dynamic_step: steps, outputs: outs, region, dynamic_lower_bound_ty: Type::Index, dynamic_upper_bound_ty: Type::Index, dynamic_step_ty: Type::Index, outputs_ty: results.clone(), results };
        let state = ForallOp::state(parts.typed(p), attrs, loc);
        Ok((op, state))
    }
}

impl<'a> crate::Print<'a> for ForallOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = ForallOp::parts(p.ssa(), op);
        let (Some(lb), Some(ub), Some(st)) = (self.static_lower_bound.dense_values(), self.static_upper_bound.dense_values(), self.static_step.dense_values()) else { return p.generic(op) };
        let n = ub.len();
        let no = parts.outputs.len();
        let dc = crate::op::dynamic_count;
        let args = p.entry_args(parts.region).map(<[_]>::to_vec).unwrap_or_default();
        if lb.len() != n || st.len() != n || dc(&lb) != parts.dynamic_lower_bound.len() || dc(&ub) != parts.dynamic_upper_bound.len() || dc(&st) != parts.dynamic_step.len() || parts.results.len() != no || args.len() != n + no {
            return p.generic(op);
        }
        // (MLIR's `isNormalized`: its bounds' `getConstantIntValue`, a dynamic one an `arith.constant`'s)
        let all = |p: &crate::Printer<'_, '_, 'a, O>, statics: &[i64], dynamic: &[ValueId], want: i64| {
            let mut dynamic = dynamic.iter();
            statics.iter().all(|s| match *s == i64::MIN {
                true => dynamic.next().and_then(|v| p.constant_int(*v)) == Some(want),
                false => *s == want,
            })
        };
        let normalized = all(p, &lb, &parts.dynamic_lower_bound, 0) && all(p, &st, &parts.dynamic_step, 1);
        let attrs = crate::op::visible(p, op, &["operandSegmentSizes", "staticLowerBound", "staticUpperBound", "staticStep"]);
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        p.write_str(" (")?;
        p.values(&args[..n], ", ")?;
        p.write_char(')')?;
        if normalized {
            p.write_str(" in ")?;
            crate::op::write_mixed(p, "(", ")", &ub, &parts.dynamic_upper_bound)?;
        } else {
            p.write_str(" = ")?;
            crate::op::write_mixed(p, "(", ")", &lb, &parts.dynamic_lower_bound)?;
            p.write_str(" to ")?;
            crate::op::write_mixed(p, "(", ")", &ub, &parts.dynamic_upper_bound)?;
            p.write_str(" step ")?;
            crate::op::write_mixed(p, "(", ")", &st, &parts.dynamic_step)?;
        }
        if no > 0 {
            p.write_str(" shared_outs(")?;
            super::_syntax::bind(p, &args[n..], &parts.outputs)?;
            p.write_char(')')?;
            write!(p, " -> ({})", crate::Sep(&parts.results, ", "))?;
        }
        p.write_char(' ')?;
        if no == 0 {
            p.region_body(parts.region, "scf.forall.in_parallel")?;
        } else {
            p.region(parts.region, false)?;
        }
        p.attr_dict("", &attrs, &[])?;
        p.loc(&None)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept forall_accept_0 {
            input: r#"func.func @no_hoist_forall(
    %lb: index,
    %ub: index,
    %step: index) {
  scf.forall (%i) = (%lb) to (%ub) step (%step) {
      %1 = memref.alloc() : memref<2xf32>
  }
  return
}
"#,
            custom: r#"module {
  func.func @no_hoist_forall(%arg0: index, %arg1: index, %arg2: index) {
    scf.forall (%arg3) = (%arg0) to (%arg1) step (%arg2) {
      %alloc = memref.alloc() : memref<2xf32>
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "no_hoist_forall"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index):
    "scf.forall"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>, staticLowerBound = array<i64: -9223372036854775808>, staticStep = array<i64: -9223372036854775808>, staticUpperBound = array<i64: -9223372036854775808>}> ({
    ^bb0(%arg3: index):
      %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xf32>
      "scf.forall.in_parallel"() ({
      ^bb0:
      }) : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept forall_accept_1 {
            input: r#"func.func @scf_for_all_step_size_0()  {
  %x = arith.constant 0 : index
  scf.forall (%i, %j) = (0, 4) to (1, 5) step (%x, 8) {
    vector.print %i : index
    scf.forall.in_parallel {}
  }
  return
}
"#,
            custom: r#"module {
  func.func @scf_for_all_step_size_0() {
    %c0 = arith.constant 0 : index
    scf.forall (%arg0, %arg1) = (0, 4) to (1, 5) step (%c0, 8) {
      vector.print %arg0 : index
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "scf_for_all_step_size_0"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    "scf.forall"(%0) <{operandSegmentSizes = array<i32: 0, 0, 1, 0>, staticLowerBound = array<i64: 0, 4>, staticStep = array<i64: -9223372036854775808, 8>, staticUpperBound = array<i64: 1, 5>}> ({
    ^bb0(%arg0: index, %arg1: index):
      "vector.print"(%arg0) <{punctuation = #vector.punctuation<newline>}> : (index) -> ()
      "scf.forall.in_parallel"() ({
      ^bb0:
      }) : () -> ()
    }) : (index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept forall_accept_2 {
            input: r#"func.func private @callee(%i: index, %j: index)

func.func @two_iters(%ub1: index, %ub2: index) {
  scf.forall (%i, %j) in (%ub1, %ub2) {
    func.call @callee(%i, %j) : (index, index) -> ()
  }
  return
}
"#,
            custom: r#"module {
  func.func private @callee(index, index)
  func.func @two_iters(%arg0: index, %arg1: index) {
    scf.forall (%arg2, %arg3) in (%arg0, %arg1) {
      func.call @callee(%arg2, %arg3) : (index, index) -> ()
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> (), sym_name = "callee", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = (index, index) -> (), sym_name = "two_iters"}> ({
  ^bb0(%arg0: index, %arg1: index):
    "scf.forall"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 0, 2, 0, 0>, staticLowerBound = array<i64: 0, 0>, staticStep = array<i64: 1, 1>, staticUpperBound = array<i64: -9223372036854775808, -9223372036854775808>}> ({
    ^bb0(%arg2: index, %arg3: index):
      "func.call"(%arg2, %arg3) <{callee = @callee}> : (index, index) -> ()
      "scf.forall.in_parallel"() ({
      ^bb0:
      }) : () -> ()
    }) : (index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept forall_cover_0 {
            input: r#"func.func @mapping_attr() -> () {

  %num_threads = arith.constant 100 : index

  scf.forall (%thread_idx) in (%num_threads) {
    scf.forall.in_parallel {
    }
  } {mapping = [#gpu.thread<x>]}
  return

}
"#,
            custom: r#"module {
  func.func @mapping_attr() {
    %c100 = arith.constant 100 : index
    scf.forall (%arg0) in (%c100) {
    } {mapping = [#gpu.thread<x>]}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "mapping_attr"}> ({
    %0 = "arith.constant"() <{value = 100 : index}> : () -> index
    "scf.forall"(%0) <{mapping = [#gpu.thread<x>], operandSegmentSizes = array<i32: 0, 1, 0, 0>, staticLowerBound = array<i64: 0>, staticStep = array<i64: 1>, staticUpperBound = array<i64: -9223372036854775808>}> ({
    ^bb0(%arg0: index):
      "scf.forall.in_parallel"() ({
      ^bb0:
      }) : () -> ()
    }) : (index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept forall_cover_1 {
            input: r#"func.func private @callee(%i: index)
func.func @shared_outs(%arg0: tensor<1xf32>, %ub: index) -> tensor<1xf32> {
  %0 = scf.forall (%i) in (1) shared_outs(%out = %arg0) -> (tensor<1xf32>) {
    scf.forall.in_parallel {
      tensor.parallel_insert_slice %out into %out[%i] [1] [1] : tensor<1xf32> into tensor<1xf32>
    }
  }

  scf.forall (%i) in (%ub) {
    func.call @callee(%i) : (index) -> ()
  }
  return %0 : tensor<1xf32>
}
"#,
            custom: r#"module {
  func.func private @callee(index)
  func.func @shared_outs(%arg0: tensor<1xf32>, %arg1: index) -> tensor<1xf32> {
    %0 = scf.forall (%arg2) in (1) shared_outs(%arg3 = %arg0) -> (tensor<1xf32>) {
      scf.forall.in_parallel {
        tensor.parallel_insert_slice %arg3 into %arg3[%arg2] [1] [1] : tensor<1xf32> into tensor<1xf32>
      }
    }
    scf.forall (%arg2) in (%arg1) {
      func.call @callee(%arg2) : (index) -> ()
    }
    return %0 : tensor<1xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "callee", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = (tensor<1xf32>, index) -> tensor<1xf32>, sym_name = "shared_outs"}> ({
  ^bb0(%arg0: tensor<1xf32>, %arg1: index):
    %0 = "scf.forall"(%arg0) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>, staticLowerBound = array<i64: 0>, staticStep = array<i64: 1>, staticUpperBound = array<i64: 1>}> ({
    ^bb0(%arg3: index, %arg4: tensor<1xf32>):
      "scf.forall.in_parallel"() ({
        "tensor.parallel_insert_slice"(%arg4, %arg4, %arg3) <{operandSegmentSizes = array<i32: 1, 1, 1, 0, 0>, static_offsets = array<i64: -9223372036854775808>, static_sizes = array<i64: 1>, static_strides = array<i64: 1>}> : (tensor<1xf32>, tensor<1xf32>, index) -> ()
      }) : () -> ()
    }) : (tensor<1xf32>) -> tensor<1xf32>
    "scf.forall"(%arg1) <{operandSegmentSizes = array<i32: 0, 1, 0, 0>, staticLowerBound = array<i64: 0>, staticStep = array<i64: 1>, staticUpperBound = array<i64: -9223372036854775808>}> ({
    ^bb0(%arg2: index):
      "func.call"(%arg2) <{callee = @callee}> : (index) -> ()
      "scf.forall.in_parallel"() ({
      ^bb0:
      }) : () -> ()
    }) : (index) -> ()
    "func.return"(%0) : (tensor<1xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> ForallOp<'a> {
    /// The mixed static / dynamic values of one of its bounds (a dynamic one where `static_`
    /// says `kDynamic`, the next of `dynamic`)
    fn mixed(static_: &Attribute<'a>, dynamic: &[ValueId]) -> Vec<crate::Ofr> {
        let mut dynamic = dynamic.iter();
        static_.dense_values().unwrap_or_default().into_iter().map(|c| if c == Dim::DYNAMIC { dynamic.next().map_or(crate::Ofr::C(c), |v| crate::Ofr::V(*v)) } else { crate::Ofr::C(c) }).collect()
    }
}

impl<'a> crate::LoopLikeOpInterface<'a> for ForallOp<'a> {
    fn get_loop_regions<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<RegionId> {
        alloc::vec![ssa.region(op, 0)]
    }

    /// The first block arguments, one per dim (the rest the shared outputs)
    fn get_loop_induction_vars<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<ValueId>> {
        let rank = self.static_step.dense_values().map_or(0, |v| v.len());
        Some(crate::interfaces::entry_args(ssa, ssa.region(op, 0), 0).into_iter().take(rank).collect())
    }

    fn get_loop_lower_bounds<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<crate::Ofr>> {
        Some(Self::mixed(&self.static_lower_bound, ForallOp::dynamic_lower_bound(ssa, op)))
    }

    fn get_loop_upper_bounds<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<crate::Ofr>> {
        Some(Self::mixed(&self.static_upper_bound, ForallOp::dynamic_upper_bound(ssa, op)))
    }

    fn get_loop_steps<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<crate::Ofr>> {
        Some(Self::mixed(&self.static_step, ForallOp::dynamic_step(ssa, op)))
    }

    fn get_inits_mutable<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<crate::Operand> {
        ssa.group_range(op, mlircontext::Part::Operands, 3).map(|i| (op, i)).collect()
    }

    fn get_region_iter_args<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<ValueId> {
        let rank = self.static_step.dense_values().map_or(0, |v| v.len());
        crate::interfaces::entry_args(ssa, ssa.region(op, 0), rank)
    }

    fn get_loop_results<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<ValueId>> {
        Some(ssa.results(op).to_vec())
    }
}
