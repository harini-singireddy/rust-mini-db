use std::fmt;

/// A parsed command from user input.
#[derive(Debug, PartialEq)]
pub enum Command {
    Set(String, String),
    Get(String),
    Del(String),
    Invalid(String),
}

/// Errors that can occur while parsing a command.
#[derive(Debug, PartialEq)]
pub enum ParseError {
    Empty,
    UnknownCommand(String),
    MissingArgument(&'static str),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Empty => write!(f, "empty input"),
            ParseError::UnknownCommand(cmd) => write!(f, "unknown command: {}", cmd),
            ParseError::MissingArgument(arg) => write!(f, "missing argument: {}", arg),
        }
    }
}

impl std::error::Error for ParseError {}

/// Parse a single line of input into a Command.
pub fn parse(input: &str) -> Result<Command, ParseError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(ParseError::Empty);
    }

    let mut parts = trimmed.split_whitespace();
    let cmd = parts.next().ok_or(ParseError::Empty)?;

    match cmd {
        "SET" => {
            let key = parts.next().ok_or(ParseError::MissingArgument("key"))?;
            let value = parts.next().ok_or(ParseError::MissingArgument("value"))?;
            Ok(Command::Set(key.to_string(), value.to_string()))
        }
        "GET" => {
            let key = parts.next().ok_or(ParseError::MissingArgument("key"))?;
            Ok(Command::Get(key.to_string()))
        }
        "DEL" => {
            let key = parts.next().ok_or(ParseError::MissingArgument("key"))?;
            Ok(Command::Del(key.to_string()))
        }
        other => Ok(Command::Invalid(other.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_set() {
        assert_eq!(
            parse("SET name Rust"),
            Ok(Command::Set("name".into(), "Rust".into()))
        );
    }

    #[test]
    fn parse_get() {
        assert_eq!(parse("GET name"), Ok(Command::Get("name".into())));
    }

    #[test]
    fn parse_del() {
        assert_eq!(parse("DEL name"), Ok(Command::Del("name".into())));
    }

    #[test]
    fn parse_empty_is_error() {
        assert_eq!(parse("   "), Err(ParseError::Empty));
    }

    #[test]
    fn parse_set_missing_value() {
        assert_eq!(parse("SET key"), Err(ParseError::MissingArgument("value")));
    }

    #[test]
    fn parse_unknown_command() {
        assert_eq!(parse("FOO bar"), Ok(Command::Invalid("FOO".into())));
    }

    #[test]
    fn error_display() {
        assert_eq!(
            ParseError::MissingArgument("key").to_string(),
            "missing argument: key"
        );
    }
}
