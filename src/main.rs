use std::{env, process::ExitCode};

const USAGE: &str = "Usage: sf-unicorn <first integer> <second integer>";

fn add_from_args(args: &[String]) -> Result<i64, String> {
    let [first, second] = args else {
        return Err(USAGE.to_owned());
    };

    let first = first
        .parse::<i64>()
        .map_err(|error| format!("invalid first integer '{first}': {error}"))?;
    let second = second
        .parse::<i64>()
        .map_err(|error| format!("invalid second integer '{second}': {error}"))?;

    first
        .checked_add(second)
        .ok_or_else(|| "addition overflowed the supported 64-bit integer range".to_owned())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();

    match add_from_args(&args) {
        Ok(sum) => {
            println!("{sum}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn adds_two_integers() {
        assert_eq!(add_from_args(&args(&["12", "30"])), Ok(42));
    }

    #[test]
    fn adds_negative_integers() {
        assert_eq!(add_from_args(&args(&["-7", "2"])), Ok(-5));
    }

    #[test]
    fn requires_exactly_two_arguments() {
        assert_eq!(add_from_args(&args(&["1"])), Err(USAGE.to_owned()));
        assert_eq!(
            add_from_args(&args(&["1", "2", "3"])),
            Err(USAGE.to_owned())
        );
    }

    #[test]
    fn rejects_an_invalid_first_integer() {
        let error = add_from_args(&args(&["one", "2"])).unwrap_err();

        assert!(error.starts_with("invalid first integer 'one':"));
    }

    #[test]
    fn rejects_an_invalid_second_integer() {
        let error = add_from_args(&args(&["1", "two"])).unwrap_err();

        assert!(error.starts_with("invalid second integer 'two':"));
    }

    #[test]
    fn reports_overflow() {
        assert_eq!(
            add_from_args(&args(&[&i64::MAX.to_string(), "1"])),
            Err("addition overflowed the supported 64-bit integer range".to_owned())
        );
    }
}
