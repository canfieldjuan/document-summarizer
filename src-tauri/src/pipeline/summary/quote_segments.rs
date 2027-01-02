//! Version-14 source units. Historical segmentation stays in the parent module.
use super::{
    analysis_sentence_boundary, analysis_sentence_units_v13, AnalysisQuoteSegmentation,
    MAX_ANALYSIS_QUOTE_CHARACTERS,
};
use unicode_segmentation::UnicodeSegmentation;

#[cfg(test)]
mod fields;
#[cfg(test)]
mod lists;

#[cfg(test)]
pub(super) struct ListUnit {
    pub bytes: std::ops::Range<usize>,
    pub complete: bool,
    pub printed_field: bool,
    pub document_end: bool,
}

#[cfg(test)]
pub(super) use fields::continues_field;

// These are source ranges, never rewritten text. An unavailable range is retained
// until packing so nothing on either side can silently absorb or hide its loss.
struct Unit {
    start: usize,
    end: usize,
    complete: bool,
}

pub(super) fn segment(source: &str) -> AnalysisQuoteSegmentation {
    let trimmed = source.trim();
    if trimmed.chars().count() <= MAX_ANALYSIS_QUOTE_CHARACTERS {
        return AnalysisQuoteSegmentation {
            segments: (!trimmed.is_empty())
                .then(|| trimmed.to_string())
                .into_iter()
                .collect(),
            omitted_source_units: 0,
        };
    }

    let mut units = Vec::new();
    for group in groups(source, MAX_ANALYSIS_QUOTE_CHARACTERS) {
        let text = &source[group.start..group.end];
        // Multiple physical field rows establish an indivisible form layout.
        // A single field may instead be colon-prefixed prose: preserve it whole
        // when bounded, but let oversized prose use the sentence policy below.
        let fields = form_values(text, true).len();
        if fields > 1
            || text.chars().count() <= MAX_ANALYSIS_QUOTE_CHARACTERS
                && (fields > 0
                    || analysis_sentence_boundary(source, group.start, group.end, group.end, false))
        {
            units.push(group);
            continue;
        }
        let retained = retained_prose_ranges(text);
        units.extend(prose_units(source, group, &retained));
    }

    let mut result = AnalysisQuoteSegmentation {
        segments: Vec::new(),
        omitted_source_units: 0,
    };
    let mut packed: Option<Unit> = None;
    for unit in units {
        if !unit.complete
            || source[unit.start..unit.end].chars().count() > MAX_ANALYSIS_QUOTE_CHARACTERS
        {
            flush(source, &mut packed, &mut result.segments);
            result.omitted_source_units += 1;
        } else if let Some(previous) = packed.as_mut() {
            if source[previous.start..unit.end].chars().count() <= MAX_ANALYSIS_QUOTE_CHARACTERS {
                previous.end = unit.end;
            } else {
                flush(source, &mut packed, &mut result.segments);
                packed = Some(unit);
            }
        } else {
            packed = Some(unit);
        }
    }
    flush(source, &mut packed, &mut result.segments);
    result
}

fn groups(source: &str, form_limit: usize) -> Vec<Unit> {
    let mut groups: Vec<Unit> = Vec::new();
    for (start, end) in paragraphs(source) {
        if let Some(previous) = groups.last_mut() {
            let before = &source[previous.start..previous.end];
            let next = &source[start..end];
            let bounded_form = form_group(next)
                && !before.ends_with([':', ';', ',', '-'])
                && next.chars().count() <= form_limit;
            if lead_in(before) && !bounded_form || qualification(next) {
                previous.end = end;
                continue;
            }
        }
        groups.push(Unit {
            start,
            end,
            complete: true,
        });
    }

    groups
}

fn prose_units(source: &str, group: Unit, retained: &[(usize, usize)]) -> Vec<Unit> {
    prose_with_boundary(source, group, retained, |start, end, limit| {
        analysis_sentence_boundary(source, start, end, limit, false)
    })
}

fn prose_with_boundary(
    source: &str,
    group: Unit,
    retained: &[(usize, usize)],
    boundary: impl Fn(usize, usize, usize) -> bool,
) -> Vec<Unit> {
    let text = &source[group.start..group.end];
    let mut start = group.start;
    let mut group_units: Vec<Unit> = Vec::new();
    for (offset, sentence) in text.split_sentence_bound_indices() {
        let end = group.start + offset + sentence.len();
        let relative_end = text[..offset + sentence.len()].trim_end().len();
        if !boundary(start, end, group.end)
            || retained
                .iter()
                .any(|&(begin, finish)| begin < relative_end && relative_end < finish)
        {
            continue;
        }
        let unit = trimmed_unit(source, start, end, true);
        if let Some(previous) = group_units.last_mut() {
            if qualification(&source[unit.start..unit.end]) {
                previous.end = unit.end;
                start = end;
                continue;
            }
        }
        group_units.push(unit);
        start = end;
    }
    if !source[start..group.end].trim().is_empty() {
        let tail = trimmed_unit(source, start, group.end, false);
        if let Some(previous) = group_units.last_mut() {
            if qualification(&source[tail.start..tail.end]) {
                previous.end = tail.end;
                previous.complete = false;
            } else {
                group_units.push(tail);
            }
        } else {
            group_units.push(tail);
        }
    }
    group_units
}

