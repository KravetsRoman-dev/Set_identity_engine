//! Алгоритмы проверки равенства двух выражений над множествами.

use crate::expr::Expr;
use crate::sets::{Set, SetError, Universe};
use std::collections::{BTreeMap, BTreeSet};

/// Контрпример: присваивание переменным конкретных множеств,
/// при котором значения левой и правой частей различаются.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Counterexample {
    pub sets: BTreeMap<String, Set>,
    pub left_value: Set,
    pub right_value: Set,
}

/// Результат проверки тождества.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// Равенство выполняется для всех рассмотренных присваиваний.
    Identity { checked_assignments: u128 },
    /// Найдено присваивание, на котором левая и правая части различаются.
    NotIdentity {
        counterexample: Counterexample,
        checked_cases: u128,
    },
}

/// Собирает имена переменных обеих частей равенства без повторений.
fn variable_names(left: &Expr, right: &Expr) -> Vec<String> {
    let mut names = BTreeSet::new();
    left.variables(&mut names);
    right.variables(&mut names);
    names.into_iter().collect()
}

/// Вычисляет число всех присваиваний: `(2^n)^k = 2^(n*k)`.
fn exhaustive_assignment_count(variable_count: usize, universe_size: usize) -> Result<u128, SetError> {
    let exponent = variable_count
        .checked_mul(universe_size)
        .ok_or(SetError::EnumerationTooLarge)?;

    // u128 может хранить степени двойки только с показателем от 0 до 127.
    if exponent >= 128 {
        return Err(SetError::EnumerationTooLarge);
    }
    Ok(1u128 << exponent)
}

/// Эталонный алгоритм: перебирает все возможные присваивания множеств переменным.
///
/// Для `k` переменных и универсума из `n` элементов проверяется `2^(n*k)` вариантов.
pub fn check_exhaustive(
    left: &Expr,
    right: &Expr,
    universe: Universe,
) -> Result<Verdict, SetError> {
    let names = variable_names(left, right);
    let total = exhaustive_assignment_count(names.len(), universe.size())?;

    // Каждое целое число от 0 до 2^n - 1 кодирует одно подмножество универсума.
    // Используем u128 для количества вариантов, чтобы корректно обработать n = 64.
    let subsets_per_variable = 1u128 << universe.size();
    let mut environment = BTreeMap::new();

    for code in 0..total {
        let mut remainder = code;
        environment.clear();

        // Разбиваем общий номер присваивания на k цифр в системе счисления
        // с основанием 2^n. Каждая цифра задаёт множество одной переменной.
        for name in &names {
            let set_value = (remainder % subsets_per_variable) as Set;
            remainder /= subsets_per_variable;
            environment.insert(name.clone(), set_value);
        }

        // Все переменные уже добавлены в окружение, поэтому ошибки здесь означали
        // бы внутреннюю ошибку реализации, а не некорректный пользовательский ввод.
        let left_value = left
            .eval_sets(&environment, universe)
            .expect("для каждой переменной создано значение");
        let right_value = right
            .eval_sets(&environment, universe)
            .expect("для каждой переменной создано значение");

        if left_value != right_value {
            return Ok(Verdict::NotIdentity {
                counterexample: Counterexample {
                    sets: environment,
                    left_value,
                    right_value,
                },
                checked_cases: code + 1,
            });
        }
    }

    Ok(Verdict::Identity {
        checked_assignments: total,
    })
}

/// Оптимизированная проверка: перебирает булевы варианты принадлежности одного элемента.
///
/// Для непустого универсума достаточно `2^k` наборов. При несовпадении
/// строится контрпример на элементе с номером 0.
pub fn check_elementwise(
    left: &Expr,
    right: &Expr,
    universe: Universe,
) -> Result<Verdict, SetError> {
    let names = variable_names(left, right);

    // Количество булевых наборов должно помещаться в u128.
    if names.len() >= 128 {
        return Err(SetError::EnumerationTooLarge);
    }
    let pattern_count = 1u128 << names.len();

    // В пустом универсуме существует ровно одно подмножество — пустое множество.
    // Поэтому любые два выражения над такими множествами равны.
    if universe.size() == 0 {
        return Ok(Verdict::Identity {
            checked_assignments: 1,
        });
    }

    for pattern in 0..pattern_count {
        let mut boolean_environment = BTreeMap::new();
        let mut set_environment = BTreeMap::new();

        // Бит i отвечает за принадлежность рассматриваемого элемента
        // множеству, соответствующему переменной names[i].
        for (i, name) in names.iter().enumerate() {
            let belongs = (pattern & (1u128 << i)) != 0;
            boolean_environment.insert(name.clone(), belongs);

            // Для контрпримера достаточно одного элемента универсума.
            // Если булево значение истинно, кладём элемент 0 в множество.
            set_environment.insert(name.clone(), if belongs { 1 } else { 0 });
        }

        let left_contains_element = left
            .eval_bool(&boolean_environment)
            .expect("для каждой переменной создано булево значение");
        let right_contains_element = right
            .eval_bool(&boolean_environment)
            .expect("для каждой переменной создано булево значение");

        if left_contains_element != right_contains_element {
            return Ok(Verdict::NotIdentity {
                counterexample: Counterexample {
                    sets: set_environment,
                    left_value: if left_contains_element { 1 } else { 0 },
                    right_value: if right_contains_element { 1 } else { 0 },
                },
                checked_cases: pattern + 1,
            });
        }
    }

    Ok(Verdict::Identity {
        checked_assignments: pattern_count,
    })
}

/// Формирует удобное для печати описание результата проверки.
pub fn format_verdict(verdict: &Verdict, universe: Universe) -> String {
    match verdict {
        Verdict::Identity {
            checked_assignments,
        } => format!(
            "Тождество верно. Проверено вариантов: {checked_assignments}."
        ),
        Verdict::NotIdentity {
            counterexample,
            checked_cases,
        } => {
            let mut lines = vec![format!(
                "Тождество неверно. Контрпример найден после {checked_cases} проверок:"
            )];

            for (name, value) in &counterexample.sets {
                lines.push(format!("  {name} = {}", universe.format_set(*value)));
            }
            lines.push(format!(
                "  Левая часть = {}",
                universe.format_set(counterexample.left_value)
            ));
            lines.push(format!(
                "  Правая часть = {}",
                universe.format_set(counterexample.right_value)
            ));
            lines.join("\n")
        }
    }
}
