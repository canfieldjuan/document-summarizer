//! Printed fields in the inactive V2 catalog. Consume complete physical rows
//! before prose segmentation. All offsets continue to refer to the source.
use super::super::{coherent, eligibility};
use super::{
    analysis_sentence_boundary, label_value, list_group, qualification, question, trimmed_unit,
    unfinished_condition, Unit,
};
use chrono::NaiveDate;
use std::collections::HashSet;
use unicode_segmentation::UnicodeSegmentation;

/// Use the same row and sentence boundaries within and across retained ranges.
pub(in crate::pipeline::summary) fn continues_field(text: &str, document_end: bool) -> bool {
    let Some(line) = text.trim_start().lines().next() else {
        return false;
    };
    let row = line.trim_end();
    // A dash or asterisk can be a footnote, unlike an explicit bullet.
    if super::after_marker(row).is_some()
        || matches!(
            super::lists::item(row),
            Some((
                super::lists::Marker::Ordinal { .. } | super::lists::Marker::Bullet('•'),
                _
            ))
        )
    {
        return false;
    }
    if !row.starts_with(char::is_uppercase) || field_modifier(row) {
        return true;
    }
    !(label_value(row).is_some()
        || field(row)
        || independent_label(row)
        || super::blank_form_line(row)
        || independent_sentence(text, document_end))
}

// The first complete sentence may span several physical lines. Never
// borrow a subject or verb from another sentence or paragraph.
fn independent_sentence(text: &str, document_end: bool) -> bool {
    let text = text.trim_start();
    for (start, part) in text.split_sentence_bound_indices() {
        if part.trim().is_empty() {
            return false;
        }
        let end = start + part.len();
        if !sentence_boundary(text, 0, end, text.len(), document_end) {
            continue;
        }
        return main_clause(&text[..end]);
    }
    false
}

fn main_clause(text: &str) -> bool {
    let mut subject = false;
    let mut words = text.unicode_words().map(str::to_ascii_lowercase).peekable();
    // “That work is excluded” has a subject after the determiner.
    // “That is subject to change” still qualifies the preceding field.
    words.next_if(|word| word == "that");
    while let Some(word) = words.next() {
        // A verb inside a subordinate clause cannot establish a main
        // clause, as in “Due when the work is complete.”
        if matches!(
            word.as_str(),
            "that"
                | "which"
                | "who"
                | "when"
                | "while"
                | "if"
                | "unless"
                | "until"
                | "where"
                | "once"
                | "because"
                | "before"
                | "after"
                | "as"
        ) {
            return false;
        }
        if coherent::finite_predicate(&word)
            || matches!(
                word.as_str(),
                "agree" | "agrees" | "pays" | "ships" | "accepts" | "delivers" | "owes"
            )
        {
            return subject && words.next().is_some();
        }
        subject |= word.chars().any(char::is_alphabetic) && coherent::is_context_word(&word);
    }
    false
}

// Only complete an otherwise ambiguous abbreviation at the physical end.
// A legal suffix alone is not a sentence and cannot supply its own subject.
pub(super) fn sentence_boundary(
    source: &str,
    start: usize,
    end: usize,
    limit: usize,
    document_end: bool,
) -> bool {
    if analysis_sentence_boundary(source, start, end, limit, false) {
        return true;
    }
    if !document_end || end != source.len() {
        return false;
    }
    let text = &source[start..end];
    let mut words = text.split_whitespace().rev();
    let suffix = words
        .next()
        .and_then(|s| s.strip_suffix('.'))
        .unwrap_or_default();
    company_suffix(suffix)
        && words
            .next()
            .is_some_and(|w| w.starts_with(char::is_uppercase))
        && main_clause(text)
}

// Neither a terminal period after a field nor a blank line before
// one makes a condition independent of the field it qualifies.
fn field_modifier(row: &str) -> bool {
    qualification(&row.replace('-', " "))
        || label_value(row).is_none()
            && matches!(
                row.split_whitespace()
                    .next_back()
                    .unwrap_or_default()
                    .to_ascii_lowercase()
                    .as_str(),
                "extra"
                    | "excluded"
                    | "included"
                    | "additional"
                    | "only"
                    | "estimated"
                    | "required"
            )
        || matches!(
            first_word(row).as_str(),
            "if" | "when"
                | "where"
                | "and"
                | "or"
                | "but"
                | "until"
                | "including"
                | "excluding"
                | "on"
                | "upon"
                | "through"
                | "without"
                | "after"
                | "before"
                | "plus"
                | "for"
                | "not"
                | "less"
                | "as"
                | "per"
        )
}