// Only a demonstrated break can release the first point after an unfinished
// range. Neither casing nor the final token proves sentence independence.
#[cfg(test)]
enum RangeEnd {
    Missing,
    Independent,
    Unfinished,
    Question,
    WrappedContact,
}

#[cfg(test)]
pub(super) struct ListBoundaries<'a> {
    prior: RangeEnd,
    last_block: Option<&'a str>,
    open_list: Option<lists::Sequence>,
    repeated: std::collections::HashSet<(&'a str, usize)>,
}

#[cfg(test)]
impl<'a> ListBoundaries<'a> {
    pub(super) fn new(doc: &'a super::NormalizedDocument) -> Self {
        // Index the last printed row once per page, never an interior copy.
        // This is evidence of a break only. Every row stays in the catalog.
        let mut seen = std::collections::HashMap::new();
        let mut repeated = std::collections::HashSet::new();
        for page in &doc.pages {
            if let Some(block) = page
                .content
                .iter()
                .rev()
                .find(|b| !b.text.trim().is_empty())
            {
                let text = block.text.trim_end();
                let row = text.rsplit('\n').next().unwrap().trim_start();
                let key = (block.block_id.as_str(), text.len() - row.len());
                if let Some(previous) = seen.insert(row, key) {
                    repeated.extend([previous, key]);
                }
            }
        }
        Self {
            prior: RangeEnd::Independent,
            last_block: doc
                .pages
                .last()
                .and_then(|page| page.content.last())
                .map(|b| b.block_id.as_str()),
            open_list: None,
            repeated,
        }
    }

    pub(super) fn missing_page(&mut self) {
        self.prior = RangeEnd::Missing;
        self.open_list = None;
    }

    pub(super) fn units<const PRINTED_ROWS: bool>(
        &mut self,
        block: &super::NormalizedBlock,
        range: std::ops::Range<usize>,
        page: u32,
        more_in_block: bool,
    ) -> impl Iterator<Item = ListUnit> {
        let source = &block.text[range.clone()];
        let opening = source.trim_start();
        let mut after_question = matches!(self.prior, RangeEnd::Question);
        let mut field_starts = std::collections::HashSet::new();
        let mut parts = Vec::new();
        let document_end = PRINTED_ROWS
            && self.last_block == Some(block.block_id.as_str())
            && range.end == block.text.len();
        for group in groups(source, super::MAX_CLAIM_CHARACTERS) {
            if PRINTED_ROWS {
                fields::split(
                    source,
                    group,
                    after_question,
                    document_end,
                    &mut parts,
                    &mut field_starts,
                );
            } else {
                list_group(source, group, after_question, false, &mut parts);
            }
        }
        let starts_with_field = field_starts.contains(&(source.len() - opening.len()));
        let mut continuation = self.open_list.take().and_then(|mut seq| {
            seq.resume(
                opening,
                matches!(self.prior, RangeEnd::Unfinished),
                starts_with_field,
            )
            .then_some(seq)
        });
        let carry = continuation.is_some()
            || match self.prior {
                RangeEnd::Independent => false,
                RangeEnd::Missing => lists::missing_introduction(opening),
                RangeEnd::Question | RangeEnd::Unfinished => {
                    starts_with_field || !section_start(opening)
                }
                // The label and address can interrupt a governing condition.
                // Require evidence from the next range before releasing it.
                RangeEnd::WrappedContact => !clause_marker(opening)
                    .is_some_and(|(rest, _)| rest.starts_with(char::is_uppercase)),
            };
        let mut result: Vec<Unit> = Vec::new();
        let mut prefix = None;
        let mut last_run = lists::Run::default();
        let mut parts = parts.into_iter();
        while let Some(mut unit) = parts.next() {
            last_run = lists::bind(source, &mut unit, parts.as_slice(), continuation.take());
            if last_run.consumed > 0 {
                parts.nth(last_run.consumed - 1);
            }
            if !(carry && result.is_empty())
                && !field_starts.contains(&unit.start)
                && clause_heading(source, &unit, prefix, after_question)
            {
                prefix.get_or_insert(unit.start);
                continue;
            }
            unit.start = prefix.take().unwrap_or(unit.start);
            // A question governs the next answer, including a run of
            // questions with one answer. Only this range owns the bytes.
            let text = &source[unit.start..unit.end];
            if after_question && after_marker(text).is_none() {
                if let Some(prompt) = result.pop() {
                    unit.start = prompt.start;
                }
            }
            after_question = question(text);
            unit.complete &= !after_question;
            result.push(unit);
        }
        if let Some(start) = prefix {
            after_question = false;
            result.push(Unit {
                start,
                end: source.trim_end().len(),
                complete: false,
            });
        }
        // Only the last run can continue beyond this range.
        self.open_list = last_run.carry;
        // Record physical completion before withholding the dependent unit.
        // A completed continuation must not poison the next range.
        if let Some(last) = result.last() {
            let offset = range.start + last.start;
            // A title set apart before excluded furniture can introduce the
            // body in this same block. Never use it to release another page.
            let cover = more_in_block
                && blank_after_first_line(source)
                && super::coherent::page_furniture::running_label(source, page);
            self.prior = if after_question {
                RangeEnd::Question
            } else if last.complete
                || PRINTED_ROWS && fields::independent_value(&source[last.start..last.end])
                || last_run.finished
                || cover
                || self.repeated.contains(&(block.block_id.as_str(), offset))
            {
                RangeEnd::Independent
            } else {
                unfinished_end(source, last, page)
            };
            if carry {
                result[0].complete = false;
            }
        }
        let final_offset = document_end.then(|| source.trim_end().len());
        result.into_iter().map(move |u| ListUnit {
            bytes: range.start + u.start..range.start + u.end,
            complete: u.complete,
            printed_field: field_starts.contains(&u.start),
            document_end: final_offset == Some(u.end),
        })
    }
}

