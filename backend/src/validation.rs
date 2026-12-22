use chrono::{Datelike, Months, NaiveDate, Utc};
use url::Url;

use crate::errors::{AppError, Fields, Result};

/// Collects every problem so a form can show them all at once.
#[derive(Default)]
pub struct Checker(Fields);

impl Checker {
    pub fn check(&mut self, ok: bool, field: &'static str, message: &str) {
        if !ok {
            self.0.entry(field).or_insert_with(|| message.to_owned());
        }
    }
    pub fn length(&mut self, value: &str, min: usize, max: usize, field: &'static str) {
        let n = value.chars().count();
        self.check(
            n >= min,
            field,
            if min == 1 { "This is required.".to_owned() } else { format!("Use at least {min} characters.") }.as_str(),
        );
        self.check(n <= max, field, &format!("Use at most {max} characters."));
    }
    /// Records the parser's message and returns None when parsing fails.
    pub fn parse<T>(&mut self, result: Result<T, &'static str>, field: &'static str) -> Option<T> {
        result.map_err(|m| self.check(false, field, m)).ok()
    }
    pub fn finish(self) -> Result<()> {
        if self.0.is_empty() { Ok(()) } else { Err(AppError::validation(self.0)) }
    }
}

/// Trims, drops control and bidirectional-override characters, and collapses runs of spaces.
pub fn line(value: &str) -> String {
    clean(value).split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Like `line`, but keeps line breaks and indentation.
pub fn text(value: &str) -> String {
    clean(&value.replace("\r\n", "\n")).trim().to_owned()
}

fn clean(value: &str) -> String {
    value
        .chars()
        .filter(|c| {
            (!c.is_control() || matches!(c, '\n' | '\t'))
                && !matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{200b}' | '\u{feff}')
        })
        .collect()
}

pub fn optional(value: Option<String>) -> Option<String> {
    value.map(|v| line(&v)).filter(|v| !v.is_empty())
}

/// 3 to 30 lowercase letters and digits with single hyphens between them. A pasted `@` and capitals are forgiven.
pub fn username(value: &str) -> Result<String, &'static str> {
    // Names that would let someone pass as the people who run the site.
    const RESERVED: [&str; 8] = ["admin", "administrator", "moderator", "mod", "official", "staff", "support", "system"];
    let value = value.trim().trim_start_matches('@').to_lowercase();
    if !(3..=30).contains(&value.chars().count()) {
        return Err("Use 3 to 30 characters.");
    }
    if !value.split('-').all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())) {
        return Err("Use letters, numbers and single hyphens, like juan-dela-cruz.");
    }
    if value.contains("ubuild") || value.split('-').any(|p| RESERVED.contains(&p)) {
        return Err("This username is reserved. Try another one.");
    }
    Ok(value)
}

/// Nine digits, with or without hyphens, normalised to `22-2124-474`.
pub fn student_id(value: &str) -> Result<String, &'static str> {
    const MESSAGE: &str = "Enter the nine digits of your student ID, like 22-2124-474.";
    let value = value.trim();
    if value.chars().any(|c| !c.is_ascii_digit() && c != '-') {
        return Err(MESSAGE);
    }
    let digits: String = value.chars().filter(char::is_ascii_digit).collect();
    if digits.len() != 9 {
        return Err(MESSAGE);
    }
    Ok(format!("{}-{}-{}", &digits[..2], &digits[2..6], &digits[6..]))
}

pub fn phone(value: &str) -> Result<String, &'static str> {
    let value: String = value.chars().filter(|c| !matches!(c, ' ' | '-' | '(' | ')')).collect();
    let digits = value.strip_prefix('+').unwrap_or(&value);
    if (7..=15).contains(&digits.len()) && digits.chars().all(|c| c.is_ascii_digit()) {
        Ok(value)
    } else {
        Err("Enter a valid phone number, like 0917 123 4567.")
    }
}

pub fn birthdate(value: NaiveDate) -> Result<NaiveDate, &'static str> {
    let youngest = Utc::now().date_naive().checked_sub_months(Months::new(14 * 12)).unwrap_or_default();
    if value.year() >= 1920 && value <= youngest { Ok(value) } else { Err("Enter your real birthdate.") }
}

pub fn email(value: &str) -> Result<String, &'static str> {
    let value = value.trim().to_lowercase();
    let valid = value.len() <= 254
        && !value.contains(char::is_whitespace)
        && value.split_once('@').is_some_and(|(local, domain)| {
            !local.is_empty() && !domain.contains('@') && domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.')
        });
    if valid { Ok(value) } else { Err("Enter a valid email address.") }
}

/// Only absolute http(s) links without embedded credentials.
pub fn link(value: &str) -> Result<String, &'static str> {
    let url = Url::parse(value.trim()).map_err(|_| "Enter a full link that starts with https://.")?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err("Links must start with http:// or https://.");
    }
    if !url.username().is_empty() || url.password().is_some() || !url.host_str().is_some_and(|h| h.contains('.')) {
        return Err("Enter a link to a public website.");
    }
    if url.as_str().len() > 500 {
        return Err("This link is too long.");
    }
    Ok(url.into())
}