fn first_word(text: &str) -> String {
    text.split_whitespace()
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase()
}

// A title, a printed label/value column gap or a labelled amount can
// separate two fields even when the value cannot be quoted on its own.
fn independent_label(row: &str) -> bool {
    complete_label(row) || independent_value(row)
}

// Recognizing a column boundary is not permission to quote an unsupported value.
pub(super) fn independent_value(row: &str) -> bool {
    calendar(row)
        || !unfinished_condition(row)
            && !super::lists::governs(row)
            && !field_modifier(row)
            && pairs(row).any(|(label, value)| {
                let gap = &row[label.len()..row.len() - value.len()];
                (gap.contains('\t') || gap.chars().count() > 1)
                    && value.starts_with(char::is_uppercase)
                    || value
                        .split_once(char::is_whitespace)
                        .is_some_and(|(number, _)| amount(number))
            })
}

// Reuse the contract number parser. It normally accepts trailing prose
// punctuation. Here a dangling separator could still introduce a condition.
fn amount(value: &str) -> bool {
    let words: Vec<_> = value.split_whitespace().collect();
    let price = match words.as_slice() {
        [price @ .., per, unit]
            if per.eq_ignore_ascii_case("per") && time_unit(&unit.to_ascii_lowercase()) =>
        {
            price
        }
        other => other,
    };
    let (number, suffix) = match price {
        [digits, "%"] => return scalar(digits),
        [single] if single.ends_with('%') => return scalar(&single[..single.len() - 1]),
        [number @ .., code] => match currency(code) {
            Some(unit) => (number, Some(unit)),
            None => (price, None),
        },
        [] => return false,
    };
    let (marker, digits) = match number {
        [single] => {
            let at = single
                .find(|c: char| c.is_ascii_digit())
                .unwrap_or(single.len());
            single.split_at(at)
        }
        [symbol, digits] => (*symbol, *digits),
        _ => return false,
    };
    if marker.is_empty() {
        return suffix.is_some() && scalar(digits);
    }
    currency(marker).is_some_and(|code| suffix.is_none_or(|s| s == code)) && scalar(digits)
}

#[derive(PartialEq, Eq)]
enum Currency {
    Usd,
    Eur,
    Gbp,
}

fn currency(token: &str) -> Option<Currency> {
    match token {
        "$" | "USD" => Some(Currency::Usd),
        "€" | "EUR" => Some(Currency::Eur),
        "£" | "GBP" => Some(Currency::Gbp),
        _ => None,
    }
}

fn scalar(value: &str) -> bool {
    coherent::contract_number::<true>(value).is_some()
}

fn time_unit(word: &str) -> bool {
    matches!(word, "hour" | "day" | "week" | "month" | "year")
}

fn date(value: &str) -> bool {
    let value = value.trim_end_matches('_').trim_end();
    if let Some((from, range)) = value.split_once(char::is_whitespace) {
        if from.eq_ignore_ascii_case("from") {
            let lower = range.to_ascii_lowercase();
            for link in [" until ", " through ", " to "] {
                if let Some(at) = lower.find(link) {
                    let start = range[..at].trim();
                    let end = range[at + link.len()..].trim();
                    return (calendar(start)
                        || start.ends_with(" Date") && eligibility::field_title(start))
                        && calendar(end);
                }
            }
        }
    }
    let value = value
        .split_once(char::is_whitespace)
        .filter(|(prep, _)| {
            matches!(
                prep.to_ascii_lowercase().as_str(),
                "through" | "until" | "from" | "on" | "starting" | "ending"
            )
        })
        .map_or(value, |(_, rest)| rest.trim_start());
    calendar(value)
}

