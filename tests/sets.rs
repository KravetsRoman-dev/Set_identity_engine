//! Интеграционные тесты операций над конечными множествами.

use set_identity_engine::{SetError, Universe};

#[test]
fn операции_над_множествами_работают_корректно() {
    let universe = Universe::new(4).unwrap();
    let a = 0b0101;
    let b = 0b0110;

    assert_eq!(universe.union(a, b), 0b0111);
    assert_eq!(universe.intersection(a, b), 0b0100);
    assert_eq!(universe.difference(a, b), 0b0001);
    assert_eq!(universe.symmetric_difference(a, b), 0b0011);
    assert_eq!(universe.complement(a), 0b1010);
}

#[test]
fn проверка_включения_и_мощности() {
    let universe = Universe::new(5).unwrap();
    assert!(universe.is_subset(0b00101, 0b10101));
    assert!(!universe.is_subset(0b10101, 0b00101));
    assert_eq!(universe.cardinality(0b10101), 3);
}

#[test]
fn степенное_множество_содержит_все_подмножества() {
    let universe = Universe::new(4).unwrap();
    let power_set = universe.power_set(0b0101).unwrap();

    assert_eq!(power_set.len(), 4);
    assert!(power_set.contains(&0));
    assert!(power_set.contains(&0b0001));
    assert!(power_set.contains(&0b0100));
    assert!(power_set.contains(&0b0101));
}

#[test]
fn корректно_обрабатываются_границы_универсума() {
    assert!(matches!(Universe::new(65), Err(SetError::UniverseTooLarge(65))));
    assert_eq!(Universe::new(0).unwrap().mask(), 0);
    assert_eq!(Universe::new(64).unwrap().mask(), u64::MAX);
    assert!(matches!(
        Universe::new(3).unwrap().singleton(3),
        Err(SetError::ElementOutOfRange(3))
    ));
}
