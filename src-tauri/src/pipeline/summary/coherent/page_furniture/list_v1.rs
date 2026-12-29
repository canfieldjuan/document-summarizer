//! Only recurring, independently bounded metadata at the physical page edge.
//! Never use a digit-stripped fingerprint or infer furniture from repetition alone.
use super::*;

struct Line<'a> {
    block: &'a NormalizedBlock,
    start: usize,
    end: usize,
    text: &'a str,
}

fn lines(block: &NormalizedBlock) -> impl Iterator<Item = Line<'_>> {
    let mut offset = 0;
    block.text.split_inclusive('\n').filter_map(move |raw| {
        let start = offset;
        offset += raw.len();
        let text = raw.trim();
        (!text.is_empty()).then_some(Line {
            block,
            start,
            end: offset,
            text,
        })
    })
}

// Only remove an imprint if its entire range has a recognized end. In
// particular, a payment sentence appended to a copyright line is not metadata.
fn imprint(text: &str) -> bool {
    let lower = normalized(text);
    let Some((prefix, rest)) = lower.split_once("copyright ") else {
        return false;
    };
    let Some((years, notice)) = rest.split_once(". all rights reserved.") else {
        return false;
    };
    let years = years.trim_start_matches('©').replace(" and ", " ");
    let mut years = years.split([',', ' ']).filter(|s| !s.is_empty()).peekable();
    if years.peek().is_none()
        || !years.all(|s| s.len() == 4 && s.bytes().all(|b| b.is_ascii_digit()))
    {
        return false;
    }
    if prefix.is_empty() {
        return notice == " licensed reproduction only.";
    }

    // A document identifier, declaration of marks and production credit.
    // Do not absorb a subsequent paragraph just because its first line repeats.
    let Some((id, edition)) = prefix.split_once(" document ") else {
        return false;
    };
    let Some((marks, credit)) = notice.split_once(". this document ") else {
        return false;
    };
    let Some((producer, license)) = credit.split_once(" license number ") else {
        return false;
    };
    let Some(credit) = producer
        .strip_suffix('.')
        .and_then(|s| s.strip_prefix("was electronically produced "))
    else {
        return false;
    };
    id.split_whitespace().count() == 1
        && edition.strip_suffix(". ").is_some_and(|v| !v.contains('.'))
        && marks.contains(" trademarks of ")
        && !marks.contains('.')
        && !credit.contains('.')
        && license
            .strip_suffix('.')
            .is_some_and(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
        && !operative(&lower)
}

fn edge_key<'a>(
    line: &'a str,
    page: u32,
    total: usize,
    title: &str,
) -> Option<(&'a str, &'static str)> {
    let (label, counter) = line.rsplit_once(" | ").unwrap_or(("", line));
    let kind = if counter == format!("Page {page}") {
        "page"
    } else if counter == format!("Page {page} of {total}") {
        "of"
    } else {
        return (line == title || matches!(line, "CONFIDENTIAL" | "DRAFT" | "INTERNAL USE ONLY"))
            .then_some((line, "fixed"));
    };
    (label.is_empty() || label == title).then_some((label, kind))
}

pub(super) fn candidates(document: &NormalizedDocument) -> Vec<Candidate> {
    // The normalized input has no separate title field. Require evidence of
    // a typed opening title as well as the identical recurring edge label.
    let title = document
        .pages
        .iter()
        .flat_map(|p| &p.content)
        .flat_map(lines)
        .next()
        .map(|l| l.text.split_once(" | ").map_or(l.text, |(name, _)| name))
        .filter(|name| running_label(name, 1) && !name.contains([':', '|']))
        .unwrap_or("");
    let mut result = Vec::new();
    for page in &document.pages {
        let n = page.page_number;
        let rows = page.content.iter().flat_map(lines).collect::<Vec<_>>();
        let Some((first, last)) = rows.first().zip(rows.last()) else {
            continue;
        };
        let mut add = |row: &Line<'_>, end: usize, key: String| {
            result.push(Candidate {
                block_id: row.block.block_id.clone(),
                page: n,
                start: row.start,
                end,
                key: Some(key),
                minimum_pages: 2,
            });
        };
        for (side, row) in [("top", first), ("bottom", last)] {
            if let Some((label, kind)) = edge_key(row.text, n, document.pages.len(), title) {
                add(row, row.end, format!("{side}:{kind}:{label}"));
            }
        }
        // Check both edges of the original page, never each block's interior.
        let end = rows.len() - usize::from(page_number(last.text, n));
        let visible = &rows[..end];
        // Only the first row and the final copyright notice can be at an
        // edge. Stop at the credit's own line, even with no blank separator.
        let copyright = |line: &Line<'_>| normalized(line.text).contains("copyright");
        let bottom = visible.iter().rposition(copyright);
        if let Some(index) = bottom.filter(|&i| i != 0) {
            let row = &visible[index];
            let end = &visible[visible.len() - 1];
            if row.block.block_id == end.block.block_id {
                let text = row.block.text[row.start..end.end].trim();
                if imprint(text) {
                    add(row, end.end, format!("bottom:imprint:{text}"));
                }
            }
        }
        if copyright(first) {
            // Find the closing credit once rather than repeatedly scanning
            // every progressively longer prefix of a copyright-led page.
            let end = visible
                .iter()
                .take_while(|r| r.block.block_id == first.block.block_id)
                .find(|row| {
                    let text = normalized(row.text);
                    text.ends_with("licensed reproduction only.")
                        || text.contains("license number ")
                });
            if let Some(row) = end {
                let text = first.block.text[first.start..row.end].trim();
                if imprint(text) {
                    add(first, row.end, format!("top:imprint:{text}"));
                }
            }
        }
    }
    result
}
