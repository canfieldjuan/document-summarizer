//! Printed fields in the inactive V2 catalog. Consume complete physical rows
//! before prose segmentation. All offsets continue to refer to the source.
use super::super::{coherent, eligibility};
use super::{
    analysis_sentence_boundary, label_value, list_group, qualification, question, trimmed_unit,
    unfinished_condition, Unit,
};
use chrono::NaiveDate;
use std::collections::HashSet;

/// A line break alone cannot detach a continuation from its value.
pub(in crate::pipeline::summary) fn continues_field(text: &str) -> bool {
    let text = text.trim_start().lines().next().unwrap_or_default();
    let text = text.trim_start_matches(|c: char| c.is_whitespace() || matches!(c, '(' | '['));
    text.starts_with(char::is_lowercase)
        || qualification(text)
        || matches!(
            text.split_whitespace()
                .next()
                .unwrap_or_default()
                .to_ascii_lowercase()
                .as_str(),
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
        )
}

// Reuse the contract number parser. It normally accepts trailing prose
// punctuation. Here a dangling separator could still introduce a condition.
fn amount(value: &str) -> bool {
    let Some(raw) = value
        .strip_prefix(['$', '€', '£'])
        .or_else(|| value.strip_prefix("USD"))
    else {
        return false;
    };
    raw.ends_with(|c: char| c.is_ascii_digit())
        && coherent::canonical_contract_number(raw).is_some()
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

fn interval(value: &str) -> bool {
    let words: Vec<_> = value
        .split_whitespace()
        .map(str::to_ascii_lowercase)
        .collect();
    let Some((last, count)) = words.split_last() else {
        return false;
    };
    match last.as_str() {
        "daily" | "weekly" | "biweekly" | "monthly" | "quarterly" | "annually" => count.is_empty(),
        "hour" | "hours" | "day" | "days" | "week" | "weeks" | "month" | "months" | "year"
        | "years" => {
            let count = match count {
                [rest @ .., unit] if matches!(unit.as_str(), "business" | "calendar") => rest,
                other => other,
            };
            coherent::contract_duration_count_prefix(count)
                .is_some_and(|(_, used)| used == count.len())
                && !value.contains([',', ';'])
        }
        _ => matches!(count, [term] if term == "net") && last.parse::<u32>().is_ok(),
    }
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
    let company = matches!(
        last.to_ascii_lowercase().as_str(),
        "llc"
            | "llp"
            | "ltd"
            | "inc"
            | "corp"
            | "corporation"
            | "plc"
            | "gmbh"
            | "limited"
            | "company"
    );
    // A role or legal suffix cannot close a dangling conjunction or condition.
    name.starts_with(char::is_uppercase)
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
    eligibility::field_title(label) && !open_ending(last)
}

fn open_ending(last: &str) -> bool {
    matches!(
        last.to_ascii_lowercase().as_str(),
        "&" | "of"
            | "in"
            | "and"
            | "the"
            | "for"
            | "to"
            | "on"
            | "a"
            | "an"
            | "each"
            | "every"
            | "or"
            | "at"
            | "by"
            | "with"
            | "if"
    )
}

// A field can define a quoted reference after its value. Validate the
// definition once. The returned slice is for parsing only, never for copying.
fn definition(value: &str) -> Option<(&str, bool)> {
    match value.rsplit_once(" (") {
        Some((name, suffix)) => {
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
        None => Some((value, false)),
    }
}

fn field(row: &str) -> bool {
    // Try complete suffixes at word boundaries. The existing title grammar
    // bounds the label, including the lowercase joiners in “Name of the …”.
    let row = row.strip_suffix('.').unwrap_or(row);
    let Some((row, alias)) = definition(row) else {
        return false;
    };
    row.match_indices(char::is_whitespace)
        .filter(|(i, _)| !row[..*i].ends_with(char::is_whitespace))
        .take(eligibility::MAX_TITLE_WORDS)
        .any(|(i, _)| {
            let label = &row[..i];
            let value = row[i..].trim_start();
            complete_label(label)
                && (amount(value) || date(value) || interval(value) || party(label, value, alias))
        })
}

/// Leave everything between fields with the existing form and prose owners.
/// Never promote the first line of an interrupted sentence to a separate row.
pub(super) fn split(
    source: &str,
    group: Unit,
    after_question: bool,
    parts: &mut Vec<Unit>,
    starts: &mut HashSet<usize>,
) {
    let mut start = group.start;
    let mut offset = start;
    // A paragraph boundary can split an unanswered question from its answer.
    let mut can_start = !parts
        .last()
        .is_some_and(|prev| question(&source[prev.start..prev.end]));
    for line in source[start..group.end].split_inclusive('\n') {
        let end = offset + line.len();
        let unit = trimmed_unit(source, offset, end, true);
        offset = end;
        if unit.start >= unit.end {
            continue;
        }
        let row = &source[unit.start..unit.end];
        if can_start && field(row) && !continues_field(&source[end..]) {
            let before = trimmed_unit(source, start, unit.start, true);
            if before.start < before.end {
                list_group(source, before, after_question, parts);
            }
            start = end;
            starts.insert(unit.start);
            parts.push(unit);
        } else {
            can_start = !question(row)
                && (analysis_sentence_boundary(row, 0, row.len(), row.len(), false)
                    || super::blank_form_line(row)
                    || label_value(row).is_some_and(|v| !unfinished_condition(v.trim_end())));
        }
    }
    let tail = trimmed_unit(source, start, group.end, true);
    if tail.start < tail.end {
        list_group(source, tail, after_question, parts);
    }
}