fn calendar(value: &str) -> bool {
    // Normalize a validated ordinal day for chrono only. The quote keeps the original bytes.
    let words: Vec<_> = value.split_whitespace().collect();
    if let [first, second, year] = words.as_slice() {
        let (day, month) = if first.starts_with(|c: char| c.is_ascii_digit()) {
            (*first, *second)
        } else {
            (second.strip_suffix(',').unwrap_or(second), *first)
        };
        if day.ends_with(char::is_alphabetic) {
            return coherent::contract_day_value(&day.to_ascii_lowercase()).is_some_and(|d| {
                NaiveDate::parse_from_str(&format!("{month} {d} {year}"), "%B %e %Y").is_ok()
            });
        }
    }
    [
        "%B %e, %Y",
        "%b %e, %Y",
        "%B %e %Y",
        "%e %B %Y",
        "%Y-%m-%d",
        "%m/%d/%Y",
    ]
    .iter()
    .any(|format| NaiveDate::parse_from_str(value, format).is_ok())
}

// Once a count is parsed, a conflicting numeral cannot be rescued by
// treating the beginning of the count as part of a longer label.
fn interval(value: &str) -> Option<bool> {
    let words: Vec<_> = value
        .split_whitespace()
        .map(str::to_ascii_lowercase)
        .collect();
    let (last, count) = words.split_last()?;
    match last.as_str() {
        "daily" | "weekly" | "biweekly" | "monthly" | "quarterly" | "annually" => {
            count.is_empty().then_some(true)
        }
        unit if time_unit(unit.strip_suffix('s').unwrap_or(unit)) => {
            let count = match count {
                [rest @ .., unit] if matches!(unit.as_str(), "business" | "calendar") => rest,
                other => other,
            };
            let (number, used) = coherent::contract_duration_count_prefix(count)?;
            Some(
                !value.contains([',', ';'])
                    && match &count[used..] {
                        [] => true,
                        [digits] => digits
                            .strip_prefix('(')
                            .and_then(|v| v.strip_suffix(')'))
                            .is_some_and(|v| v == number && v.bytes().all(|c| c.is_ascii_digit())),
                        _ => false,
                    },
            )
        }
        _ => matches!(count, [term] if term == "net").then(|| last.parse::<u32>().is_ok()),
    }
}

fn company_suffix(last: &str) -> bool {
    matches!(
        last.to_ascii_lowercase().as_str(),
        "llc" | "llp" | "ltd" | "inc" | "corp" | "plc" | "gmbh"
    )
}

// Require an actual party boundary and a name. Title case by itself is
// ambiguous with a section heading. A quoted role is part of the source.
fn party(label: &str, name: &str, alias: bool) -> bool {
    let label = label.to_ascii_lowercase();
    let role = label
        .strip_suffix(" name")
        .unwrap_or(&label)
        .split_whitespace()
        .next_back()
        .unwrap_or_default();
    let role_label = matches!(
        role,
        "buyer"
            | "seller"
            | "owner"
            | "client"
            | "customer"
            | "vendor"
            | "supplier"
            | "provider"
            | "contractor"
            | "subcontractor"
            | "guarantor"
            | "tenant"
            | "landlord"
            | "lessee"
            | "lessor"
            | "borrower"
            | "lender"
            | "employer"
            | "employee"
            | "party"
            | "purchaser"
            | "recipient"
            | "consultant"
            | "architect"
            | "insurer"
            | "licensee"
            | "licensor"
    );
    let named = label.starts_with("name of ") || label.ends_with(" name");
    if !role_label && !named {
        return false;
    }
    let words: Vec<_> = name.split_whitespace().collect();
    let Some((last, before)) = words.split_last() else {
        return false;
    };
    let company = company_suffix(last)
        || named
            && matches!(
                last.to_ascii_lowercase().as_str(),
                "company" | "limited" | "corporation"
            );
    // A role or legal suffix cannot close a dangling conjunction or condition.
    !joining_word(&first_word(name))
        && !open_ending(last)
        && !unfinished_condition(name)
        && (alias || (!before.is_empty() && (company || named && role_label)))
        && words.iter().all(|word| {
            matches!(*word, "&" | "and")
                || word.starts_with(char::is_uppercase)
                    && word
                        .chars()
                        .all(|c| c.is_alphabetic() || matches!(c, '-' | '\'' | '’' | '.' | ','))
        })
}

