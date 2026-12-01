//! Which link targets an export carries as links: the one rule the Word
//! lowering and the Typst backend's markdown links share.

/// The schemes a carried URL may name.
pub const SCHEMES: [&str; 4] = ["http", "https", "mailto", "tel"];

/// Whether `url` names a scheme of [`SCHEMES`], or names no
/// scheme, as a fragment or a relative reference does. The scheme is read past
/// the whitespace and controls a browser strips, up to the first `/`, `?` or
/// `#`, so `java\tscript:` is a scheme and `a/b:c` is not.
pub fn carried(url: &str) -> bool {
    let head: String = url
        .chars()
        .filter(|c| !c.is_whitespace() && !c.is_control())
        .take_while(|c| !matches!(c, '/' | '?' | '#'))
        .collect();
    let Some((scheme, _)) = head.split_once(':') else {
        return true;
    };
    SCHEMES.contains(&scheme.to_ascii_lowercase().as_str())
}

#[cfg(test)]
mod tests {
    use super::carried;

    #[test]
    fn only_web_mail_and_phone_schemes_and_schemeless_targets_are_carried() {
        for url in [
            "https://example.com",
            "HTTP://example.com/a?b=c",
            "mailto:a@b.c",
            "tel:+15551234567",
            "#anchor",
            "data/notes.txt",
            "/p?q=a&b",
            "a&b.html",
            "a/b:c",
        ] {
            assert!(carried(url), "{url:?} is refused");
        }
        for url in [
            "javascript:alert(1)",
            " JavaScript:x",
            "java\tscript:x",
            "vbscript:x",
            "data:text/html,x",
            "file:///etc/passwd",
            "search-ms:query=x&crumb=location:\\\\evil\\share",
            "ms-word:ofe|u|http://evil/x.docx",
            "ftp://example.com/x",
            "C:\\Windows\\x.exe",
        ] {
            assert!(!carried(url), "{url:?} is carried");
        }
    }
}
