//! Local achievements (`LARP_ACHIEVEMENTS=1` with `LARP_XBL_LOCAL=1`): the
//! progress updates the title posts to Xbox Live's achievements service
//! (`{"achievements":[{"id":"7","percentComplete":100}]}`), the file they
//! are kept in (`achievements.json`) and the names the player may give them
//! (`achievements-names.ini`, lines of `id=Name`). Pure logic; the layer
//! (`larp_hle::achievements`) does the I/O, the pop-up and the sound.

use std::collections::BTreeMap;

/// One update of a request: an achievement and how far it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Update {
    pub id: String,
    pub percent: u32,
}

/// What is kept of an achievement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    pub percent: u32,
    /// Seconds since the Unix epoch at which it first reached 100.
    pub unlocked: Option<u64>,
}

/// The achievements seen so far, by id.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Store {
    entries: BTreeMap<String, Entry>,
}

/// A JSON value, as far as the two documents here need.
#[derive(Debug, Clone, PartialEq)]
enum Json {
    Null,
    Bool(bool),
    Number(f64),
    Text(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
}

impl Json {
    fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Object(members) => members.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    /// A number, or text that is one.
    fn number(&self) -> Option<f64> {
        match self {
            Json::Number(n) => Some(*n),
            Json::Text(t) => t.trim().parse().ok(),
            _ => None,
        }
    }

    /// Text, or a whole number as text.
    fn id(&self) -> Option<String> {
        match self {
            Json::Text(t) => Some(t.clone()),
            Json::Number(n) if n.fract() == 0.0 && *n >= 0.0 && *n < 1e15 => {
                Some(format!("{}", *n as u64))
            }
            _ => None,
        }
    }
}

struct Parser<'a> {
    bytes: &'a [u8],
    at: usize,
    depth: u32,
}

impl Parser<'_> {
    fn space(&mut self) {
        while self.bytes.get(self.at).is_some_and(u8::is_ascii_whitespace) {
            self.at += 1;
        }
    }

    fn eat(&mut self, byte: u8) -> Option<()> {
        self.space();
        (self.bytes.get(self.at) == Some(&byte)).then(|| self.at += 1)
    }

    fn word(&mut self, word: &str, value: Json) -> Option<Json> {
        let end = self.at + word.len();
        (self.bytes.get(self.at..end)? == word.as_bytes()).then(|| {
            self.at = end;
            value
        })
    }

    fn value(&mut self) -> Option<Json> {
        self.space();
        self.depth += 1;
        let out = if self.depth > 32 {
            None
        } else {
            self.value_at()
        };
        self.depth -= 1;
        out
    }

    fn value_at(&mut self) -> Option<Json> {
        match *self.bytes.get(self.at)? {
            b'{' => {
                self.at += 1;
                let mut members = Vec::new();
                if self.eat(b'}').is_some() {
                    return Some(Json::Object(members));
                }
                loop {
                    self.space();
                    let key = self.string()?;
                    self.eat(b':')?;
                    members.push((key, self.value()?));
                    if self.eat(b',').is_none() {
                        self.eat(b'}')?;
                        return Some(Json::Object(members));
                    }
                }
            }
            b'[' => {
                self.at += 1;
                let mut items = Vec::new();
                if self.eat(b']').is_some() {
                    return Some(Json::Array(items));
                }
                loop {
                    items.push(self.value()?);
                    if self.eat(b',').is_none() {
                        self.eat(b']')?;
                        return Some(Json::Array(items));
                    }
                }
            }
            b'"' => self.string().map(Json::Text),
            b't' => self.word("true", Json::Bool(true)),
            b'f' => self.word("false", Json::Bool(false)),
            b'n' => self.word("null", Json::Null),
            _ => {
                let start = self.at;
                while self
                    .bytes
                    .get(self.at)
                    .is_some_and(|b| b"+-.eE0123456789".contains(b))
                {
                    self.at += 1;
                }
                std::str::from_utf8(&self.bytes[start..self.at])
                    .ok()?
                    .parse()
                    .ok()
                    .map(Json::Number)
            }
        }
    }

    fn hex4(&mut self) -> Option<u32> {
        let hex = std::str::from_utf8(self.bytes.get(self.at..self.at + 4)?).ok()?;
        self.at += 4;
        u32::from_str_radix(hex, 16).ok()
    }

    fn string(&mut self) -> Option<String> {
        if self.bytes.get(self.at) != Some(&b'"') {
            return None;
        }
        self.at += 1;
        let mut out = Vec::new();
        loop {
            let b = *self.bytes.get(self.at)?;
            self.at += 1;
            match b {
                b'"' => return String::from_utf8(out).ok(),
                b'\\' => {
                    let e = *self.bytes.get(self.at)?;
                    self.at += 1;
                    match e {
                        b'n' => out.push(b'\n'),
                        b't' => out.push(b'\t'),
                        b'r' => out.push(b'\r'),
                        b'b' => out.push(8),
                        b'f' => out.push(12),
                        b'u' => {
                            let mut code = self.hex4()?;
                            // A surrogate pair is one character; a lone half is refused.
                            if (0xD800..0xDC00).contains(&code) {
                                if self.bytes.get(self.at..self.at + 2) != Some(b"\\u") {
                                    return None;
                                }
                                self.at += 2;
                                let low = self.hex4().filter(|l| (0xDC00..0xE000).contains(l))?;
                                code = 0x10000 + ((code - 0xD800) << 10) + (low - 0xDC00);
                            }
                            let c = char::from_u32(code)?;
                            out.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes());
                        }
                        other => out.push(other),
                    }
                }
                _ => out.push(b),
            }
        }
    }
}

