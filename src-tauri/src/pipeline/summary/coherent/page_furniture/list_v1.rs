//! Additional evidence required by the list policy at the shared page edges.
use super::*;

pub(super) fn title(document: &NormalizedDocument) -> &str {
    document
        .pages
        .iter()
        .flat_map(|p| &p.content)
        .flat_map(|b| b.text.lines())
        .map(str::trim)
        .find(|s| !s.is_empty())
        .map(|s| s.split_once(" | ").map_or(s, |(name, _)| name))
        .filter(|name| running_label(name, 1) && !name.contains([':', '|']))
        .unwrap_or("")
}

pub(super) fn edge_key(line: &str, page: u32, total: usize, title: &str) -> Option<String> {
    let (label, counter) = line.rsplit_once(" | ").unwrap_or(("", line));
    if let Some(shape) = counter_shape(counter, page, Some(total)) {
        return (label.is_empty() || label == title).then(|| format!("{label}|{shape}"));
    }
    (line == title || matches!(line, "CONFIDENTIAL" | "DRAFT" | "INTERNAL USE ONLY"))
        .then(|| line.to_owned())
}

// The shared notice scan is paragraph-bounded. Stop sooner if a credit
// finishes before another sentence on a separate physical row.
pub(super) fn end_row(line: &str, following: &str) -> bool {
    let s = normalized(line);
    s.ends_with("licensed reproduction only.")
        || s.contains("copyright laws.")
        || s.contains("license number ")
            && s.ends_with('.')
            && !normalized(following).starts_with("electronic copying")
}

// Require a complete, bounded credit before dropping the shared match.
// Only the physically attached, verified page number varies between copies.
pub(super) fn notice_key(
    text: &str,
    page: u32,
    top: bool,
    bottom: bool,
    cover: bool,
) -> Option<String> {
    let text = text.trim();
    let attached = text
        .rsplit_once(char::is_whitespace)
        .filter(|(_, n)| *n == page.to_string());
    let body = attached
        .map_or(text, |(s, _)| s)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let lower = body.to_lowercase();
    let (prefix, rest) = lower.split_once("copyright ")?;
    let (years, notice) = rest.split_once(". all rights reserved.")?;
    let years = years.trim_start_matches('©').replace(" and ", " ");
    let mut years = years.split([',', ' ']).filter(|s| !s.is_empty()).peekable();
    if years.peek().is_none()
        || !years.all(|s| s.len() == 4 && s.bytes().all(|b| b.is_ascii_digit()))
    {
        return None;
    }
    if prefix.is_empty() {
        if notice != " licensed reproduction only." {
            return None;
        }
    } else {
        let (id, edition) = prefix.split_once(" document ")?;
        let (marks, credit) = notice.split_once(". this document ")?;
        let (producer, license) = credit.split_once(" license number ")?;
        let producer = producer
            .strip_suffix('.')?
            .strip_prefix("was electronically produced ")?;
        let (number, tail) = license.split_once('.')?;
        if id.split_whitespace().count() != 1
            || edition.strip_suffix(". ")?.contains('.')
            || !marks.contains(" trademarks of ")
            || marks.contains('.')
            || producer.contains('.')
            || number.is_empty()
            || !number.bytes().all(|b| b.is_ascii_digit())
        {
            return None;
        }
        if !tail.is_empty() {
            let subject = tail
                .strip_prefix(" electronic copying of ")?
                .strip_suffix(" is prohibited and constitutes a violation of copyright laws.")?;
            if subject.contains(['.', ';', ':', '$']) {
                return None;
            }
        }
    }
    // A counter attached to a credit in the top band also marks its
    // physical edge when a cover title precedes it on the first page.
    let side = if top || cover && attached.is_some() {
        "top"
    } else if bottom {
        "bottom"
    } else {
        return None;
    };
    Some(format!("{side}:imprint:{body}"))
}
