//! A small JSON reader: enough for the game rules files and the reference spins. No dependencies.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(BTreeMap<String, Json>),
}

static NULL: Json = Json::Null;

impl Json {
    pub fn parse(text: &str) -> Result<Json, String> {
        let b = text.as_bytes();
        let mut p = 0;
        let v = value(b, &mut p)?;
        ws(b, &mut p);
        if p != b.len() { return Err(format!("unexpected text at byte {}", p)); }
        Ok(v)
    }
    /// A member of an object, or Null.
    pub fn get(&self, key: &str) -> &Json {
        match self { Json::Obj(m) => m.get(key).unwrap_or(&NULL), _ => &NULL }
    }
    pub fn at(&self, i: usize) -> &Json {
        match self { Json::Arr(a) => a.get(i).unwrap_or(&NULL), _ => &NULL }
    }
    pub fn num(&self) -> Option<f64> { if let Json::Num(n) = self { Some(*n) } else { None } }
    pub fn int(&self) -> Option<i64> { self.num().filter(|n| n.fract() == 0.0).map(|n| n as i64) }
    pub fn str(&self) -> Option<&str> { if let Json::Str(s) = self { Some(s) } else { None } }
    pub fn arr(&self) -> &[Json] { if let Json::Arr(a) = self { a } else { &[] } }
    pub fn obj(&self) -> Option<&BTreeMap<String, Json>> { if let Json::Obj(m) = self { Some(m) } else { None } }
    pub fn is_null(&self) -> bool { matches!(self, Json::Null) }
}

fn ws(b: &[u8], p: &mut usize) { while *p < b.len() && matches!(b[*p], b' ' | b'\n' | b'\r' | b'\t') { *p += 1; } }

fn value(b: &[u8], p: &mut usize) -> Result<Json, String> {
    ws(b, p);
    if *p >= b.len() { return Err("unexpected end".into()); }
    match b[*p] {
        b'{' => {
            *p += 1;
            let mut m = BTreeMap::new();
            ws(b, p);
            if *p < b.len() && b[*p] == b'}' { *p += 1; return Ok(Json::Obj(m)); }
            loop {
                ws(b, p);
                let k = match value(b, p)? { Json::Str(s) => s, _ => return Err(format!("object key at byte {}", p)) };
                ws(b, p);
                if *p >= b.len() || b[*p] != b':' { return Err(format!("':' expected at byte {}", p)); }
                *p += 1;
                let v = value(b, p)?;
                m.insert(k, v);
                ws(b, p);
                match b.get(*p) { Some(b',') => *p += 1, Some(b'}') => { *p += 1; return Ok(Json::Obj(m)); } _ => return Err(format!("',' or '}}' expected at byte {}", p)) }
            }
        }
        b'[' => {
            *p += 1;
            let mut a = Vec::new();
            ws(b, p);
            if *p < b.len() && b[*p] == b']' { *p += 1; return Ok(Json::Arr(a)); }
            loop {
                a.push(value(b, p)?);
                ws(b, p);
                match b.get(*p) { Some(b',') => *p += 1, Some(b']') => { *p += 1; return Ok(Json::Arr(a)); } _ => return Err(format!("',' or ']' expected at byte {}", p)) }
            }
        }
        b'"' => {
            *p += 1;
            let mut s = Vec::new();
            loop {
                let c = *b.get(*p).ok_or("unterminated string")?;
                *p += 1;
                match c {
                    b'"' => break,
                    b'\\' => {
                        let e = *b.get(*p).ok_or("unterminated escape")?;
                        *p += 1;
                        match e {
                            b'n' => s.push(b'\n'), b't' => s.push(b'\t'), b'r' => s.push(b'\r'), b'b' => s.push(8), b'f' => s.push(12),
                            b'u' => {
                                let h = std::str::from_utf8(b.get(*p..*p + 4).ok_or("short \\u escape")?).map_err(|_| "bad \\u escape")?;
                                let cp = u32::from_str_radix(h, 16).map_err(|_| "bad \\u escape")?;
                                *p += 4;
                                let ch = char::from_u32(cp).unwrap_or('\u{FFFD}');
                                let mut buf = [0u8; 4];
                                s.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
                            }
                            other => s.push(other),
                        }
                    }
                    other => s.push(other),
                }
            }
            String::from_utf8(s).map(Json::Str).map_err(|_| "string is not UTF-8".into())
        }
        b't' if b[*p..].starts_with(b"true") => { *p += 4; Ok(Json::Bool(true)) }
        b'f' if b[*p..].starts_with(b"false") => { *p += 5; Ok(Json::Bool(false)) }
        b'n' if b[*p..].starts_with(b"null") => { *p += 4; Ok(Json::Null) }
        _ => {
            let s = *p;
            while *p < b.len() && matches!(b[*p], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E') { *p += 1; }
            std::str::from_utf8(&b[s..*p]).ok().and_then(|t| t.parse::<f64>().ok()).map(Json::Num).ok_or(format!("a value was expected at byte {}", s))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_what_the_rules_files_use() {
        let j = Json::parse(r#"{"id":"x","pays":{"A":[25,75,230]},"denom":[0.01],"free":{"mult":2,"ok":true,"none":null},"s":"a\"b\u00a2"}"#).unwrap();
        assert_eq!(j.get("id").str(), Some("x"));
        assert_eq!(j.get("pays").get("A").at(2).int(), Some(230));
        assert_eq!(j.get("denom").at(0).num(), Some(0.01));
        assert_eq!(j.get("free").get("ok"), &Json::Bool(true));
        assert!(j.get("free").get("none").is_null() && j.get("missing").is_null());
        assert_eq!(j.get("s").str(), Some("a\"b\u{a2}"));
        assert!(Json::parse("{\"a\":1,}").is_err() && Json::parse("[1 2]").is_err() && Json::parse("{} x").is_err());
    }
}
