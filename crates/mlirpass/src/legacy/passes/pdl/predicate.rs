//! Predicate.h: the positions in the matched IR a predicate looks at, and the questions it asks
//! of them and the answers it expects, uniqued so that equal ones are one id

use alloc::string::String;
use alloc::vec::Vec;

use mlirformat::{Attribute, Type};

pub type PosId = usize;
pub type QualId = usize;

/// A position: where a value of the matched IR is, relative to the root operation
#[derive(Clone, PartialEq)]
pub enum Pos<'a> {
    Operation { parent: Option<PosId>, depth: u32 },
    Operand { op: PosId, index: u32 },
    OperandGroup { op: PosId, group: Option<u32>, variadic: bool },
    Attribute { op: PosId, name: String },
    ConstraintResult { question: QualId, index: u32 },
    Result { op: PosId, index: u32 },
    ResultGroup { op: PosId, group: Option<u32>, variadic: bool },
    Type { parent: PosId },
    AttributeLiteral(Attribute<'a>),
    TypeLiteral(Attribute<'a>),
    Users { parent: PosId, representative: bool },
    ForEach { parent: PosId, id: u32 },
}

impl Pos<'_> {
    /// `Predicates::Kind`
    pub fn kind(&self) -> u32 {
        match self {
            Pos::Operation { .. } => 0,
            Pos::Operand { .. } => 1,
            Pos::OperandGroup { .. } => 2,
            Pos::Attribute { .. } => 3,
            Pos::ConstraintResult { .. } => 4,
            Pos::Result { .. } => 5,
            Pos::ResultGroup { .. } => 6,
            Pos::Type { .. } => 7,
            Pos::AttributeLiteral(_) => 8,
            Pos::TypeLiteral(_) => 9,
            Pos::Users { .. } => 10,
            Pos::ForEach { .. } => 11,
        }
    }

    pub fn parent(&self) -> Option<PosId> {
        match self {
            Pos::Operation { parent, .. } => *parent,
            Pos::Operand { op, .. } | Pos::OperandGroup { op, .. } | Pos::Attribute { op, .. } | Pos::Result { op, .. } | Pos::ResultGroup { op, .. } => Some(*op),
            Pos::Type { parent } | Pos::Users { parent, .. } | Pos::ForEach { parent, .. } => Some(*parent),
            Pos::ConstraintResult { .. } | Pos::AttributeLiteral(_) | Pos::TypeLiteral(_) => None,
        }
    }
}

/// A question, or the answer one expects
#[derive(Clone, PartialEq)]
pub enum Qual<'a> {
    IsNotNull,
    OperationName,
    Type,
    Attribute,
    OperandCountAtLeast,
    OperandCount,
    ResultCountAtLeast,
    ResultCount,
    EqualTo(PosId),
    Constraint { name: String, args: Vec<PosId>, results: Vec<Type<'a>>, negated: bool },
    AttributeAnswer(Attribute<'a>),
    OperationNameAnswer(String),
    True,
    TypeAnswer(Attribute<'a>),
    Unsigned(u32),
}

impl Qual<'_> {
    /// `Predicates::Kind`
    pub fn kind(&self) -> u32 {
        match self {
            Qual::IsNotNull => 12,
            Qual::OperationName => 13,
            Qual::Type => 14,
            Qual::Attribute => 15,
            Qual::OperandCountAtLeast => 16,
            Qual::OperandCount => 17,
            Qual::ResultCountAtLeast => 18,
            Qual::ResultCount => 19,
            Qual::EqualTo(_) => 20,
            Qual::Constraint { .. } => 21,
            Qual::AttributeAnswer(_) => 22,
            Qual::OperationNameAnswer(_) => 24,
            Qual::True => 25,
            Qual::TypeAnswer(_) => 26,
            Qual::Unsigned(_) => 27,
        }
    }
}

/// A question and its expected answer
pub type Predicate = (QualId, QualId);

/// `PredicateUniquer` and `PredicateBuilder`
#[derive(Default)]
pub struct Preds<'a> {
    pub pos: Vec<Pos<'a>>,
    pub quals: Vec<Qual<'a>>,
}

impl<'a> Preds<'a> {
    pub fn p(&mut self, p: Pos<'a>) -> PosId {
        if let Some(i) = self.pos.iter().position(|x| *x == p) {
            return i;
        }
        self.pos.push(p);
        self.pos.len() - 1
    }

    pub fn q(&mut self, q: Qual<'a>) -> QualId {
        if let Some(i) = self.quals.iter().position(|x| *x == q) {
            return i;
        }
        self.quals.push(q);
        self.quals.len() - 1
    }

