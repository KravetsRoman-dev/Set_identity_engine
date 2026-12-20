//! Консольный интерфейс программы.
//!
//! Поддерживаются три режима:
//! - `demo` — демонстрация законов и контрпримеров;
//! - `check` — проверка пользовательского равенства;
//! - `bench` — измерение времени двух алгоритмов.

use set_identity_engine::{
    check_elementwise, check_exhaustive, format_verdict, parse, Universe, Verdict,
};
use std::env;
use std::time::Instant;

/// Печатает справку по доступным командам.
fn print_usage() {
    eprintln!(
        "Использование:\n\
         cargo run --release -- demo\n\
         cargo run --release -- check <n> <левая часть> = <правая часть>\n\
         cargo run --release -- bench [max_n]\n\n\
         Операторы: | (объединение), & (пересечение), - (разность),\n\
         ^ (симметрическая разность), ! (дополнение).\n\
         Приоритет от высокого к низкому: !, затем & и -, затем ^, затем |."
    );
}

/// Разбирает обе части равенства и проверяет их двумя алгоритмами.
fn check(universe_size: usize, left_text: &str, right_text: &str) -> Result<(), String> {
    let universe = Universe::new(universe_size).map_err(|error| error.to_string())?;
    let left = parse(left_text).map_err(|error| error.to_string())?;
    let right = parse(right_text).map_err(|error| error.to_string())?;

    // Сначала запускаем эталонный полный перебор.
    let started = Instant::now();
    let exhaustive = check_exhaustive(&left, &right, universe)
        .map_err(|error| error.to_string())?;
    let exhaustive_time = started.elapsed();

    // Затем запускаем оптимизированную проверку по булевым наборам.
    let started = Instant::now();
    let elementwise = check_elementwise(&left, &right, universe)
        .map_err(|error| error.to_string())?;
    let elementwise_time = started.elapsed();

    println!("Полный перебор:\n{}", format_verdict(&exhaustive, universe));
    println!("Время полного перебора: {exhaustive_time:?}\n");
    println!("Оптимизированный алгоритм:\n{}", format_verdict(&elementwise, universe));
    println!("Время оптимизированного алгоритма: {elementwise_time:?}");

    // Проверяем согласованность двух реализаций по самому вердикту.
    let exhaustive_is_identity = matches!(exhaustive, Verdict::Identity { .. });
    let elementwise_is_identity = matches!(elementwise, Verdict::Identity { .. });
    if exhaustive_is_identity != elementwise_is_identity {
        return Err("внутренняя ошибка: алгоритмы вернули разные вердикты".into());
    }

    Ok(())
}

/// Показывает проверку законов и примеров равенств из задания.
fn demo() -> Result<(), String> {
    let examples = [
        ("Первый закон де Моргана", "!(A | B)", "!A & !B"),
        ("Второй закон де Моргана", "!(A & B)", "!A | !B"),
        (
            "Дистрибутивность",
            "A & (B | C)",
            "(A & B) | (A & C)",
        ),
        ("Двойное дополнение", "!!A", "A"),
        ("Разность не равна исходному множеству", "A - B", "A"),
        ("Коммутативность симметрической разности", "A ^ B", "B ^ A"),
        (
            "Неассоциативность разности",
            "(A - B) - C",
            "A - (B - C)",
        ),
    ];

    let universe = Universe::new(3).map_err(|error| error.to_string())?;

    for (title, left_text, right_text) in examples {
        let left = parse(left_text).map_err(|error| error.to_string())?;
        let right = parse(right_text).map_err(|error| error.to_string())?;
        let verdict = check_elementwise(&left, &right, universe)
            .map_err(|error| error.to_string())?;

        println!("\n{title}: {left_text} = {right_text}");
        println!("{}", format_verdict(&verdict, universe));
    }

    Ok(())
}

/// Измеряет время работы старого и нового алгоритмов для четырёх переменных.
///
/// Наибольший размер универсума ограничен 8, чтобы параметры эксперимента
/// соответствовали заданию. При n = 8 полный перебор проверяет 2^32 вариантов
/// и может выполняться очень долго.
fn bench(max_n: usize) -> Result<(), String> {
    if !(1..=8).contains(&max_n) {
        return Err("для бенчмарка max_n должен находиться в диапазоне от 1 до 8".into());
    }

    // В обеих частях присутствуют ровно четыре переменные: A, B, C и D.
    // Выражения эквивалентны благодаря коммутативности объединения.
    let left = parse("A | B | C | D").map_err(|error| error.to_string())?;
    let right = parse("D | C | B | A").map_err(|error| error.to_string())?;

    println!("Бенчмарк для k = 4: A | B | C | D = D | C | B | A");
    println!("n; полный_перебор_вариантов; время_полного; оптимизированных_вариантов; время_оптимизированного");

    for n in 1..=max_n {
        let universe = Universe::new(n).map_err(|error| error.to_string())?;

        let started = Instant::now();
        let old_result = check_exhaustive(&left, &right, universe)
            .map_err(|error| error.to_string())?;
        let old_time = started.elapsed();

        let started = Instant::now();
        let new_result = check_elementwise(&left, &right, universe)
            .map_err(|error| error.to_string())?;
        let new_time = started.elapsed();

        let old_cases = match old_result {
            Verdict::Identity {
                checked_assignments,
            } => checked_assignments,
            Verdict::NotIdentity { checked_cases, .. } => checked_cases,
        };
        let new_cases = match new_result {
            Verdict::Identity {
                checked_assignments,
            } => checked_assignments,
            Verdict::NotIdentity { checked_cases, .. } => checked_cases,
        };

        println!("{n}; {old_cases}; {old_time:?}; {new_cases}; {new_time:?}");
    }

    Ok(())
}

/// Точка входа: выбирает режим по первому аргументу командной строки.
fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    let result = match args.first().map(String::as_str) {
        Some("demo") => demo(),
        Some("check") => {
            // Ищем отдельный аргумент `=`. Благодаря этому выражения могут
            // содержать пробелы и передаваться несколькими аргументами.
            let separator = args.iter().position(|argument| argument == "=");
            match separator {
                Some(index) if args.len() >= 5 && index > 2 && index + 1 < args.len() => {
                    let universe_size = args[1]
                        .parse::<usize>()
                        .map_err(|_| "размер универсума должен быть целым числом".to_string());
                    universe_size.and_then(|n| {
                        check(n, &args[2..index].join(" "), &args[index + 1..].join(" "))
                    })
                }
                _ => {
                    print_usage();
                    Err("ожидался формат: check <n> <левая часть> = <правая часть>".into())
                }
            }
        }
        Some("bench") => {
            let max_n = args.get(1).map_or(Ok(8), |value| value.parse::<usize>())
                .map_err(|_| "max_n должен быть целым числом".to_string());
            max_n.and_then(bench)
        }
        _ => {
            print_usage();
            return;
        }
    };

    if let Err(error) = result {
        eprintln!("Ошибка: {error}");
        std::process::exit(1);
    }
}