#[cfg(test)]
fn list_group(
    source: &str,
    group: Unit,
    after_question: bool,
    document_end: bool,
    parts: &mut Vec<Unit>,
) {
    let values = form_values(&source[group.start..group.end], false);
    if values.is_empty() {
        parts.extend(list_prose(source, group, after_question, document_end));
    } else {
        parts.push(Unit {
            complete: !values.iter().any(|v| unfinished_condition(v.trim_end())),
            ..group
        });
    }
}

#[cfg(test)]
fn line_start(source: &str, offset: usize) -> bool {
    source[..offset]
        .trim_end_matches(|c: char| c != '\n' && c.is_whitespace())
        .chars()
        .next_back()
        .is_none_or(|c| c == '\n')
}

#[cfg(test)]
fn unfinished_end(source: &str, unit: &Unit, page: u32) -> RangeEnd {
    use super::{coherent::page_furniture, eligibility};
    let text = &source[unit.start..unit.end];
    // A wrapped contact field needs both its own label row and a value
    // occupying the entire next row. Prose ending in an address can continue.
    if let Some((before, value)) = text.rsplit_once('\n') {
        let label = before.rsplit('\n').next().unwrap();
        return if line_start(source, unit.start + before.len() - label.len())
            && lone_label(label.trim())
            && eligibility::contact_value(value.trim())
        {
            RangeEnd::WrappedContact
        } else {
            RangeEnd::Unfinished
        };
    }
    if !line_start(source, unit.start) {
        return RangeEnd::Unfinished;
    }
    let bare = text
        .strip_prefix('-')
        .and_then(|v| v.strip_suffix('-'))
        .unwrap_or(text)
        .trim();
    let independent = bare.parse::<u32>().is_ok()
        || page_furniture::page_number(text, page)
        || eligibility::contact_row(text)
        || blank_form_line(text)
        || lone_label(text)
        // A longer uppercase tail needs the same-edge evidence in ListBoundaries.
        || !text.contains(char::is_whitespace) && printed_label(text);
    if independent {
        RangeEnd::Independent
    } else {
        RangeEnd::Unfinished
    }
}

#[cfg(test)]
fn blank_form_line(text: &str) -> bool {
    let label = text.trim_end_matches('_').trim_end().trim_end_matches(':');
    text.ends_with("___") && (label.is_empty() || super::eligibility::heading_title(label, 1))
}

#[cfg(test)]
fn lone_label(text: &str) -> bool {
    text.strip_suffix(':').is_some_and(|label| {
        !label.contains(char::is_whitespace) && super::eligibility::heading_title(label, 1)
    })
}

#[cfg(test)]
fn printed_label(text: &str) -> bool {
    text.split_whitespace()
        .all(|word| word.chars().all(char::is_uppercase))
        && super::eligibility::heading_title(text, 1)
}

#[cfg(test)]
fn numbered_title(label: &str) -> bool {
    let words = label
        .replace(['-', '–', '—', '/', '&'], " ")
        .replace(['\'', '’'], "");
    super::eligibility::heading_title(&words, 1)
}

