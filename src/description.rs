//! A book's description (`dc:description`) for an editing form.
//!
//! Many books (most from Calibre) hold the description as HTML, escaped into
//! the element's text: `<p>…</p>`, `<br/>`, `<div>`. A form shows it as plain
//! text and, when the text is edited, writes it back the way the book had it:
//! paragraphs as `<p>` when it was HTML, plain text otherwise. An unedited
//! description is never rewritten, so its formatting stays.

/// Tags that only make paragraphs and lines: nothing is lost without them.
const STRUCTURE: &[&str] = &["p", "div", "br", "span"];

/// Tags that end a paragraph.
const BLOCK: &[&str] = &[
    "p",
    "div",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "li",
    "ul",
    "ol",
    "blockquote",
    "tr",
    "table",
    "pre",
];

/// The tag names in `s` (lower case), in order: `<p class=x>`, `</p>`, `<br/>`.
fn tags(s: &str) -> Vec<String> {
    let mut out = vec![];
    let b = s.as_bytes();
    let mut i = 0;
    while let Some(off) = s[i..].find('<') {
        let start = i + off + 1;
        let mut j = start;
        if j < b.len() && b[j] == b'/' {
            j += 1;
        }
        let name_start = j;
        while j < b.len() && b[j].is_ascii_alphanumeric() {
            j += 1;
        }
        let named = j > name_start && b[name_start].is_ascii_alphabetic();
        let closes = s[j..].find('>').is_some()
            && (j >= b.len() || matches!(b[j], b'>' | b'/' | b' ' | b'\t' | b'\n' | b'\r'));
        if named && closes {
            out.push(s[name_start..j].to_ascii_lowercase());
        }
        i = start;
    }
    out
}

/// Whether the description is HTML: it holds at least one element tag.
pub fn is_html(s: &str) -> bool {
    !tags(s).is_empty()
}

/// Whether the HTML carries more than paragraphs and line breaks (italic,
/// bold, links, lists …): what plain text would drop.
pub fn has_formatting(s: &str) -> bool {
    tags(s).iter().any(|t| !STRUCTURE.contains(&t.as_str()))
}

/// The description as plain text: paragraphs separated by a blank line, `<br>`
/// as a line break, other tags dropped, entities decoded. Plain text is only
/// trimmed.
pub fn to_plain(s: &str) -> String {
    let s = s.replace("\r\n", "\n");
    if !is_html(&s) {
        return s.trim().to_string();
    }
    // Paragraph and line markers, then text with HTML's whitespace collapsed.
    const PARA: char = '\u{1}';
    const LINE: char = '\u{2}';
    let mut out = String::new();
    let mut rest = s.as_str();
    // HTML whitespace: any run is one space (lines are trimmed later).
    let text = |t: &str, out: &mut String| {
        for ch in t.chars() {
            if ch.is_whitespace() {
                if !out.ends_with(' ') {
                    out.push(' ');
                }
            } else {
                out.push(ch);
            }
        }
    };
    while let Some(lt) = rest.find('<') {
        text(&rest[..lt], &mut out);
        let after = &rest[lt..];
        if let Some(body) = after.strip_prefix("<!--") {
            rest = body.find("-->").map(|e| &body[e + 3..]).unwrap_or("");
            continue;
        }
        let Some(gt) = after.find('>') else {
            text(after, &mut out);
            rest = "";
            break;
        };
        let tag = &after[1..gt];
        let name: String = tag
            .trim_start_matches('/')
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric())
            .collect::<String>()
            .to_ascii_lowercase();
        if name.is_empty() {
            // Not a tag ("a < b"): keep it as text.
            text(&after[..1], &mut out);
            rest = &after[1..];
            continue;
        }
        if name == "br" {
            out.push(LINE);
        } else if BLOCK.contains(&name.as_str()) {
            out.push(PARA);
        }
        rest = &after[gt + 1..];
    }
    text(rest, &mut out);

    // Markers to newlines: a paragraph is a blank line, never more than one.
    let mut lines: Vec<String> = vec![String::new()];
    let mut blank_pending = false;
    for ch in out.chars() {
        match ch {
            PARA => {
                if !lines.last().is_some_and(|l| l.trim().is_empty()) {
                    blank_pending = true;
                }
            }
            LINE => {
                if blank_pending {
                    lines.push(String::new());
                    blank_pending = false;
                }
                lines.push(String::new());
            }
            c => {
                if blank_pending {
                    lines.push(String::new());
                    lines.push(String::new());
                    blank_pending = false;
                }
                lines.last_mut().unwrap().push(c);
            }
        }
    }
    let lines: Vec<String> = lines
        .iter()
        .map(|l| decode_entities(l).trim().to_string())
        .collect();
    // Drop leading/trailing blank lines and runs of more than one blank line.
    let mut cleaned: Vec<&str> = vec![];
    for l in &lines {
        if l.is_empty() && cleaned.last().is_none_or(|p: &&str| p.is_empty()) {
            continue;
        }
        cleaned.push(l);
    }
    while cleaned.last().is_some_and(|l| l.is_empty()) {
        cleaned.pop();
    }
    cleaned.join("\n")
}