fn parse_json(text: &str) -> Option<Json> {
    let mut p = Parser {
        bytes: text.as_bytes(),
        at: 0,
        depth: 0,
    };
    let value = p.value()?;
    p.space();
    (p.at == p.bytes.len()).then_some(value)
}

/// Ids are kept as written in the file, unescaped, so they are limited to
/// what needs no escaping.
fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.')
}

/// The updates of a progress request's body; none if it is not one.
pub fn parse_progress(body: &str) -> Vec<Update> {
    let Some(Json::Array(items)) = parse_json(body)
        .as_ref()
        .and_then(|j| j.get("achievements"))
        .cloned()
    else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|item| {
            let id = item.get("id")?.id().filter(|id| valid_id(id))?;
            let percent = item
                .get("percentComplete")
                .or_else(|| item.get("percent"))?
                .number()?;
            Some(Update {
                id,
                percent: percent.clamp(0.0, 100.0) as u32,
            })
        })
        .collect()
}

impl Store {
    /// The store from its file's text; an unreadable one gives an empty store.
    pub fn parse(text: &str) -> Store {
        let mut store = Store::default();
        let Some(Json::Object(members)) = parse_json(text)
            .as_ref()
            .and_then(|j| j.get("achievements"))
            .cloned()
        else {
            return store;
        };
        for (id, value) in members.into_iter().filter(|(id, _)| valid_id(id)) {
            let percent = value
                .get("percent")
                .and_then(Json::number)
                .map_or(0, |p| p.clamp(0.0, 100.0) as u32);
            let unlocked = value
                .get("unlocked")
                .and_then(Json::number)
                .map(|t| t.max(0.0) as u64);
            store.entries.insert(id, Entry { percent, unlocked });
        }
        store
    }

    /// The file's text.
    pub fn text(&self) -> String {
        let mut out = String::from("{\n  \"achievements\": {");
        for (i, (id, e)) in self.entries.iter().enumerate() {
            out.push_str(if i == 0 { "\n" } else { ",\n" });
            out.push_str(&format!("    \"{id}\": {{ \"percent\": {}", e.percent));
            if let Some(at) = e.unlocked {
                out.push_str(&format!(", \"unlocked\": {at}"));
            }
            out.push_str(" }");
        }
        out.push_str(if self.entries.is_empty() {
            "}\n}\n"
        } else {
            "\n  }\n}\n"
        });
        out
    }

    /// Takes the updates (progress only goes up; reaching 100 the first time
    /// stamps `now`). The ids that reached 100 for the first time, and
    /// whether anything changed.
    pub fn apply(&mut self, updates: &[Update], now: u64) -> (Vec<String>, bool) {
        let (mut unlocked, mut changed) = (Vec::new(), false);
        for u in updates {
            let e = self.entries.entry(u.id.clone()).or_insert_with(|| {
                changed = true;
                Entry {
                    percent: 0,
                    unlocked: None,
                }
            });
            if u.percent > e.percent {
                e.percent = u.percent;
                changed = true;
            }
            if e.percent >= 100 && e.unlocked.is_none() {
                e.unlocked = Some(now);
                unlocked.push(u.id.clone());
                changed = true;
            }
        }
        (unlocked, changed)
    }

    pub fn get(&self, id: &str) -> Option<&Entry> {
        self.entries.get(id)
    }

    /// Unlocked ones first, the latest first; then the others by progress.
    pub fn overview(&self) -> Vec<(&str, Entry)> {
        let mut list: Vec<_> = self
            .entries
            .iter()
            .map(|(id, e)| (id.as_str(), *e))
            .collect();
        list.sort_by(|a, b| {
            b.1.unlocked
                .is_some()
                .cmp(&a.1.unlocked.is_some())
                .then(b.1.unlocked.cmp(&a.1.unlocked))
                .then(b.1.percent.cmp(&a.1.percent))
        });
        list
    }
}