// Parse the printed ordinal once for both boundary rules. The flag
// distinguishes an unadorned dotted ordinal from an explicit marker.
#[cfg(test)]
fn clause_marker(text: &str) -> Option<(&str, bool)> {
    use super::coherent::whole_clauses::article_ordinal;
    let named = text.split_once(char::is_whitespace);
    if let Some((_, tail)) = named.filter(|(name, _)| name.eq_ignore_ascii_case("article")) {
        let tail = tail.trim_start();
        let (ordinal, rest) = tail.split_once(char::is_whitespace).unwrap_or((tail, ""));
        let ordinal = ordinal.strip_suffix('.').unwrap_or(ordinal);
        article_ordinal(&ordinal.to_ascii_uppercase())?;
        return Some((rest.trim_start(), false));
    }
    let section = named
        .filter(|(name, _)| name.eq_ignore_ascii_case("section"))
        .map(|(_, s)| s)
        .or_else(|| text.strip_prefix('§'));
    let (rest, bare, _) = ordinal_marker(text, section)?;
    Some((rest, bare))
}

#[cfg(test)]
fn ordinal_marker<'a>(
    text: &'a str,
    section: Option<&'a str>,
) -> Option<(&'a str, bool, Option<lists::Marker>)> {
    use super::coherent::whole_clauses::{article_ordinal, decimal_marker};
    let text = section.unwrap_or(text).trim_start();
    let (raw, rest) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
    let rest = rest.trim_start();
    let marker = raw
        .strip_prefix('(')
        .and_then(|s| s.strip_suffix(')'))
        .map(|s| ('(', s))
        .or_else(|| raw.strip_suffix(')').map(|s| (')', s)))
        .or_else(|| raw.strip_suffix('.').map(|s| ('.', s)));
    let bare = marker.is_none() && section.is_none();
    if bare && !raw.contains('.') {
        return None;
    }
    let number = marker.map_or(raw, |(_, n)| n);
    (decimal_marker(number).is_some()
        || matches!(number.as_bytes(), [b'a'..=b'z' | b'A'..=b'Z'])
        || article_ordinal(&number.to_ascii_uppercase()).is_some())
    .then(|| {
        (
            rest,
            bare,
            marker.map(|(delimiter, n)| lists::Marker::Ordinal {
                delimiter,
                number: n.to_owned(),
            }),
        )
    })
}

#[cfg(test)]
fn after_marker(text: &str) -> Option<&str> {
    let (rest, bare) = clause_marker(text)?;
    // Ordinary prose still needs title evidence to distinguish a bare
    // decimal clause from an amount followed by a capitalized unit.
    if bare {
        let title = rest.split(['.', ':', '\n']).next().unwrap_or("");
        if !numbered_title(title) {
            return None;
        }
    }
    Some(rest)
}

#[cfg(test)]
fn blank_after_first_line(text: &str) -> bool {
    text.lines()
        .nth(1)
        .is_some_and(|next| next.trim().is_empty())
}

#[cfg(test)]
fn section_start(text: &str) -> bool {
    let line = text.lines().next().unwrap_or("");
    after_marker(text).is_some()
        || line
            .split_once(':')
            .is_some_and(|(label, _)| printed_label(label))
        || blank_after_first_line(text)
            && super::eligibility::heading_title(line.trim_end().trim_end_matches(['.', ':']), 1)
}

#[cfg(test)]
fn question(text: &str) -> bool {
    text.trim_end_matches(super::is_analysis_sentence_closer)
        .ends_with(['?', '？', '؟'])
}

// Unicode sentence boundaries can include a following lowercase ordinal
// in the preceding sentence. Offer the same sentence owner a boundary
// immediately before a confirmed marker, retaining abbreviation protection.
#[cfg(test)]
fn list_prose(source: &str, group: Unit, after_question: bool, document_end: bool) -> Vec<Unit> {
    // Keep “No. 12.” intact. After a question, a paragraph end, a separate
    // row or the next clause distinguishes a negative from a reference.
    // Use the same decision before a marker and inside the resulting slice.
    let boundary = |start: usize, end: usize, limit: usize| {
        let printed = source[start..end].trim_end();
        if lists::item(printed.trim_start()).is_some_and(|(_, body)| body.is_empty()) {
            return false;
        }
        if fields::sentence_boundary(source, start, end, limit, document_end) {
            return true;
        }
        let token = printed.split_whitespace().next_back().unwrap_or_default();
        if !token.eq_ignore_ascii_case("no.") {
            return false;
        }
        let row_end = start + printed.len();
        let row_start = row_end - token.len();
        let before = source[..row_start].trim_end();
        let follows_question = if before.is_empty() {
            after_question
        } else {
            question(before)
        };
        let rest = &source[row_end..group.end];
        follows_question
            && (rest.is_empty()
                || line_start(source, row_start)
                    && rest.lines().next().is_none_or(|s| s.trim().is_empty())
                || after_marker(rest.trim_start()).is_some_and(|body| !body.is_empty()))
    };
    let mut units = Vec::new();
    let mut start = group.start;
    for (offset, mark) in
        source[group.start..group.end].match_indices(['.', '?', '!', ':', ';', '\n'])
    {
        let end = group.start + offset + 1;
        let rest = &source[end..group.end];
        if end <= start || mark != "\n" && !rest.starts_with(char::is_whitespace) {
            continue;
        }
        let next = rest.trim_start();
        let split = if matches!(mark, ":" | ";" | "\n") {
            lists::item(next).is_some()
        } else {
            (after_marker(next).is_some() || lists::item(next).is_some())
                && boundary(start, end, group.end)
        };
        if split {
            units.extend(prose_with_boundary(
                source,
                Unit {
                    start,
                    end,
                    complete: true,
                },
                &[],
                boundary,
            ));
            start = group.end - next.len();
        }
    }
    units.extend(prose_with_boundary(
        source,
        Unit { start, ..group },
        &[],
        boundary,
    ));
    units
}

