//! Представление конечных множеств и операции над ними.

use std::fmt;

/// Множество хранится как битовая маска: бит `i` равен единице,
/// если элемент с номером `i` входит в множество.
pub type Set = u64;

/// Ошибки, которые могут возникнуть при работе с конечным универсумом.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SetError {
    /// Для хранения универсума требуется больше 64 бит.
    UniverseTooLarge(usize),
    /// Запрошен элемент, номер которого не входит в универсум.
    ElementOutOfRange(usize),
    /// Количество вариантов не представимо или результат нельзя выделить в памяти.
    EnumerationTooLarge,
}

impl fmt::Display for SetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SetError::UniverseTooLarge(n) => {
                write!(f, "мощность универсума {n} превышает поддерживаемые 64 элемента")
            }
            SetError::ElementOutOfRange(i) => {
                write!(f, "элемент с номером {i} не принадлежит универсуму")
            }
            SetError::EnumerationTooLarge => {
                write!(f, "число вариантов слишком велико или для результата не удалось выделить память")
            }
        }
    }
}

impl std::error::Error for SetError {}

/// Конечный универсум `{0, 1, ..., n - 1}`.
///
/// Поле `mask` содержит единицы только на позициях элементов универсума.
/// Оно позволяет отсекать посторонние биты после операций над `u64`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Universe {
    n: usize,
    mask: Set,
}

impl Universe {
    /// Создаёт универсум из `n` элементов. Максимальный размер — 64.
    pub fn new(n: usize) -> Result<Self, SetError> {
        if n > 64 {
            return Err(SetError::UniverseTooLarge(n));
        }

        // Отдельно обрабатываем 0 и 64: сдвиг u64 на 64 бита недопустим.
        let mask = match n {
            0 => 0,
            64 => u64::MAX,
            _ => (1u64 << n) - 1,
        };

        Ok(Self { n, mask })
    }

    /// Возвращает количество элементов универсума.
    pub fn size(self) -> usize {
        self.n
    }

    /// Возвращает битовую маску всего универсума.
    pub fn mask(self) -> Set {
        self.mask
    }

    /// Создаёт одноэлементное множество `{i}`.
    pub fn singleton(self, i: usize) -> Result<Set, SetError> {
        if i >= self.n {
            return Err(SetError::ElementOutOfRange(i));
        }
        Ok(1u64 << i)
    }

    /// Объединение: элемент входит в результат, если он входит хотя бы в одно множество.
    pub fn union(self, a: Set, b: Set) -> Set {
        (a | b) & self.mask
    }

    /// Пересечение: элемент входит в результат, если он входит в оба множества.
    pub fn intersection(self, a: Set, b: Set) -> Set {
        (a & b) & self.mask
    }

    /// Разность: из `a` удаляются все элементы, которые входят в `b`.
    pub fn difference(self, a: Set, b: Set) -> Set {
        (a & !b) & self.mask
    }

    /// Симметрическая разность: элементы, входящие ровно в одно из множеств.
    pub fn symmetric_difference(self, a: Set, b: Set) -> Set {
        (a ^ b) & self.mask
    }

    /// Дополнение множества относительно текущего универсума.
    pub fn complement(self, a: Set) -> Set {
        (!a) & self.mask
    }

    /// Проверяет, является ли `a` подмножеством `b`.
    pub fn is_subset(self, a: Set, b: Set) -> bool {
        (a & !b & self.mask) == 0
    }

    /// Возвращает количество элементов множества.
    pub fn cardinality(self, a: Set) -> u32 {
        (a & self.mask).count_ones()
    }

    /// Строит степенное множество — список всех подмножеств `a`.
    ///
    /// Для множества из `r` элементов результат содержит `2^r` масок,
    /// поэтому операция требует экспоненциального объёма памяти.
    pub fn power_set(self, a: Set) -> Result<Vec<Set>, SetError> {
        let a = a & self.mask;
        let elements: Vec<usize> = (0..self.n)
            .filter(|&i| (a & (1u64 << i)) != 0)
            .collect();

        let count = 1usize
            .checked_shl(elements.len() as u32)
            .ok_or(SetError::EnumerationTooLarge)?;

        let mut result = Vec::new();
        result
            .try_reserve_exact(count)
            .map_err(|_| SetError::EnumerationTooLarge)?;

        // Номер `subset_code` задаёт, какие элементы исходного множества
        // должны войти в очередное подмножество.
        for subset_code in 0..count {
            let mut subset = 0u64;
            for (bit, &element) in elements.iter().enumerate() {
                if (subset_code & (1usize << bit)) != 0 {
                    subset |= 1u64 << element;
                }
            }
            result.push(subset);
        }

        Ok(result)
    }

    /// Преобразует битовую маску в строку вида `{0, 2, 4}`.
    pub fn format_set(self, set: Set) -> String {
        let values: Vec<String> = (0..self.n)
            .filter(|&i| (set & (1u64 << i)) != 0)
            .map(|i| i.to_string())
            .collect();
        format!("{{{}}}", values.join(", "))
    }
}
