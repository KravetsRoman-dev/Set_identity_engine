//! Библиотека для работы с конечными множествами и проверки тождеств.
//!
//! Реализация разделена на модули:
//! - `sets` — универсум и операции над множествами;
//! - `expr` — дерево выражения и его вычисление;
//! - `parser` — разбор текстовой записи выражений;
//! - `checker` — полный и оптимизированный алгоритмы проверки.

pub mod checker;
pub mod expr;
pub mod parser;
pub mod sets;

// Повторно экспортируем основные типы и функции, чтобы ими было удобно
// пользоваться из `main.rs`, тестов и сторонних программ.
pub use checker::{
    check_elementwise, check_exhaustive, format_verdict, Counterexample, Verdict,
};
pub use expr::Expr;
pub use parser::{parse, ParseError};
pub use sets::{Set, SetError, Universe};