#[cfg(test)]
fn clause_heading(source: &str, unit: &Unit, prefix: Option<usize>, after_question: bool) -> bool {
    let text = &source[unit.start..unit.end];
    let rest = after_marker(text);
    let title = rest.unwrap_or(text);
    if title.is_empty() {
        return true;
    }
    let Some(label) = title.strip_suffix('.') else {
        return false;
    };
    // Only a bare marker licenses a title in the next sentence. Once the
    // title is present, a short answer is the governed point.
    let numbered =
        prefix.is_some_and(|start| after_marker(source[start..unit.start].trim_end()) == Some(""));
    if numbered || rest.is_some() {
        numbered_title(label)
    } else {
        // A new line does not turn a short answer into a heading.
        !after_question
            && line_start(source, unit.start)
            && super::eligibility::heading_title(label, 1)
    }
}

// A field value may be a scalar without punctuation. A governing clause
// within that field still needs its own ending, even after a line break.
#[cfg(test)]
fn unfinished_condition(text: &str) -> bool {
    if analysis_sentence_boundary(text, 0, text.len(), text.len(), false) {
        return false;
    }
    let lower = text.to_lowercase();
    let words = lower
        .split(|c: char| !c.is_alphabetic())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>();
    let phrase = format!(" {} ", words.join(" "));
    text.ends_with([':', ';', ',', '-'])
        || QUALIFIERS
            .iter()
            .any(|q| phrase.contains(&format!(" {} ", q.trim_end_matches([' ', ',']))))
        || words
            .iter()
            .any(|w| matches!(*w, "if" | "when" | "must" | "shall"))
}

fn retained_prose_ranges(source: &str) -> Vec<(usize, usize)> {
    // Keep the frozen policy's bounded units whole. Use its original offsets,
    // not text matching: an omitted clause can contain an earlier identical copy.
    analysis_sentence_units_v13(source)
        .0
        .into_iter()
        .filter(|&(start, end)| source[start..end].chars().count() <= MAX_ANALYSIS_QUOTE_CHARACTERS)
        .collect()
}

fn trimmed_unit(source: &str, start: usize, end: usize, complete: bool) -> Unit {
    let text = &source[start..end];
    Unit {
        start: start + text.len() - text.trim_start().len(),
        end: start + text.trim_end().len(),
        complete,
    }
}

fn flush(source: &str, packed: &mut Option<Unit>, segments: &mut Vec<String>) {
    if let Some(unit) = packed.take() {
        segments.push(source[unit.start..unit.end].to_string());
    }
}

fn paragraphs(source: &str) -> Vec<(usize, usize)> {
    let mut ranges = Vec::new();
    let mut start = 0;
    let mut offset = 0;
    for line in source.split_inclusive('\n') {
        if line.trim().is_empty() {
            let unit = trimmed_unit(source, start, offset, true);
            if unit.start < unit.end {
                ranges.push((unit.start, unit.end));
            }
            start = offset + line.len();
        }
        offset += line.len();
    }
    let unit = trimmed_unit(source, start, source.len(), true);
    if unit.start < unit.end {
        ranges.push((unit.start, unit.end));
    }
    ranges
}

fn form_group(text: &str) -> bool {
    !form_values(text, true).is_empty()
}

fn form_values(text: &str, keep_bounded: bool) -> Vec<&str> {
    // Parse each field once. Its value extends to the next label, including
    // wrapped lines. Later labels cannot turn initial prose into a form.
    let mut values = Vec::new();
    let mut start = None;
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        if let Some(value) = label_value(line) {
            if let Some(previous) = start {
                values.push(&text[previous..offset]);
            }
            start = Some(offset + line.trim_end().len() - value.len());
        } else if start.is_none() && !line.trim().is_empty() && !line.trim_end().ends_with(':') {
            return Vec::new();
        }
        offset += line.len();
    }
    if let Some(last) = start {
        values.push(&text[last..]);
    }

    if keep_bounded && text.chars().count() <= MAX_ANALYSIS_QUOTE_CHARACTERS {
        return values;
    }
    let mut all_sentences = true;
    for value in &values {
        // A label can introduce ordinary prose. Keep the historical
        // abbreviation and decimal handling on each full value.
        let (sentences, _) = analysis_sentence_units_v13(value);
        if sentences
            .first()
            .is_some_and(|&(_, end)| !value[end..].trim().is_empty())
        {
            return Vec::new();
        }
        all_sentences &= !sentences.is_empty();
    }
    if all_sentences {
        Vec::new()
    } else {
        values
    }
}

