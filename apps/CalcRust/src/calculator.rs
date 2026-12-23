#[derive(Debug, PartialEq)]
enum Token {
    Number(f64),
    Identifier(String),
    Plus,
    Minus,
    Multiply,
    Divide,
    Power,
    Percent,
    Factorial,
    LeftParen,
    RightParen,
    Comma,
}

pub fn evaluate(expression: &str, degrees: bool) -> Result<f64, String> {
    let tokens = tokenize(expression)?;
    let mut parser = Parser {
        tokens: &tokens,
        position: 0,
        degrees,
    };
    let value = parser.parse_add_subtract()?;
    if parser.position != tokens.len() {
        return Err("Проверь выражение".to_string());
    }
    if !value.is_finite() {
        return Err("Результат не является конечным числом".to_string());
    }
    Ok(value)
}

pub fn format_value(value: f64) -> String {
    if value == 0.0 {
        return "0".to_string();
    }
    if value.abs() >= 1.0e12 || value.abs() < 1.0e-8 {
        return format!("{value:.6e}");
    }
    let formatted = format!("{value:.10}");
    formatted.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn tokenize(expression: &str) -> Result<Vec<Token>, String> {
    let characters: Vec<char> = expression.chars().collect();
    let mut tokens = Vec::new();
    let mut index = 0;

    while index < characters.len() {
        let character = characters[index];
        if character.is_whitespace() {
            index += 1;
            continue;
        }

        let token = match character {
            '+' => Some(Token::Plus),
            '-' | '−' => Some(Token::Minus),
            '*' | '×' => Some(Token::Multiply),
            '/' | '÷' => Some(Token::Divide),
            '^' => Some(Token::Power),
            '%' => Some(Token::Percent),
            '!' => Some(Token::Factorial),
            '(' => Some(Token::LeftParen),
            ')' => Some(Token::RightParen),
            ',' => Some(Token::Comma),
            _ => None,
        };
        if let Some(token) = token {
            tokens.push(token);
            index += 1;
            continue;
        }

        if character.is_ascii_digit() || character == '.' {
            let start = index;
            let mut has_exponent = false;
            index += 1;
            while index < characters.len() {
                let next = characters[index];
                if next.is_ascii_digit() || next == '.' {
                    index += 1;
                } else if matches!(next, 'e' | 'E') && !has_exponent {
                    has_exponent = true;
                    index += 1;
                    if index < characters.len() && matches!(characters[index], '+' | '-') {
                        index += 1;
                    }
                } else {
                    break;
                }
            }
            let number: String = characters[start..index].iter().collect();
            let value = number
                .parse::<f64>()
                .map_err(|_| format!("Некорректное число: {number}"))?;
            tokens.push(Token::Number(value));
            continue;
        }

        if character.is_ascii_alphabetic() {
            let start = index;
            index += 1;
            while index < characters.len() && characters[index].is_ascii_alphanumeric() {
                index += 1;
            }
            tokens.push(Token::Identifier(
                characters[start..index].iter().collect::<String>().to_ascii_lowercase(),
            ));
            continue;
        }

        return Err(format!("Неизвестный символ: {character}"));
    }

    if tokens.is_empty() {
        return Err("Введи выражение".to_string());
    }
    Ok(tokens)
}

struct Parser<'a> {
    tokens: &'a [Token],
    position: usize,
    degrees: bool,
}

