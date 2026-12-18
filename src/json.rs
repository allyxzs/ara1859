
// Minimal JSON parser/serializer (std only, zero external crates).
#[derive(Debug, Clone, PartialEq)]
pub enum Value { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<Value>), Obj(Vec<(String, Value)>) }

impl Value {
    pub fn get(&self, key: &str) -> Option<&Value> {
        if let Value::Obj(pairs) = self { pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v) } else { None }
    }
    pub fn f(&self, key: &str, def: f64) -> f64 {
        match self.get(key) { Some(Value::Num(x)) => *x, _ => def }
    }
    pub fn s(&self, key: &str) -> String {
        match self.get(key) { Some(Value::Str(x)) => x.clone(), _ => String::new() }
    }
    pub fn b(&self, key: &str) -> bool { matches!(self.get(key), Some(Value::Bool(true))) }
    pub fn items(&self) -> Vec<Value> {
        match self.get("items") { Some(Value::Arr(a)) => a.clone(), _ => Vec::new() }
    }
}

pub fn parse(src: &str) -> Result<Value, String> {
    let chars: Vec<char> = src.chars().collect();
    let mut pos = 0usize;
    let v = value(&chars, &mut pos)?;
    ws(&chars, &mut pos);
    if pos != chars.len() { return Err("trailing characters".into()); }
    Ok(v)
}
fn ws(c: &[char], p: &mut usize) { while *p < c.len() && c[*p].is_whitespace() { *p += 1; } }
fn value(c: &[char], p: &mut usize) -> Result<Value, String> {
    ws(c, p);
    match c.get(*p) {
        Some('{') => { *p += 1; let mut pairs = Vec::new(); ws(c, p);
            if c.get(*p) == Some(&'}') { *p += 1; return Ok(Value::Obj(pairs)); }
            loop { ws(c, p); let k = match value(c, p)? { Value::Str(s) => s, _ => return Err("key".into()) };
                ws(c, p); if c.get(*p) != Some(&':') { return Err("colon".into()); } *p += 1;
                let v = value(c, p)?; pairs.push((k, v)); ws(c, p);
                match c.get(*p) { Some(',') => *p += 1, Some('}') => { *p += 1; break; } _ => return Err("object".into()) } }
            Ok(Value::Obj(pairs)) }
        Some('[') => { *p += 1; let mut arr = Vec::new(); ws(c, p);
            if c.get(*p) == Some(&']') { *p += 1; return Ok(Value::Arr(arr)); }
            loop { arr.push(value(c, p)?); ws(c, p);
                match c.get(*p) { Some(',') => *p += 1, Some(']') => { *p += 1; break; } _ => return Err("array".into()) } }
            Ok(Value::Arr(arr)) }
        Some('"') => { *p += 1; let mut s = String::new();
            while let Some(&ch) = c.get(*p) { *p += 1;
                match ch { '"' => return Ok(Value::Str(s)),
                    '\\' => { let e = *c.get(*p).ok_or("escape")?; *p += 1;
                        match e { 'n' => s.push('\n'), 't' => s.push('\t'), 'r' => s.push('\r'),
                            'u' => { let hex: String = c[*p..*p+4].iter().collect(); *p += 4;
                                let code = u32::from_str_radix(&hex, 16).unwrap_or(0xfffd);
                                s.push(char::from_u32(code).unwrap_or('\u{fffd}')); }
                            other => s.push(other) } }
                    _ => s.push(ch) } }
            Err("unterminated string".into()) }
        Some(ch) if ch.is_ascii_digit() || *ch == '-' => {
            let start = *p;
            while *p < c.len() && (c[*p].is_ascii_digit() || matches!(c[*p], '.' | '-' | '+' | 'e' | 'E')) { *p += 1; }
            let txt: String = c[start..*p].iter().collect();
            txt.parse::<f64>().map(Value::Num).map_err(|_| "number".to_string()) }
        Some(_) => { let rest: String = c[*p..].iter().take(5).collect();
            if rest.starts_with("true") { *p += 4; Ok(Value::Bool(true)) }
            else if rest.starts_with("false") { *p += 5; Ok(Value::Bool(false)) }
            else if rest.starts_with("null") { *p += 4; Ok(Value::Null) }
            else { Err("value".into()) } }
        None => Err("empty".into()),
    }
}

pub fn escape(s: &str) -> String {
    let mut out = String::new();
    for ch in s.chars() {
        match ch { '"' => out.push_str("\\\""), '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"), '\r' => out.push_str("\\r"), '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c) }
    }
    out
}

/// Format like a trimmed decimal (180 -> "180", 2.60 -> "2.6").
pub fn num(x: f64) -> String {
    if x == x.trunc() && x.abs() < 1e15 { format!("{}", x as i64) }
    else { let s = format!("{:.4}", x); s.trim_end_matches('0').trim_end_matches('.').to_string() }
}
/// Format like Python str(float): integers keep one decimal.
pub fn pyfloat(x: f64) -> String {
    if x == x.trunc() { format!("{:.1}", x) } else { num(x) }
}
pub fn r1(x: f64) -> f64 { (x * 10.0).round() / 10.0 }
pub fn r2(x: f64) -> f64 { (x * 100.0).round() / 100.0 }