/// A profile on another site: a pasted link to one of `hosts`, or just the username, which goes after `before` on the first host.
pub fn social(value: &str, hosts: &[&str], before: &str) -> Result<String, &'static str> {
    const MESSAGE: &str = "Enter your username, or paste the link to your profile on this site.";
    let name = value.trim().trim_start_matches('@');
    let on_host = |h: &str| hosts.iter().any(|host| h == *host || h.strip_suffix(host).is_some_and(|rest| rest.ends_with('.')));
    let url = if name.contains("://") {
        name.replacen("http://", "https://", 1)
    } else if name.split_once('/').is_some_and(|(h, _)| on_host(&h.to_lowercase())) {
        format!("https://{name}")
    } else if !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || matches!(c, '.' | '_' | '-')) {
        format!("https://{}/{before}{name}", hosts[0])
    } else {
        return Err(MESSAGE);
    };
    let url = Url::parse(&link(&url)?).map_err(|_| MESSAGE)?;
    let ok = url.scheme() == "https" && on_host(url.host_str().unwrap_or_default()) && url.path().len() > 1 && url.as_str().len() <= 300;
    if ok { Ok(url.into()) } else { Err(MESSAGE) }
}

/// Accepts watch, youtu.be, Shorts, embed and live links and returns the 11-character video id.
pub fn youtube_id(value: &str) -> Result<String, &'static str> {
    const MESSAGE: &str = "Paste a YouTube video link, like https://youtu.be/dQw4w9WgXcQ.";
    let url = Url::parse(value.trim()).map_err(|_| MESSAGE)?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err(MESSAGE);
    }
    let mut path = url.path_segments().ok_or(MESSAGE)?;
    let id = match url.host_str().unwrap_or_default().trim_start_matches("www.") {
        "youtu.be" => path.next().map(str::to_owned),
        "youtube.com" | "m.youtube.com" | "music.youtube.com" | "youtube-nocookie.com" => match path.next() {
            Some("watch") => url.query_pairs().find(|(k, _)| k == "v").map(|(_, v)| v.into_owned()),
            Some("shorts" | "embed" | "live") => path.next().map(str::to_owned),
            _ => None,
        },
        _ => None,
    };
    id.filter(|id| id.len() == 11 && id.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))).ok_or(MESSAGE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn student_ids() {
        assert_eq!(student_id("222124474").unwrap(), "22-2124-474");
        assert_eq!(student_id(" 22-2124-474 ").unwrap(), "22-2124-474");
        for bad in ["", "22212447", "2221244740", "22-2124-47a", "２２２１２４４７４", "22 2124 474"] {
            assert!(student_id(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn youtube_links() {
        for good in [
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=4s",
            "https://youtu.be/dQw4w9WgXcQ?si=x",
            "https://youtube.com/shorts/dQw4w9WgXcQ",
            "https://m.youtube.com/watch?list=1&v=dQw4w9WgXcQ",
        ] {
            assert_eq!(youtube_id(good).unwrap(), "dQw4w9WgXcQ", "{good}");
        }
        for bad in [
            "dQw4w9WgXcQ",
            "https://vimeo.com/1",
            "https://youtube.com.evil.test/watch?v=dQw4w9WgXcQ",
            "https://youtu.be/short",
            "https://youtu.be/dQw4w9WgXc\"",
            "javascript:alert(1)",
            "<iframe src=\"https://youtube.com/embed/dQw4w9WgXcQ\">",
        ] {
            assert!(youtube_id(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn links() {
        assert!(link("https://ub.edu.ph/lab").is_ok());
        for bad in ["javascript:alert(1)", "ftp://a.com", "https://user:pw@a.com", "https://localhost/x", "data:text/html,x", "ub.edu.ph"] {
            assert!(link(bad).is_err(), "{bad}");
        }
        let x = |v| social(v, &["x.com", "twitter.com"], "");
        assert_eq!(x("@juan_dc").unwrap(), "https://x.com/juan_dc");
        assert_eq!(x("www.twitter.com/juan").unwrap(), "https://www.twitter.com/juan");
        assert_eq!(x("http://x.com/juan").unwrap(), "https://x.com/juan");
        assert_eq!(social("juan", &["tiktok.com"], "@").unwrap(), "https://tiktok.com/@juan");
        for bad in [
            "https://evilx.com/juan",
            "https://x.com/",
            "https://x.com.evil.com/a",
            "javascript:alert(1)",
            "two words",
            "@",
            "https://me@x.com/a",
        ] {
            assert!(x(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn text_is_cleaned() {
        assert_eq!(line("  a\u{0}\n b\u{202e}c "), "a bc");
        assert_eq!(text("a\r\n\r\nb\u{7}"), "a\n\nb");
    }
}
