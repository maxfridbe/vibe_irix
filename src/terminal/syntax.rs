//! Small command-line grammar; deliberately not a POSIX shell interpreter.
pub(super) struct Pipeline {
    pub commands: Vec<Vec<String>>,
    pub redirect: Option<(String, bool)>,
}
pub(super) fn parse(source: &str) -> Result<Pipeline, String> {
    if source.len() > 65536 {
        return Err("Command exceeds 64 KiB".into());
    }
    let mut tokens = vec![];
    let mut word = String::new();
    let mut active = false;
    let mut quote = None;
    let mut chars = source.chars().peekable();
    while let Some(c) = chars.next() {
        if let Some(q) = quote {
            if c == q {
                quote = None;
            } else if c == '\\' && q == '"' {
                word.push(chars.next().ok_or("Unfinished escape")?);
            } else {
                word.push(c);
            }
            continue;
        }
        match c {
            '\'' | '"' => {
                quote = Some(c);
                active = true;
            }
            '\\' => {
                word.push(chars.next().ok_or("Unfinished escape")?);
                active = true;
            }
            '|' | '>' => {
                if active {
                    tokens.push((std::mem::take(&mut word), false));
                    active = false;
                }
                let mut op = c.to_string();
                if c == '>' && chars.peek() == Some(&'>') {
                    chars.next();
                    op.push('>');
                }
                tokens.push((op, true));
            }
            ';' | '&' | '`' | '$' | '<' => {
                return Err(
                    "Shell expansion, job control and input redirection are not implemented".into(),
                );
            }
            c if c.is_whitespace() => {
                if active {
                    tokens.push((std::mem::take(&mut word), false));
                    active = false;
                }
            }
            _ => {
                word.push(c);
                active = true;
            }
        }
    }
    if quote.is_some() {
        return Err("Unclosed quote".into());
    }
    if active {
        tokens.push((word, false));
    }
    let mut commands = vec![vec![]];
    let mut redirect = None;
    let mut i = 0;
    while i < tokens.len() {
        match (tokens[i].0.as_str(), tokens[i].1) {
            ("|", true) => {
                if commands.last().is_none_or(Vec::is_empty) || commands.len() >= 8 {
                    return Err("Invalid pipeline (maximum eight commands)".into());
                }
                commands.push(vec![]);
            }
            (">" | ">>", true) => {
                if i + 2 != tokens.len() || tokens[i + 1].1 {
                    return Err("Redirect must end with one filename".into());
                }
                redirect = Some((tokens[i + 1].0.clone(), tokens[i].0 == ">>"));
                break;
            }
            _ => commands
                .last_mut()
                .ok_or("Missing command")?
                .push(tokens[i].0.clone()),
        }
        i += 1;
    }
    if commands.last().is_none_or(Vec::is_empty) {
        return Err("Empty command".into());
    }
    Ok(Pipeline { commands, redirect })
}
/// The pinned WASI libc starts at '/'. Resolve known file operands in the Rust shell.
pub(super) fn absolute_operands(args: &mut Vec<String>, cwd: &str) {
    let Some(name) = args.first() else {
        return;
    };
    let name = name.clone();
    if ![
        "cat",
        "ls",
        "cp",
        "mkdir",
        "wc",
        "head",
        "tail",
        "sort",
        "grep",
        "sha256sum",
        "md5sum",
        "du",
    ]
    .contains(&name.as_str())
    {
        return;
    }
    let mut pattern = name == "grep";
    let mut option_value = false;
    let mut options = true;
    let mut paths = 0;
    for arg in args.iter_mut().skip(1) {
        if option_value {
            option_value = false;
            continue;
        }
        if options && arg == "--" {
            options = false;
            continue;
        }
        if options && arg.starts_with('-') && arg != "-" {
            option_value = match name.as_str() {
                "head" | "tail" => matches!(arg.as_str(), "-n" | "-c"),
                "sort" => matches!(arg.as_str(), "-k" | "-t"),
                "grep" => {
                    if arg == "-e" {
                        pattern = false;
                    }
                    matches!(arg.as_str(), "-e" | "-m" | "-A" | "-B" | "-C")
                }
                _ => false,
            };
            continue;
        }
        if pattern {
            pattern = false;
            continue;
        }
        if arg != "-" {
            *arg = crate::system::normalize(cwd, arg);
            paths += 1;
        }
    }
    if name == "ls" && paths == 0 {
        args.push(cwd.into());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quotes_preserve_operators_and_empty_arguments() {
        let p = parse("echo '|' '' \"a b\" | wc -c >> 'out file'").unwrap();
        assert_eq!(p.commands[0], vec!["echo", "|", "", "a b"]);
        assert_eq!(p.redirect, Some(("out file".into(), true)));
        assert!(parse("echo x |").is_err());
        assert!(parse("echo x >").is_err());
        assert!(parse("echo 'unfinished").is_err());
        assert!(parse("echo x; echo y").is_err());
    }
}