fn complete_label(label: &str) -> bool {
    // A heading can end in a joiner. A field cannot end mid-phrase.
    let last = label.split_whitespace().next_back().unwrap_or_default();
    currency(last).is_none()
        && eligibility::field_title(label)
        && !open_ending(last)
        && !unfinished_condition(label)
}

fn open_ending(last: &str) -> bool {
    let lower = last.to_ascii_lowercase();
    joining_word(&lower) || matches!(lower.as_str(), "the" | "a" | "an" | "each" | "every")
}

fn joining_word(lower: &str) -> bool {
    matches!(
        lower,
        "&" | "of"
            | "in"
            | "and"
            | "for"
            | "to"
            | "on"
            | "or"
            | "at"
            | "by"
            | "with"
            | "if"
            | "against"
    )
}

// A field can define a quoted reference after its value. Validate the
// definition once. The returned slice is for parsing only, never for copying.
fn definition(value: &str) -> Option<(&str, bool)> {
    match value.rsplit_once(" (") {
        Some((name, suffix)) if suffix.starts_with(['"', '“']) => {
            let alias = suffix.strip_suffix(')').unwrap_or_default();
            let alias = alias
                .strip_prefix('"')
                .and_then(|v| v.strip_suffix('"'))
                .or_else(|| alias.strip_prefix('“').and_then(|v| v.strip_suffix('”')))?;
            if !eligibility::heading_title(alias, 1) {
                return None;
            }
            Some((name.trim_end(), true))
        }
        _ => Some((value, false)),
    }
}

fn field(row: &str) -> bool {
    if field_modifier(row) {
        return false;
    }
    // Try complete suffixes at word boundaries. The existing title grammar
    // bounds the label, including the lowercase joiners in “Name of the …”.
    let row = row.strip_suffix('.').unwrap_or(row);
    let Some((row, alias)) = definition(row) else {
        return false;
    };
    for (label, value) in pairs(row) {
        if amount(value) || date(value) || party(label, value, alias) {
            return true;
        }
        if let Some(valid) = interval(value) {
            return valid;
        }
    }
    false
}

fn pairs(row: &str) -> impl Iterator<Item = (&str, &str)> {
    row.match_indices(char::is_whitespace)
        .filter(|(i, _)| !row[..*i].ends_with(char::is_whitespace))
        .take(eligibility::MAX_TITLE_WORDS)
        .filter_map(|(i, _)| {
            let label = &row[..i];
            let value = row[i..].trim_start();
            complete_label(label).then_some((label, value))
        })
}

/// Leave everything between fields with the existing form and prose owners.
/// Never promote the first line of an interrupted sentence to a separate row.
pub(super) fn split(
    source: &str,
    group: Unit,
    after_question: bool,
    document_end: bool,
    parts: &mut Vec<Unit>,
    starts: &mut HashSet<usize>,
) {
    let mut start = group.start;
    let mut offset = start;
    // A paragraph boundary can split an unanswered question from its answer.
    let mut can_start = !parts
        .last()
        .is_some_and(|prev| question(&source[prev.start..prev.end]));
    let mut after_field = false;
    for line in source[start..group.end].split_inclusive('\n') {
        let end = offset + line.len();
        let unit = trimmed_unit(source, offset, end, true);
        offset = end;
        if unit.start >= unit.end {
            continue;
        }
        let row = &source[unit.start..unit.end];
        if can_start && field(row) && !continues_field(&source[end..], document_end) {
            let before = trimmed_unit(source, start, unit.start, true);
            if before.start < before.end {
                list_group(source, before, after_question, false, parts);
            }
            start = end;
            starts.insert(unit.start);
            parts.push(unit);
            after_field = true;
        } else {
            can_start = !question(row)
                && (analysis_sentence_boundary(row, 0, row.len(), row.len(), false)
                    || super::blank_form_line(row)
                    || (after_field && independent_label(row)
                        || complete_label(row) && super::section_start(&source[unit.start..]))
                        && !field_modifier(row)
                        && !super::lists::governs(row)
                    || label_value(row).is_some_and(|v| !unfinished_condition(v.trim_end())));
            after_field = false;
        }
    }
    let tail = trimmed_unit(source, start, group.end, true);
    if tail.start < tail.end {
        list_group(source, tail, after_question, document_end, parts);
    }
}
