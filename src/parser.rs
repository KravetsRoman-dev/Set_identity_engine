//! Лексический и синтаксический анализатор выражений над множествами.

use crate::expr::Expr;
use std::fmt;

/// Ошибка разбора с позицией символа, на котором обнаружена проблема.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    /// Позиция символа в исходной строке (нумерация с нуля, по символам).
    pub position: usize,
    /// Понятное человеку описание ошибки.
    pub message: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "ошибка разбора в позиции {}: {}",
            self.position, self.message
        )
    }
}

impl std::error::Error for ParseError {}

/// Типы лексем, которые распознаёт лексический анализатор.
#[derive(Debug, Clone, PartialEq, Eq)]
enum TokenKind {
    Ident(String),
    Union,
    Intersection,
    Difference,
    SymmetricDifference,
    Not,
    LeftParen,
    RightParen,
    End,
}

/// Лексема вместе с её позицией в исходном тексте.
#[derive(Debug, Clone)]
struct Token {
    kind: TokenKind,
    position: usize,
}

/// Разбивает исходную строку на переменные, операторы и скобки.
fn tokenize(input: &str) -> Result<Vec<Token>, ParseError> {
    let chars: Vec<char> = input.chars().collect();
    let mut index = 0;
    let mut tokens = Vec::new();

    while index < chars.len() {
        let current = chars[index];

        if current.is_whitespace() {
            index += 1;
            continue;
        }

        let start = index;
        let kind = match current {
            '|' | '∪' | '+' => {
                index += 1;
                TokenKind::Union
            }
            '&' | '∩' => {
                index += 1;
                TokenKind::Intersection
            }
            '-' | '\\' | '∖' => {
                index += 1;
                TokenKind::Difference
            }
            '^' | '△' => {
                index += 1;
                TokenKind::SymmetricDifference
            }
            '!' | '~' | '¬' | '¯' => {
                index += 1;
                TokenKind::Not
            }
            '(' => {
                index += 1;
                TokenKind::LeftParen
            }
            ')' => {
                index += 1;
                TokenKind::RightParen
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                index += 1;
                while index < chars.len()
                    && (chars[index].is_ascii_alphanumeric() || chars[index] == '_')
                {
                    index += 1;
                }
                TokenKind::Ident(chars[start..index].iter().collect())
            }
            _ => {
                return Err(ParseError {
                    position: index,
                    message: format!("недопустимый символ `{current}`"),
                });
            }
        };

        tokens.push(Token {
            kind,
            position: start,
        });
    }

    // Конечная лексема упрощает проверку того, что строка разобрана полностью.
    tokens.push(Token {
        kind: TokenKind::End,
        position: chars.len(),
    });
    Ok(tokens)
}

struct Parser {
    tokens: Vec<Token>,
    index: usize,
}

impl Parser {
    /// Возвращает текущую лексему, не продвигая позицию.
    fn current(&self) -> &Token {
        &self.tokens[self.index]
    }

    /// Возвращает текущую лексему и переходит к следующей.
    fn take(&mut self) -> Token {
        let token = self.tokens[self.index].clone();
        self.index += 1;
        token
    }

    /// Разбирает выражение верхнего уровня и проверяет отсутствие лишних токенов.
    fn parse(mut self) -> Result<Expr, ParseError> {
        let expression = self.parse_union()?;

        if self.current().kind != TokenKind::End {
            let token = self.current();
            let message = if token.kind == TokenKind::RightParen {
                "лишняя закрывающая скобка `)`"
            } else {
                "неожиданный токен после завершения выражения"
            };
            return Err(ParseError {
                position: token.position,
                message: message.into(),
            });
        }

        Ok(expression)
    }

    // Уровни разбора соответствуют приоритетам: объединение имеет наименьший,
    // унарное дополнение — наибольший приоритет.
    // Объединение: A | B | C разбирается как (A | B) | C.
    fn parse_union(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_symmetric_difference()?;

        while self.current().kind == TokenKind::Union {
            self.take();
            let right = self.parse_symmetric_difference()?;
            left = Expr::Union(Box::new(left), Box::new(right));
        }

        Ok(left)
    }

    // Симметрическая разность имеет приоритет выше объединения.
    fn parse_symmetric_difference(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_intersection()?;

        while self.current().kind == TokenKind::SymmetricDifference {
            self.take();
            let right = self.parse_intersection()?;
            left = Expr::SymmetricDifference(Box::new(left), Box::new(right));
        }

        Ok(left)
    }

    // Пересечение и разность имеют одинаковый приоритет и левоассоциативны.
    fn parse_intersection(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_unary()?;

        loop {
            let operator = self.current().kind.clone();
            if operator != TokenKind::Intersection && operator != TokenKind::Difference {
                break;
            }

            self.take();
            let right = self.parse_unary()?;
            left = match operator {
                TokenKind::Intersection => Expr::Intersection(Box::new(left), Box::new(right)),
                TokenKind::Difference => Expr::Difference(Box::new(left), Box::new(right)),
                _ => unreachable!("цикл пропускает все остальные типы операторов"),
            };
        }

        Ok(left)
    }

    // Унарное дополнение может повторяться: !!A.
    fn parse_unary(&mut self) -> Result<Expr, ParseError> {
        if self.current().kind == TokenKind::Not {
            self.take();
            return Ok(Expr::Complement(Box::new(self.parse_unary()?)));
        }
        self.parse_primary()
    }

    // Базовый элемент выражения: переменная или выражение в скобках.
    fn parse_primary(&mut self) -> Result<Expr, ParseError> {
        let token = self.take();

        match token.kind {
            TokenKind::Ident(name) => Ok(Expr::Var(name)),
            TokenKind::LeftParen => {
                let expression = self.parse_union()?;
                if self.current().kind != TokenKind::RightParen {
                    return Err(ParseError {
                        position: self.current().position,
                        message: "ожидалась закрывающая скобка `)`".into(),
                    });
                }
                self.take();
                Ok(expression)
            }
            TokenKind::RightParen => Err(ParseError {
                position: token.position,
                message: "лишняя закрывающая скобка `)`".into(),
            }),
            _ => Err(ParseError {
                position: token.position,
                message: "ожидалась переменная, дополнение или открывающая скобка".into(),
            }),
        }
    }
}

/// Разбирает строку с выражением и возвращает его синтаксическое дерево.
pub fn parse(input: &str) -> Result<Expr, ParseError> {
    Parser {
        tokens: tokenize(input)?,
        index: 0,
    }
    .parse()
}
