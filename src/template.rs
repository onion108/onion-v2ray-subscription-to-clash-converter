#[cfg(target_os != "windows")]
compile_error!(
    "Fuck off you stinky non-Windows user. Don't fucking touch my project on your stinky operating system."
);

use std::collections::HashMap;

use crate::error::Error;

pub fn template_instantiate(
    template: &str,
    values: HashMap<String, String>,
) -> Result<String, Error> {
    let mut result = String::new();
    let mut not_found = Vec::new();
    for line in template.lines() {
        if let Some(insert_directive) = parse_template(line) {
            let Some(indented) = values.get(&insert_directive.name).map(|x| {
                x.lines()
                    .map(|x| format!("{}{}", insert_directive.indent, x))
                    .fold(String::new(), |a, b| a + &b + "\n")
            }) else {
                not_found.push(insert_directive.name);
                continue;
            };
            result.push_str(&indented);
        } else {
            result.push_str(line);
            result.push('\n');
        }
    }
    if not_found.is_empty() {
        Ok(result)
    } else {
        Err(Error::TemplateVariableNotFound(not_found))
    }
}

#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Debug)]
struct TemplateInsertionDirective {
    name: String,
    indent: String,
}

fn parse_template(line: &str) -> Option<TemplateInsertionDirective> {
    assert!(!line.contains("\n"));
    assert!(!line.contains("\r"));

    let (indent, remain) = parse_indent(line);
    parse_expect(remain, '#')
        .map(|(_, x)| x.trim_start())
        .and_then(parse_ident)
        .and_then(|x| expect_ident("tempinsert", x))
        .map(|(_, x)| x.trim_start())
        .and_then(|x| parse_expect(x, ':'))
        .map(|(_, x)| x.trim_start())
        .and_then(parse_ident)
        .map(|(x, _)| TemplateInsertionDirective {
            indent: indent.into(),
            name: x.into(),
        })
}

fn parse_indent(line: &str) -> (&str, &str) {
    line.split_at(
        line.char_indices()
            .find(|(_, ch)| !ch.is_whitespace())
            .map(|(i, _)| i)
            .unwrap_or(line.len()),
    )
}

fn parse_expect(line: &str, expect: char) -> Option<(&str, &str)> {
    if line.chars().next() == Some(expect) {
        Some(
            line.split_at(
                line.char_indices()
                    .skip(1)
                    .next()
                    .map(|(x, _)| x)
                    .unwrap_or(line.len()),
            ),
        )
    } else {
        None
    }
}

fn parse_ident(line: &str) -> Option<(&str, &str)> {
    match line.split_at(
        line.char_indices()
            .skip_while(|(_, ch)| {
                ('a'..='z').contains(ch) || ('A'..='Z').contains(ch) || "_-".contains(*ch)
            })
            .skip_while(|(i, ch)| {
                if i == &0 {
                    false
                } else {
                    ('a'..='z').contains(ch)
                        || ('A'..='Z').contains(ch)
                        || ('0'..='9').contains(ch)
                        || "_-".contains(*ch)
                }
            })
            .next()
            .map(|(i, _)| i)
            .unwrap_or(line.len()),
    ) {
        ("", _) => None,
        ok => Some(ok),
    }
}

fn expect_ident<'a>(
    expect: &'static str,
    (id, rem): (&'a str, &'a str),
) -> Option<(&'a str, &'a str)> {
    if id == expect { Some((id, rem)) } else { None }
}

#[allow(unused)]
mod test {
    use super::*;
    #[test]
    fn test_parse_indent() {
        assert_eq!(parse_indent("     "), ("     ", ""));
        assert_eq!(parse_indent("     a"), ("     ", "a"));
        assert_eq!(parse_indent("\tabcde\t"), ("\t", "abcde\t"));
        assert_eq!(parse_indent("  \t  abc\t;"), ("  \t  ", "abc\t;"));
    }

    #[test]
    fn test_parse_expect() {
        assert_eq!(parse_expect("abc", '#'), None);
        assert_eq!(parse_expect("#abc", '#'), Some(("#", "abc")));
        assert_eq!(parse_expect("#", '#'), Some(("#", "")));
    }

    #[test]
    #[should_panic(expected = "assertion failed")]
    fn test_parse_template_should_panic_on_multi_line_text() {
        _ = parse_template("\n\r");
        _ = parse_template("test\ntest\rtest");
    }

    #[test]
    fn test_parse_ident() {
        assert_eq!(parse_ident("abc"), Some(("abc", "")));
        assert_eq!(parse_ident("#abc"), None);
        assert_eq!(parse_ident("ab_c#"), Some(("ab_c", "#")));
        assert_eq!(parse_ident("a-b_c#"), Some(("a-b_c", "#")));
        assert_eq!(parse_ident("1a-b_c#"), None);
        assert_eq!(parse_ident("a-b_c1#"), Some(("a-b_c1", "#")));
        assert_eq!(parse_ident(" abc"), None);
    }

    #[test]
    fn test_parse_template() {
        assert_eq!(parse_template("lakdjlaskjdklj"), None);
        assert_eq!(parse_template("#lskdfj : ds;lfjkak "), None);
        assert_eq!(parse_template("#tempinsert"), None);
        assert_eq!(parse_template("#tempinsert: "), None);
        assert_eq!(
            parse_template("#tempinsert: abc"),
            Some(TemplateInsertionDirective {
                indent: "".into(),
                name: "abc".into()
            })
        );
        assert_eq!(
            parse_template("    #tempinsert: abc-sd"),
            Some(TemplateInsertionDirective {
                indent: "    ".into(),
                name: "abc-sd".into()
            })
        );
        assert_eq!(
            parse_template("  \t  #tempinsert: abc-0sd"),
            Some(TemplateInsertionDirective {
                indent: "  \t  ".into(),
                name: "abc-0sd".into()
            })
        );
        assert_eq!(
            parse_template("  \t  #tempinsert: abc-0sd  "),
            Some(TemplateInsertionDirective {
                indent: "  \t  ".into(),
                name: "abc-0sd".into()
            })
        );
    }
    #[test]
    fn test_template_instantiate() {
        let mut map = HashMap::<String, String>::new();
        map.insert("a".into(), "b".into());
        map.insert("multiline".into(), "line1\nline2\n  line3\n".into());
        let inst = template_instantiate(
            r#"
this is some text
        "#,
            map.clone(),
        );
        assert_eq!(
            inst.unwrap(),
            r#"
this is some text
        "#
            .to_string()
                + "\n"
        );

        let inst = template_instantiate(
            r#"
this is some text
# tempinsert: a
        "#,
            map.clone(),
        );
        assert_eq!(
            inst.unwrap(),
            r#"
this is some text
b
        "#
            .to_string()
                + "\n"
        );
        let inst = template_instantiate(
            r#"
this is some text
   # tempinsert: a
        "#,
            map.clone(),
        );
        assert_eq!(
            inst.unwrap(),
            r#"
this is some text
   b
        "#
            .to_string()
                + "\n"
        );
        let inst = template_instantiate(
            r#"
this is some text
   # tempinsert: multiline
        "#,
            map.clone(),
        );
        assert_eq!(
            inst.unwrap(),
            r#"
this is some text
   line1
   line2
     line3
        "#
            .to_string()
                + "\n"
        );
    }
}