fn label_value(line: &str) -> Option<&str> {
    let (label, value) = line.trim().split_once(':')?;
    let words = label.split_whitespace().count();
    ((1..=8).contains(&words)
        // Digits can belong to a field name, but number-led clause headings
        // must still reach prose segmentation, even inside parentheses.
        && label
            .chars()
            .find(|c| c.is_alphanumeric())
            .is_some_and(char::is_alphabetic)
        && label.chars().all(|c| {
            c.is_alphanumeric()
                || c.is_whitespace()
                || matches!(c, '-' | '/' | '(' | ')' | '\'' | '’' | '&' | '#')
        })
        && !value.trim().is_empty())
    .then_some(value)
}

fn lead_in(text: &str) -> bool {
    if text.ends_with([':', ';', ',', '-']) {
        return true;
    }
    !form_group(text) && !analysis_sentence_boundary(text, 0, text.len(), text.len(), false)
}

const QUALIFIERS: &[&str] = &[
    "unless ",
    "except ",
    "provided ",
    "subject to ",
    "however,",
    "only if ",
    "on condition ",
    "notwithstanding ",
];

pub(super) fn qualification(text: &str) -> bool {
    let text = text
        .trim_start_matches(|c: char| c.is_whitespace() || matches!(c, '(' | '['))
        .to_lowercase();
    QUALIFIERS.iter().any(|prefix| text.starts_with(prefix))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slice_two_article_requires_a_printed_ordinal() {
        for text in ["ARTICLE IIII.", "Article A.", "Article 0.", "Edition IV."] {
            assert_eq!(clause_marker(text), None, "{text}");
        }
        assert_eq!(clause_marker("Article iv Term."), Some(("Term.", false)));
    }

    #[test]
    fn bounded_whole_blocks_and_unusable_units_keep_the_existing_limits() {
        assert!(segment(" \r\n ").segments.is_empty());
        for length in [599, 600, 601] {
            for terminal in ["", "."] {
                let text = format!("{}{terminal}", "x".repeat(length - terminal.len()));
                let result = segment(&text);
                assert_eq!(result.segments.is_empty(), length > 600);
                assert_eq!(result.omitted_source_units, usize::from(length > 600));
            }
        }
    }

    #[test]
    fn wrapped_abbreviations_initials_and_decimals_do_not_become_sentence_cuts() {
        let first = format!("{}.", "a".repeat(549));
        for continuation in [
            "Staff contacted the Dept. Records office for the documented disposition schedule.",
            "Staff contacted the dept. Records office for the documented disposition schedule.",
            "Staff contacted the (Dept). Records office for the documented disposition schedule.",
            "Dr. A. Smith inspected the U.S. records with 3.14 units and archived the outcome.",
            "The N.A.S.A. Records office archived the documented disposition schedule and outcome.",
        ] {
            let result = segment(&format!("{first} {continuation}"));
            assert_eq!(result.segments, vec![first.clone(), continuation.into()]);
            assert_eq!(result.omitted_source_units, 0);
        }
    }

    #[test]
    fn oversized_qualified_units_are_withheld_together_and_processing_resumes() {
        let rule = format!(
            "The supplier {} work.",
            "must retain records for the scheduled ".repeat(12)
        );
        let exception = format!("Unless {} applies.", "the documented exception ".repeat(8));
        for separator in [" ", "\n\n", "\r\n \r\n"] {
            let source =
                format!("{rule}{separator}{exception}\n\nRetain the final complete sentence.");
            let result = segment(&source);
            assert_eq!(result.segments, vec!["Retain the final complete sentence."]);
            assert_eq!(result.omitted_source_units, 1);
        }
    }

    #[test]
    fn headings_and_wrapped_table_values_remain_attached() {
        let first = format!("{}.", "a".repeat(599));
        let table = "Coverage schedule:\r\n\r\nGeneral liability:\r\n  Each event: $500,000\r\n  Aggregate: $900,000";
        let source = format!("{first}\r\n\r\n{table}");
        let result = segment(&source);
        assert_eq!(result.segments, vec![first, table.into()]);
        assert_eq!(result.omitted_source_units, 0);
    }

    #[test]
    fn long_tables_and_dangling_prose_are_not_cut_into_ordinary_quotes() {
        let table = format!(
            "Coverage schedule:\nGeneral liability: {}",
            "covered equipment ".repeat(40)
        );
        let source =
            format!("{table}\n\nRetain the complete sentence. A dangling exception unless");
        let result = segment(&source);
        assert_eq!(result.segments, vec!["Retain the complete sentence."]);
        assert_eq!(result.omitted_source_units, 2);
    }

    #[test]
    fn a_bounded_form_survives_unrelated_unterminated_prose_but_not_a_governing_lead_in() {
        let prose = "unresolved preceding text ".repeat(26);
        let form = "Contract value not to exceed: $800\nOn site: No";
        let source = format!("{prose}\n\n{form}");
        let result = segment(&source);
        assert_eq!(result.segments, vec![form]);
        assert_eq!(result.omitted_source_units, 1);

        let governed = format!("{prose}subject to:\n\n{form}");
        let result = segment(&governed);
        assert!(result.segments.is_empty());
        assert_eq!(result.omitted_source_units, 1);
    }

    #[test]
    fn form_admission_uses_its_own_limit_and_keeps_governing_prefixes_attached() {
        let complete = format!("{}.", "a".repeat(599));
        for repeats in [1, 30] {
            let prefix = "unfinished text ".repeat(repeats);
            for size in [599, 600, 601] {
                let form = format!("Details: {}", "x".repeat(size - "Details: ".len()));
                let source = format!("{complete}\n\n{prefix}\n\n{form}");
                let result = segment(&source);
                assert_eq!(result.segments.contains(&form), size <= 600);
                assert!(result
                    .segments
                    .iter()
                    .all(|quote| source.contains(quote) && quote.chars().count() <= 600));
            }
            for punctuation in [':', ';', ',', '-'] {
                let form = "Details: documented procedures";
                let source = format!("{complete}\n\n{prefix}{punctuation}\n\n{form}");
                let result = segment(&source);
                assert!(!result.segments.iter().any(|quote| quote == form));
                for quote in result.segments.iter().filter(|quote| quote.contains(form)) {
                    assert!(quote.contains(prefix.trim()));
                }
            }
        }
    }

    #[test]
    fn retained_prose_ranges_use_positions_when_source_text_repeats() {
        let first = format!("The parties {} days.", "recorded details ".repeat(20));
        let repeated = format!(
            "Department staff contacted the Bldg. Records officers {} reviewed.",
            "checked details ".repeat(22)
        );
        let source = format!("{first} {repeated} {repeated}");
        let old = super::super::analysis_quote_segments_v13(&source);
        assert_eq!(old.segments, vec![repeated.clone()]);
        assert_eq!(old.omitted_source_units, 1);
        let result = segment(&source);
        assert_eq!(result.segments.last(), Some(&repeated));
        assert_eq!(result.omitted_source_units, 0);
    }

    #[test]
    fn prose_values_keep_complete_units_and_omit_unterminated_continuations() {
        let complete = format!(
            "Scope: The supplier {} records.",
            "keeps supporting ".repeat(20)
        );
        let source = format!(
            "{complete} {}\nDetails: {}",
            "Unresolved material ".repeat(10),
            "further documentation ".repeat(10)
        );
        let old = super::super::analysis_quote_segments_v13(&source);
        assert_eq!(old.segments, vec![complete.clone()]);
        let current = segment(&source);
        assert_eq!(current.segments, old.segments);
        assert_eq!(current.omitted_source_units, 1);
    }

    #[test]
    fn abbreviations_in_single_sentence_values_do_not_make_a_form_prose() {
        for token in ["Dept.", "Qzx.", "Dr. A.", "3.14"] {
            let first = format!(
                "Description: The {token} office {} recorded.",
                "documented details ".repeat(20)
            );
            let second = format!(
                "Conditions: The supplier {} completed.",
                "required procedures ".repeat(20)
            );
            let source =
                format!("Name: Example\n{first}\n{second}\n\nRetain the final complete sentence.");
            let current = segment(&source);
            assert_eq!(
                current.segments,
                vec!["Retain the final complete sentence."],
                "{token}"
            );
            assert_eq!(current.omitted_source_units, 1);
        }
    }

    #[test]
    fn bounded_question_answer_forms_keep_the_printed_answer() {
        let complete = format!("{}.", "a".repeat(599));
        for newline in ["\n", "\r\n"] {
            let form = format!("Total cost: $800{newline}Routine services on site? YES");
            let source = format!("{complete}{newline}{newline}{form}");
            let current = segment(&source);
            assert_eq!(current.segments, vec![complete.clone(), form]);
            assert_eq!(current.omitted_source_units, 0);
        }
    }

    #[test]
    fn mixed_form_values_remain_together_at_the_character_limit() {
        let complete = format!("{}.", "a".repeat(599));
        for newline in ["\n", "\r\n"] {
            for notes_first in [false, true] {
                for size in [599, 600, 601] {
                    let scalar = format!("Name: Example{newline}Phone: 555-0100{newline}Details: ");
                    let note = "Notes: Call before arrival.";
                    let padding =
                        "x".repeat(size - scalar.chars().count() - note.len() - newline.len());
                    let form = if notes_first {
                        format!("{note}{newline}{scalar}{padding}")
                    } else {
                        format!("{scalar}{padding}{newline}{note}")
                    };
                    let source = format!("{complete}{newline}{newline}{form}");
                    let result = segment(&source);
                    assert_eq!(result.segments.contains(&form), size <= 600);
                    assert_eq!(result.omitted_source_units, usize::from(size > 600));
                    assert!(result
                        .segments
                        .iter()
                        .all(|quote| source.contains(quote) && quote.chars().count() <= 600));
                }
            }
        }
    }

    #[test]
    fn wrapped_values_are_evaluated_as_whole_fields() {
        let first = format!(
            "Description: The supplier {} completed.",
            "keeps documentation ".repeat(18)
        );
        let second = format!("Instructions: {}", "Unfinished directions ".repeat(18));
        let third = format!(
            "Notes: The reviewer {} confirmed.",
            "verified details ".repeat(18)
        );
        // A wrapped complete sentence is prose even though its first line is
        // not complete. A wrapped fragment must not qualify on its first line.
        let prose = format!(
            "Description: The supplier\n{}\n{third}",
            "keeps documentation ".repeat(18) + "completed."
        );
        let old = super::super::analysis_quote_segments_v13(&prose);
        assert_eq!(old.omitted_source_units, 0);
        assert_eq!(segment(&prose).segments, old.segments);
        let form = format!("{first}\n  unfinished continuation\n{second}\n{third}");
        // A sentence followed by an unfinished continuation is still prose;
        // preserve its complete sentence, disclose the unusable tail.
        let old = super::super::analysis_quote_segments_v13(&form);
        let current = segment(&form);
        assert_eq!(current.segments, old.segments);
        assert_eq!(current.omitted_source_units, old.omitted_source_units);
    }

    #[test]
    fn multi_field_forms_remain_indivisible_at_the_limit() {
        let complete = format!("{}.", "a".repeat(599));
        let labels = "Amount: $1\nDescription: ";
        for size in [599, 600, 601] {
            let form = format!("{labels}{}", "x".repeat(size - labels.len()));
            let result = segment(&format!("{complete}\n\n{form}"));
            assert_eq!(result.segments.contains(&form), size <= 600);
            assert_eq!(result.omitted_source_units, usize::from(size > 600));
        }

        // A mixed form stays indivisible even when some values are sentences.
        // Scalar fields retain their connection to the sentence-valued fields.
        let first = format!(
            "Description: {} recorded.",
            "documented details ".repeat(20)
        );
        let second = format!(
            "Conditions: {} completed.",
            "required procedures ".repeat(20)
        );
        for separator in ["\n", "\r\n"] {
            let table = format!("Name: Example{separator}{first}{separator}{second}");
            let source = format!("{table}\n\nRetain the final complete sentence.");
            let result = segment(&source);
            assert_eq!(result.segments, vec!["Retain the final complete sentence."]);
            assert_eq!(result.omitted_source_units, 1);
        }
    }

    #[test]
    fn colon_prefixed_prose_keeps_its_exception_attached() {
        let rule = format!(
            "Summary: The supplier {} work.",
            "must retain scheduled records ".repeat(12)
        );
        let exception = format!("Unless {} applies.", "the documented exception ".repeat(8));
        for separator in [" ", "\n", "\n\n"] {
            let source =
                format!("{rule}{separator}{exception}\n\nRetain the final complete sentence.");
            let result = segment(&source);
            assert_eq!(result.segments, vec!["Retain the final complete sentence."]);
            assert_eq!(result.omitted_source_units, 1);
        }
    }

    #[test]
    fn a_later_form_label_does_not_hide_complete_prose() {
        let prose = format!("The parties {} work.", "recorded details ".repeat(20));
        let form = format!("Details: {}", "documented procedures ".repeat(20));
        let source = format!("{prose}\n{form}");
        let result = segment(&source);
        assert_eq!(result.segments, vec![prose]);
        assert_eq!(result.omitted_source_units, 1);
    }

    #[test]
    fn source_bytes_and_unicode_ranges_survive_layout_packing() {
        let first = format!("{}。", "記録".repeat(240));
        let second = "Service: Installation\nLocation: Upper floor\n  beside the eastern stairway";
        let third = format!("{}。", "確認".repeat(100));
        let source = format!(" \n{first}\n\n{second}\n\n{third}  ");
        let result = segment(&source);
        assert_eq!(result.omitted_source_units, 0);
        for piece in &result.segments {
            assert!(source.contains(piece));
            assert!(piece.chars().count() <= MAX_ANALYSIS_QUOTE_CHARACTERS);
        }
        assert!(result.segments.iter().any(|piece| piece.contains(second)));
    }
}
