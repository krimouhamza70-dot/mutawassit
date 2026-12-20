//! تحويل نص المحتوى البسيط إلى HTML.
//!
//! الصيغة:
//! - سطر فارغ يفصل الفقرات، و`- ` في أول السطر عنصر قائمة.
//! - `> ` في أول السطر: إطار «قاعدة / خاصية».
//! - `**نص**` غامق، و`$...$` صيغة رياضية تُعرض من اليسار إلى اليمين.
//! - `[a/b]` كسر يُعرض بشكل عمودي (البسط فوق المقام).
//! - `{fig:name}` في سطر مستقل: شكل هندسي من `figures.rs`.

pub fn escape(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            _ => o.push(c),
        }
    }
    o
}

/// يعالج العناصر داخل السطر بعد الهروب من HTML.
pub fn inline(s: &str) -> String {
    let e = escape(s);
    let e = fractions(&e);
    let e = pairs(&e, "**", "<b>", "</b>");
    pairs(&e, "$", "<bdi dir=\"ltr\" class=\"m\">", "</bdi>")
}

fn pairs(s: &str, mark: &str, open: &str, close: &str) -> String {
    let parts: Vec<&str> = s.split(mark).collect();
    if parts.len() < 3 {
        return s.to_string();
    }
    let mut o = String::new();
    let pairs_count = (parts.len() - 1) / 2 * 2; // علامات مقترنة فقط
    for (i, p) in parts.iter().enumerate() {
        o.push_str(p);
        if i < parts.len() - 1 {
            if i < pairs_count {
                o.push_str(if i % 2 == 0 { open } else { close });
            } else {
                o.push_str(mark);
            }
        }
    }
    o
}

fn fractions(s: &str) -> String {
    let mut o = String::new();
    let mut rest = s;
    while let Some(i) = rest.find('[') {
        o.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        let end = after.find(']');
        let inner = end.map(|e| &after[..e]);
        match inner {
            Some(inner)
                if inner.matches('/').count() == 1
                    && inner.chars().count() <= 24
                    && !inner.contains(['[', '(', ')']) =>
            {
                let (a, b) = inner.split_once('/').unwrap();
                o.push_str(&format!(
                    "<span class=\"frac\"><span>{}</span><span>{}</span></span>",
                    a.trim(),
                    b.trim()
                ));
                rest = &after[end.unwrap() + 1..];
            }
            _ => {
                o.push('[');
                rest = after;
            }
        }
    }
    o.push_str(rest);
    o
}

pub fn render(src: &str) -> String {
    #[derive(PartialEq, Clone, Copy)]
    enum K {
        None,
        P,
        Ul,
        Rule,
    }
    fn flush(html: &mut String, kind: &mut K, buf: &mut Vec<String>) {
        if !buf.is_empty() {
            match kind {
                K::Ul => {
                    html.push_str("<ul>");
                    for l in buf.iter() {
                        html.push_str(&format!("<li>{l}</li>"));
                    }
                    html.push_str("</ul>");
                }
                K::Rule => html.push_str(&format!("<div class=\"rule\">{}</div>", buf.join("<br>"))),
                _ => html.push_str(&format!("<p>{}</p>", buf.join("<br>"))),
            }
        }
        buf.clear();
        *kind = K::None;
    }
    let mut html = String::new();
    let mut kind = K::None;
    let mut buf: Vec<String> = Vec::new();
    for raw in src.trim().lines() {
        let l = raw.trim();
        let (k, text) = if l.is_empty() {
            flush(&mut html, &mut kind, &mut buf);
            continue;
        } else if let Some(name) = l.strip_prefix("{fig:").and_then(|t| t.strip_suffix('}')) {
            flush(&mut html, &mut kind, &mut buf);
            if let Some(svg) = crate::figures::figure(name.trim()) {
                html.push_str(&format!("<figure class=\"fig\">{svg}</figure>"));
            }
            continue;
        } else if let Some(t) = l.strip_prefix("## ") {
            flush(&mut html, &mut kind, &mut buf);
            html.push_str(&format!("<h3>{}</h3>", inline(t)));
            continue;
        } else if let Some(t) = l.strip_prefix("- ") {
            (K::Ul, t)
        } else if let Some(t) = l.strip_prefix('>') {
            (K::Rule, t.trim_start())
        } else {
            (K::P, l)
        };
        if k != kind {
            flush(&mut html, &mut kind, &mut buf);
            kind = k;
        }
        buf.push(inline(text));
    }
    flush(&mut html, &mut kind, &mut buf);
    html
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fraction_and_math() {
        assert_eq!(
            inline("[3/4]"),
            "<span class=\"frac\"><span>3</span><span>4</span></span>"
        );
        assert_eq!(inline("$2 + 3$"), "<bdi dir=\"ltr\" class=\"m\">2 + 3</bdi>");
        assert_eq!(inline("**مهم**"), "<b>مهم</b>");
    }

    #[test]
    fn geometry_brackets_untouched() {
        assert_eq!(inline("القطعة [AB] ونصف المستقيم [AB)"), "القطعة [AB] ونصف المستقيم [AB)");
    }

    #[test]
    fn escapes_html_and_unpaired_marks() {
        assert_eq!(inline("a < b $x"), "a &lt; b $x");
    }

    #[test]
    fn blocks() {
        let h = render("## عنوان\nنص\n\n- أ\n- ب\n\n> قاعدة");
        assert!(h.contains("<h3>عنوان</h3><p>نص</p>"));
        assert!(h.contains("<ul><li>أ</li><li>ب</li></ul>"));
        assert!(h.contains("<div class=\"rule\">قاعدة</div>"));
    }

    #[test]
    fn heading_followed_by_rule_and_list() {
        let h = render("## خاصية\n> قاعدة\n## مثال\nنص\n- أ\n- ب");
        assert_eq!(
            h,
            "<h3>خاصية</h3><div class=\"rule\">قاعدة</div><h3>مثال</h3><p>نص</p><ul><li>أ</li><li>ب</li></ul>"
        );
    }
}