impl Parser<'_> {
    fn parse_add_subtract(&mut self) -> Result<f64, String> {
        let mut value = self.parse_multiply_divide()?;
        loop {
            match self.peek() {
                Some(Token::Plus) => {
                    self.position += 1;
                    value += self.parse_multiply_divide()?;
                }
                Some(Token::Minus) => {
                    self.position += 1;
                    value -= self.parse_multiply_divide()?;
                }
                _ => return Ok(value),
            }
        }
    }

    fn parse_multiply_divide(&mut self) -> Result<f64, String> {
        let mut value = self.parse_unary()?;
        loop {
            match self.peek() {
                Some(Token::Multiply) => {
                    self.position += 1;
                    value *= self.parse_unary()?;
                }
                Some(Token::Divide) => {
                    self.position += 1;
                    let divisor = self.parse_unary()?;
                    if divisor == 0.0 {
                        return Err("На ноль делить нельзя".to_string());
                    }
                    value /= divisor;
                }
                _ => return Ok(value),
            }
        }
    }

    fn parse_unary(&mut self) -> Result<f64, String> {
        match self.peek() {
            Some(Token::Plus) => {
                self.position += 1;
                self.parse_unary()
            }
            Some(Token::Minus) => {
                self.position += 1;
                Ok(-self.parse_unary()?)
            }
            _ => self.parse_power(),
        }
    }

    fn parse_power(&mut self) -> Result<f64, String> {
        let base = self.parse_postfix()?;
        if matches!(self.peek(), Some(Token::Power)) {
            self.position += 1;
            Ok(base.powf(self.parse_unary()?))
        } else {
            Ok(base)
        }
    }

    fn parse_postfix(&mut self) -> Result<f64, String> {
        let mut value = self.parse_primary()?;
        loop {
            match self.peek() {
                Some(Token::Percent) => {
                    self.position += 1;
                    value /= 100.0;
                }
                Some(Token::Factorial) => {
                    self.position += 1;
                    value = factorial(value)?;
                }
                _ => return Ok(value),
            }
        }
    }

    fn parse_primary(&mut self) -> Result<f64, String> {
        match self.next() {
            Some(Token::Number(value)) => Ok(value),
            Some(Token::LeftParen) => {
                let value = self.parse_add_subtract()?;
                self.expect(Token::RightParen)?;
                Ok(value)
            }
            Some(Token::Identifier(name)) => match name.as_str() {
                "pi" => Ok(std::f64::consts::PI),
                "e" => Ok(std::f64::consts::E),
                _ => {
                    self.expect(Token::LeftParen)?;
                    let argument = self.parse_add_subtract()?;
                    if matches!(self.peek(), Some(Token::Comma)) {
                        return Err("Функции пока принимают один аргумент".to_string());
                    }
                    self.expect(Token::RightParen)?;
                    self.apply_function(&name, argument)
                }
            },
            Some(_) => Err("Проверь выражение".to_string()),
            None => Err("Выражение не закончено".to_string()),
        }
    }

    fn apply_function(&self, name: &str, argument: f64) -> Result<f64, String> {
        let angle = if self.degrees {
            argument.to_radians()
        } else {
            argument
        };
        let result = match name {
            "sin" => angle.sin(),
            "cos" => angle.cos(),
            "tan" => angle.tan(),
            "asin" => {
                let value = argument.asin();
                return Ok(if self.degrees { value.to_degrees() } else { value });
            }
            "acos" => {
                let value = argument.acos();
                return Ok(if self.degrees { value.to_degrees() } else { value });
            }
            "atan" => {
                let value = argument.atan();
                return Ok(if self.degrees { value.to_degrees() } else { value });
            }
            "sqrt" if argument >= 0.0 => argument.sqrt(),
            "sqrt" => return Err("Корень из отрицательного числа не определён".to_string()),
            "ln" if argument > 0.0 => argument.ln(),
            "ln" => return Err("ln определён только для положительных чисел".to_string()),
            "log" if argument > 0.0 => argument.log10(),
            "log" => return Err("log определён только для положительных чисел".to_string()),
            "log2" if argument > 0.0 => argument.log2(),
            "log2" => return Err("log2 определён только для положительных чисел".to_string()),
            "abs" => argument.abs(),
            "exp" => argument.exp(),
            "floor" => argument.floor(),
            "ceil" => argument.ceil(),
            _ => return Err(format!("Неизвестная функция: {name}")),
        };
        if result.is_finite() {
            Ok(result)
        } else {
            Err("Функция не определена для этого значения".to_string())
        }
    }

    fn expect(&mut self, expected: Token) -> Result<(), String> {
        if self.peek() == Some(&expected) {
            self.position += 1;
            Ok(())
        } else {
            Err("Проверь скобки и аргументы функции".to_string())
        }
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.position)
    }

    fn next(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.position)?;
        self.position += 1;
        Some(match token {
            Token::Number(value) => Token::Number(*value),
            Token::Identifier(name) => Token::Identifier(name.clone()),
            Token::Plus => Token::Plus,
            Token::Minus => Token::Minus,
            Token::Multiply => Token::Multiply,
            Token::Divide => Token::Divide,
            Token::Power => Token::Power,
            Token::Percent => Token::Percent,
            Token::Factorial => Token::Factorial,
            Token::LeftParen => Token::LeftParen,
            Token::RightParen => Token::RightParen,
            Token::Comma => Token::Comma,
        })
    }
}

fn factorial(value: f64) -> Result<f64, String> {
    if value < 0.0 || value.fract() != 0.0 {
        return Err("Факториал определён для целых чисел от 0".to_string());
    }
    if value > 170.0 {
        return Err("Число слишком велико для факториала".to_string());
    }
    Ok((1..=value as u64).fold(1.0, |result, number| result * number as f64))
}

#[cfg(test)]
mod tests {
    use super::{evaluate, format_value};

    #[test]
    fn respects_precedence_and_parentheses() {
        assert_eq!(evaluate("2+3*4", true).unwrap(), 14.0);
        assert_eq!(evaluate("(2+3)*4", true).unwrap(), 20.0);
    }

    #[test]
    fn supports_scientific_operations_and_degrees() {
        assert!((evaluate("sin(30)", true).unwrap() - 0.5).abs() < 1e-10);
        assert_eq!(evaluate("sqrt(81)+2^3", true).unwrap(), 17.0);
        assert_eq!(evaluate("log2(8)", true).unwrap(), 3.0);
        assert_eq!(evaluate("5!", true).unwrap(), 120.0);
        assert_eq!(evaluate("50%", true).unwrap(), 0.5);
    }

    #[test]
    fn reports_invalid_expressions() {
        assert!(evaluate("2/0", true).is_err());
        assert!(evaluate("sqrt(-1)", true).is_err());
        assert!(evaluate("1+", true).is_err());
    }

    #[test]
    fn formats_values_without_trailing_zeroes() {
        assert_eq!(format_value(12.5), "12.5");
        assert_eq!(format_value(3.0), "3");
    }
}