    pub fn depth(&self, p: PosId) -> u32 {
        match &self.pos[p] {
            Pos::Operation { depth, .. } => *depth,
            x => x.parent().map_or(0, |q| self.depth(q)),
        }
    }

    pub fn is_root(&self, p: PosId) -> bool {
        matches!(self.pos[p], Pos::Operation { depth: 0, .. })
    }

    /// `isOperandDefiningOp`
    pub fn is_operand_defining_op(&self, p: PosId) -> bool {
        self.pos[p].parent().is_some_and(|q| matches!(self.pos[q], Pos::Operand { .. } | Pos::OperandGroup { .. }))
    }

    pub fn root(&mut self) -> PosId {
        self.p(Pos::Operation { parent: None, depth: 0 })
    }

    /// `getOperandDefiningOp`, `getPassthroughOp`
    pub fn op_of(&mut self, parent: PosId) -> PosId {
        let depth = self.depth(parent) + 1;
        self.p(Pos::Operation { parent: Some(parent), depth })
    }

    pub fn constraint_position(&mut self, question: QualId, index: u32) -> PosId {
        self.p(Pos::ConstraintResult { question, index })
    }

    pub fn attribute(&mut self, op: PosId, name: &str) -> PosId {
        self.p(Pos::Attribute { op, name: String::from(name) })
    }

    pub fn attribute_literal(&mut self, a: Attribute<'a>) -> PosId {
        self.p(Pos::AttributeLiteral(a))
    }

    pub fn for_each(&mut self, parent: PosId, id: u32) -> PosId {
        self.p(Pos::ForEach { parent, id })
    }

    pub fn operand(&mut self, op: PosId, index: u32) -> PosId {
        self.p(Pos::Operand { op, index })
    }

    pub fn operand_group(&mut self, op: PosId, group: Option<u32>, variadic: bool) -> PosId {
        self.p(Pos::OperandGroup { op, group, variadic })
    }

    pub fn all_operands(&mut self, op: PosId) -> PosId {
        self.operand_group(op, None, true)
    }

    pub fn result(&mut self, op: PosId, index: u32) -> PosId {
        self.p(Pos::Result { op, index })
    }

    pub fn result_group(&mut self, op: PosId, group: Option<u32>, variadic: bool) -> PosId {
        self.p(Pos::ResultGroup { op, group, variadic })
    }

    pub fn all_results(&mut self, op: PosId) -> PosId {
        self.result_group(op, None, true)
    }

    pub fn type_of(&mut self, parent: PosId) -> PosId {
        self.p(Pos::Type { parent })
    }

    pub fn type_literal(&mut self, a: Attribute<'a>) -> PosId {
        self.p(Pos::TypeLiteral(a))
    }

    pub fn users(&mut self, parent: PosId, representative: bool) -> PosId {
        self.p(Pos::Users { parent, representative })
    }

    pub fn attribute_constraint(&mut self, a: Attribute<'a>) -> Predicate {
        (self.q(Qual::Attribute), self.q(Qual::AttributeAnswer(a)))
    }

    pub fn equal_to(&mut self, p: PosId) -> Predicate {
        (self.q(Qual::EqualTo(p)), self.q(Qual::True))
    }

    pub fn constraint(&mut self, name: String, args: Vec<PosId>, results: Vec<Type<'a>>, negated: bool) -> Predicate {
        (self.q(Qual::Constraint { name, args, results, negated }), self.q(Qual::True))
    }

    pub fn is_not_null(&mut self) -> Predicate {
        (self.q(Qual::IsNotNull), self.q(Qual::True))
    }

    pub fn operand_count(&mut self, n: u32) -> Predicate {
        (self.q(Qual::OperandCount), self.q(Qual::Unsigned(n)))
    }

    pub fn operand_count_at_least(&mut self, n: u32) -> Predicate {
        (self.q(Qual::OperandCountAtLeast), self.q(Qual::Unsigned(n)))
    }

    pub fn operation_name(&mut self, name: &str) -> Predicate {
        (self.q(Qual::OperationName), self.q(Qual::OperationNameAnswer(String::from(name))))
    }

    pub fn result_count(&mut self, n: u32) -> Predicate {
        (self.q(Qual::ResultCount), self.q(Qual::Unsigned(n)))
    }

    pub fn result_count_at_least(&mut self, n: u32) -> Predicate {
        (self.q(Qual::ResultCountAtLeast), self.q(Qual::Unsigned(n)))
    }

    pub fn type_constraint(&mut self, a: Attribute<'a>) -> Predicate {
        (self.q(Qual::Type), self.q(Qual::TypeAnswer(a)))
    }
}