/// Plain text as HTML: each paragraph (blank-line separated) a `<p>`, single
/// line breaks as `<br/>`, `&`, `<` and `>` escaped.
pub fn to_html(plain: &str) -> String {
    let plain = plain.replace("\r\n", "\n");
    let esc = |s: &str| {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    };
    let mut paras = vec![];
    let mut cur: Vec<&str> = vec![];
    for line in plain.lines() {
        if line.trim().is_empty() {
            if !cur.is_empty() {
                paras.push(std::mem::take(&mut cur));
            }
        } else {
            cur.push(line.trim());
        }
    }
    if !cur.is_empty() {
        paras.push(cur);
    }
    paras
        .iter()
        .map(|p| {
            let lines: Vec<String> = p.iter().map(|l| esc(l)).collect();
            format!("<p>{}</p>", lines.join("<br/>"))
        })
        .collect()
}

/// What to write for `edited` (the form's plain text) in a book whose
/// description was `original`: HTML paragraphs when the original was HTML,
/// plain text otherwise.
pub fn for_book(original: &str, edited: &str) -> String {
    if is_html(original) {
        to_html(edited)
    } else {
        edited.trim().to_string()
    }
}

fn decode_entities(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        let after = &rest[amp..];
        let semi = after.find(';').filter(|&k| k <= 10);
        let decoded = semi.and_then(|k| {
            let ent = &after[1..k];
            let c = match ent {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                "nbsp" => Some(' '),
                _ => {
                    let n = if let Some(h) =
                        ent.strip_prefix("#x").or_else(|| ent.strip_prefix("#X"))
                    {
                        u32::from_str_radix(h, 16).ok()
                    } else {
                        ent.strip_prefix('#').and_then(|d| d.parse().ok())
                    };
                    n.and_then(char::from_u32)
                }
            };
            c.map(|c| (c, k))
        });
        match decoded {
            Some((c, k)) => {
                out.push(c);
                rest = &after[k + 1..];
            }
            None => {
                out.push('&');
                rest = &after[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_text_stays_as_it_is() {
        let s = "Bir roman.\n\nİkinci paragraf: 3 < 5 & doğru.";
        assert!(!is_html(s));
        assert_eq!(to_plain(s), s);
        assert_eq!(for_book(s, "Yeni metin."), "Yeni metin.");
    }

    #[test]
    fn calibre_html_reads_as_paragraphs() {
        let s = "<div>\n<p>Dünya şiirinin başyapıtı &quot;İlahi\n Komedya&quot;.</p>\
                 <p>Satır bir<br/>satır  iki</p></div>";
        assert!(is_html(s) && !has_formatting(s));
        assert_eq!(
            to_plain(s),
            "Dünya şiirinin başyapıtı \"İlahi Komedya\".\n\nSatır bir\nsatır iki"
        );
    }

    #[test]
    fn formatting_is_noticed_and_dropped_in_plain_text() {
        let s = "<p>A <i>very</i> <b>good</b> book &#8212; <a href=\"x\">link</a>.</p>";
        assert!(has_formatting(s));
        assert_eq!(to_plain(s), "A very good book — link.");
    }

    #[test]
    fn html_written_back_round_trips() {
        let plain = "First & <best>.\nSame paragraph.\n\nSecond.";
        let html = to_html(plain);
        assert_eq!(
            html,
            "<p>First &amp; &lt;best&gt;.<br/>Same paragraph.</p><p>Second.</p>"
        );
        assert_eq!(to_plain(&html), plain);
        assert_eq!(for_book("<p>old</p>", plain), html);
    }

    #[test]
    fn odd_input_does_not_panic() {
        for s in [
            "<",
            "<p",
            "a < b",
            "<!-- x",
            "&",
            "&#xZZ;",
            "<p>&amp</p>",
            "<1>",
        ] {
            let _ = to_plain(s);
            let _ = is_html(s);
        }
        assert_eq!(to_plain("a < b"), "a < b");
        // An encoded space at a line's end goes with the line's edges.
        assert_eq!(to_plain("<p>end&#160;</p><p>&#160;next</p>"), "end\n\nnext");
    }
}
