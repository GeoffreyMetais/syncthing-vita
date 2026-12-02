const ESCAPES: &[(char, &str)] = &[('%', "%25"), ('|', "%7C"), ('\n', "%0A"), ('\r', "%0D")];

pub fn escape_field(field: &str) -> String {
    let mut out = String::with_capacity(field.len());
    for ch in field.chars() {
        match ESCAPES.iter().find(|(c, _)| *c == ch) {
            Some((_, escaped)) => out.push_str(escaped),
            None => out.push(ch),
        }
    }
    out
}

pub fn unescape_field(field: &str) -> String {
    let mut out = String::with_capacity(field.len());
    let mut rest = field;
    while let Some(pos) = rest.find('%') {
        out.push_str(&rest[..pos]);
        rest = &rest[pos..];
        let decoded = ESCAPES.iter().find(|(_, escaped)| {
            rest.get(..escaped.len())
                .is_some_and(|head| head.eq_ignore_ascii_case(escaped))
        });
        match decoded {
            Some((ch, escaped)) => {
                out.push(*ch);
                rest = &rest[escaped.len()..];
            }
            None => {
                out.push('%');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}
