//! Интеграционные тесты алгоритмов проверки тождеств.

use set_identity_engine::{check_elementwise, check_exhaustive, parse, Verdict, Universe};

fn проверить_оба_алгоритма(left_text: &str, right_text: &str, ожидается_тождество: bool) {
    let universe = Universe::new(3).unwrap();
    let left = parse(left_text).unwrap();
    let right = parse(right_text).unwrap();

    let полный = check_exhaustive(&left, &right, universe).unwrap();
    let быстрый = check_elementwise(&left, &right, universe).unwrap();

    assert_eq!(
        matches!(полный, Verdict::Identity { .. }),
        ожидается_тождество,
        "неожиданный результат полного перебора для {left_text} = {right_text}"
    );
    assert_eq!(
        matches!(быстрый, Verdict::Identity { .. }),
        ожидается_тождество,
        "неожиданный результат оптимизированного алгоритма для {left_text} = {right_text}"
    );
}

#[test]
fn проверяются_законы_множеств() {
    for (left, right) in [
        ("!(A | B)", "!A & !B"),
        ("!(A & B)", "!A | !B"),
        ("A & (B | C)", "(A & B) | (A & C)"),
        ("!!A", "A"),
        ("A ^ B", "B ^ A"),
    ] {
        проверить_оба_алгоритма(left, right, true);
    }
}

#[test]
fn обнаруживаются_неверные_равенства() {
    проверить_оба_алгоритма("A - B", "A", false);
    проверить_оба_алгоритма("(A - B) - C", "A - (B - C)", false);
}

#[test]
fn оптимизированный_алгоритм_возвращает_конкретный_контрпример() {
    let universe = Universe::new(2).unwrap();
    let left = parse("A - B").unwrap();
    let right = parse("A").unwrap();

    let result = check_elementwise(&left, &right, universe).unwrap();
    let Verdict::NotIdentity { counterexample, .. } = result else {
        panic!("ожидался контрпример");
    };

    assert_ne!(counterexample.left_value, counterexample.right_value);
    assert!(counterexample.sets.contains_key("A"));
    assert!(counterexample.sets.contains_key("B"));
}

#[test]
fn пустой_универсум_содержит_только_пустое_множество() {
    let universe = Universe::new(0).unwrap();
    let left = parse("A").unwrap();
    let right = parse("!A").unwrap();

    assert!(matches!(
        check_elementwise(&left, &right, universe).unwrap(),
        Verdict::Identity {
            checked_assignments: 1
        }
    ));
    assert!(matches!(
        check_exhaustive(&left, &right, universe).unwrap(),
        Verdict::Identity {
            checked_assignments: 1
        }
    ));
}

#[test]
fn количество_проверок_соответствует_формулам_сложности() {
    let left = parse("A | B | C | D").unwrap();
    let right = parse("D | C | B | A").unwrap();

    // Полный перебор проверяем на небольшом универсуме, чтобы тест
    // завершался быстро и не заставлял cargo test выполнять миллионы шагов.
    // При n = 2 и k = 4 число присваиваний равно 2^(2*4) = 256.
    let small_universe = Universe::new(2).unwrap();
    assert!(matches!(
        check_exhaustive(&left, &right, small_universe).unwrap(),
        Verdict::Identity {
            checked_assignments: 256
        }
    ));

    // Для требуемых в задании параметров n = 6, k = 4 проверяем
    // оптимизированный алгоритм: он перебирает только 2^4 = 16 наборов.
    let required_universe = Universe::new(6).unwrap();
    assert!(matches!(
        check_elementwise(&left, &right, required_universe).unwrap(),
        Verdict::Identity {
            checked_assignments: 16
        }
    ));

    // Отдельно фиксируем теоретическое количество вариантов старого алгоритма:
    // 2^(6*4) = 16_777_216. Полный перебор этого объёма оставляем для бенчмарка,
    // а не для автоматического набора тестов.
    assert_eq!(1u128 << (6 * 4), 16_777_216);
}
