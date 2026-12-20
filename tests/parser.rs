//! Интеграционные тесты синтаксического анализатора.

use set_identity_engine::parse;

#[test]
fn парсер_принимает_все_поддерживаемые_операторы() {
    for expression in [
        "A | B",
        "A & B",
        "A - B",
        "A ^ B",
        "!A",
        "¬(A ∪ B)",
        "A \\ B",
        "A △ B",
    ] {
        assert!(parse(expression).is_ok(), "не удалось разобрать: {expression}");
    }
}

#[test]
fn парсер_учитывает_скобки_и_приоритеты() {
    assert!(parse("A | B & !C").is_ok());
    assert!(parse("(A | B) & C").is_ok());
    assert!(parse("!!A").is_ok());
}

#[test]
fn парсер_возвращает_понятные_ошибки() {
    assert!(parse("A @ B").unwrap_err().message.contains("недопустимый символ"));
    assert!(parse("A )").unwrap_err().message.contains("лишняя"));
    assert!(parse("(A | B").unwrap_err().message.contains("закрывающая скобка"));
    assert!(parse("A | ").is_err());
    assert!(parse("").is_err());
}