/// The names from `achievements-names.ini`: `id=Name` lines, `#` and `;`
/// start a comment line.
pub fn parse_names(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.starts_with('#') && !l.starts_with(';'))
        .filter_map(|l| l.split_once('='))
        .map(|(id, name)| (id.trim(), name.trim()))
        .filter(|(id, name)| valid_id(id) && !name.is_empty())
        .map(|(id, name)| (id.to_owned(), name.to_owned()))
        .collect()
}

/// An achievement's name: the player's, or `Achievement #id`.
pub fn name(names: &BTreeMap<String, String>, id: &str) -> String {
    names
        .get(id)
        .cloned()
        .unwrap_or_else(|| format!("Achievement #{id}"))
}

/// `YYYY-MM-DD` (UTC) of seconds since the Unix epoch.
pub fn date(secs: u64) -> String {
    let z = (secs / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn up(id: &str, percent: u32) -> Update {
        Update {
            id: id.into(),
            percent,
        }
    }

    #[test]
    fn parses_a_progress_request() {
        let body = r#"{"serviceConfigId":"00000000-0000-0000-0000-000000000000","titleId":1,"userId":"1",
            "achievements":[{"id":"7","percentComplete":100},{"id":12,"percentComplete":"40.4"},
            {"id":"bad id","percentComplete":5},{"percentComplete":1},{"id":"9","percentComplete":250}]}"#;
        assert_eq!(
            parse_progress(body),
            vec![up("7", 100), up("12", 40), up("9", 100)]
        );
    }

    #[test]
    fn other_bodies_give_nothing() {
        for body in [
            "",
            "{}",
            "not json",
            r#"{"achievements":5}"#,
            r#"{"achievements":[{"id":"1""#,
            "[]",
        ] {
            assert!(parse_progress(body).is_empty(), "{body}");
        }
    }

    #[test]
    fn near_hundred_is_not_an_unlock() {
        let body = r#"{"achievements":[{"id":"1","percentComplete":99.6}]}"#;
        assert_eq!(parse_progress(body), vec![up("1", 99)]);
    }

    #[test]
    fn string_escapes() {
        assert_eq!(
            parse_json(r#""a\r\b\f\u00e9\ud83d\ude00""#),
            Some(Json::Text("a\r\u{8}\u{c}\u{e9}\u{1f600}".into()))
        );
        assert_eq!(parse_json(r#""\ud83d""#), None);
        assert_eq!(parse_json(r#""\ud83d\u0041""#), None);
    }

    #[test]
    fn deep_nesting_is_refused() {
        let body = format!("{}{}", "[".repeat(100), "]".repeat(100));
        assert!(parse_json(&body).is_none());
    }

    #[test]
    fn unlock_is_reported_once_and_progress_only_rises() {
        let mut s = Store::default();
        assert_eq!(s.apply(&[up("1", 30)], 10), (vec![], true));
        assert_eq!(s.apply(&[up("1", 10)], 11), (vec![], false));
        assert_eq!(
            s.apply(&[up("1", 100), up("2", 100)], 12),
            (vec!["1".into(), "2".into()], true)
        );
        assert_eq!(s.apply(&[up("1", 100)], 13), (vec![], false));
        assert_eq!(
            s.get("1"),
            Some(&Entry {
                percent: 100,
                unlocked: Some(12)
            })
        );
    }

    #[test]
    fn store_round_trips_through_its_text() {
        let mut s = Store::default();
        s.apply(&[up("3", 55), up("a-b_1", 100)], 1_733_000_000);
        let again = Store::parse(&s.text());
        assert_eq!(again, s);
        assert_eq!(Store::parse(&Store::default().text()), Store::default());
        assert_eq!(Store::parse("garbage"), Store::default());
    }

    #[test]
    fn overview_lists_latest_unlock_first() {
        let mut s = Store::default();
        s.apply(&[up("a", 100)], 5);
        s.apply(&[up("b", 100)], 9);
        s.apply(&[up("c", 70), up("d", 20)], 9);
        let ids: Vec<_> = s.overview().iter().map(|(id, _)| *id).collect();
        assert_eq!(ids, ["b", "a", "c", "d"]);
    }

    #[test]
    fn names_and_dates() {
        let names = parse_names("# comment\n7 = Welcome\n; x\nbad id=No\n8=\n");
        assert_eq!(names.len(), 1);
        assert_eq!(name(&names, "7"), "Welcome");
        assert_eq!(name(&names, "9"), "Achievement #9");
        assert_eq!(date(0), "1970-01-01");
        assert_eq!(date(1_733_011_200), "2024-12-01");
        assert_eq!(date(951_782_400), "2000-02-29");
    }
}
