//! Узлы синтаксического дерева и вычисление выражений над множествами.

use crate::sets::{Set, Universe};
use std::collections::{BTreeMap, BTreeSet};

/// Дерево выражения (AST — абстрактное синтаксическое дерево).
///
/// Каждый бинарный узел хранит левое и правое подвыражения,
/// а унарный узел `Complement` — одно подвыражение.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Var(String),
    Union(Box<Expr>, Box<Expr>),
    Intersection(Box<Expr>, Box<Expr>),
    Difference(Box<Expr>, Box<Expr>),
    SymmetricDifference(Box<Expr>, Box<Expr>),
    Complement(Box<Expr>),
}

impl Expr {
    /// Добавляет имена всех переменных из дерева в переданное множество.
    /// `BTreeSet` одновременно удаляет повторы и задаёт стабильный порядок имён.
    pub fn variables(&self, out: &mut BTreeSet<String>) {
        match self {
            Expr::Var(name) => {
                out.insert(name.clone());
            }
            Expr::Complement(inner) => inner.variables(out),
            Expr::Union(left, right)
            | Expr::Intersection(left, right)
            | Expr::Difference(left, right)
            | Expr::SymmetricDifference(left, right) => {
                left.variables(out);
                right.variables(out);
            }
        }
    }

    /// Вычисляет выражение над настоящими множествами, заданными битовыми масками.
    pub fn eval_sets(
        &self,
        env: &BTreeMap<String, Set>,
        universe: Universe,
    ) -> Result<Set, String> {
        match self {
            Expr::Var(name) => env
                .get(name)
                .copied()
                .map(|value| value & universe.mask())
                .ok_or_else(|| format!("не задано множество для переменной `{name}`")),
            Expr::Complement(inner) => {
                Ok(universe.complement(inner.eval_sets(env, universe)?))
            }
            Expr::Union(left, right) => Ok(universe.union(
                left.eval_sets(env, universe)?,
                right.eval_sets(env, universe)?,
            )),
            Expr::Intersection(left, right) => Ok(universe.intersection(
                left.eval_sets(env, universe)?,
                right.eval_sets(env, universe)?,
            )),
            Expr::Difference(left, right) => Ok(universe.difference(
                left.eval_sets(env, universe)?,
                right.eval_sets(env, universe)?,
            )),
            Expr::SymmetricDifference(left, right) => Ok(universe.symmetric_difference(
                left.eval_sets(env, universe)?,
                right.eval_sets(env, universe)?,
            )),
        }
    }

    /// Вычисляет принадлежность одного фиксированного элемента результату.
    ///
    /// При таком вычислении каждое множество заменяется одним `bool`:
    /// `true` означает, что рассматриваемый элемент входит в множество.
    pub(crate) fn eval_bool(
        &self,
        assignment: &BTreeMap<String, bool>,
    ) -> Result<bool, String> {
        match self {
            Expr::Var(name) => assignment
                .get(name)
                .copied()
                .ok_or_else(|| format!("не задано булево значение переменной `{name}`")),
            Expr::Complement(inner) => Ok(!inner.eval_bool(assignment)?),
            Expr::Union(left, right) => {
                Ok(left.eval_bool(assignment)? || right.eval_bool(assignment)?)
            }
            Expr::Intersection(left, right) => {
                Ok(left.eval_bool(assignment)? && right.eval_bool(assignment)?)
            }
            Expr::Difference(left, right) => {
                Ok(left.eval_bool(assignment)? && !right.eval_bool(assignment)?)
            }
            Expr::SymmetricDifference(left, right) => {
                Ok(left.eval_bool(assignment)? ^ right.eval_bool(assignment)?)
            }
        }
    }
}
