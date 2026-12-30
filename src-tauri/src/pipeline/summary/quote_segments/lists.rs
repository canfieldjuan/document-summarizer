//! Ordered item boundaries for the offline General catalog. Only the marker
//! path can outlive a retained range, never a quote or an offset.
use super::super::{coherent::whole_clauses::article_ordinal, eligibility, MAX_CLAIM_CHARACTERS};
use super::{after_marker, lone_label, ordinal_marker, Unit};

pub(super) enum Marker {
    Bullet(char),
    Ordinal { delimiter: char, number: String },
}

pub(super) fn item(text: &str) -> Option<(Marker, &str)> {
    let (token, rest) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
    if matches!(token, "-" | "–" | "—" | "•" | "*") {
        return Some((Marker::Bullet(token.chars().next()?), rest.trim_start()));
    }
    let (body, _, marker) = ordinal_marker(text, None)?;
    // A parenthesized area code may start a wrapped phone value.
    let row = text.lines().next().unwrap_or_default().trim_end();
    (!eligibility::contact_value(row)).then_some((marker?, body))
}

impl Marker {
    fn starts_level(&self) -> bool {
        match self {
            Self::Bullet(_) => true,
            Self::Ordinal { number, .. } => {
                matches!(number.rsplit('.').next(), Some("1" | "a" | "A" | "i" | "I"))
            }
        }
    }

    // None means a different style. Within a style, gaps continue the
    // sequence but an equal or earlier ordinal ends it.
    fn later(&self, prior: &Self, opens_child: bool) -> Option<bool> {
        let (a, b) = match (prior, self) {
            (Self::Bullet(a), Self::Bullet(b)) => return (a == b).then_some(true),
            (
                Self::Ordinal {
                    delimiter: old,
                    number: a,
                },
                Self::Ordinal {
                    delimiter: new,
                    number: b,
                },
            ) if old == new => (a.as_str(), b.as_str()),
            _ => return None,
        };
        if a.starts_with(|c: char| c.is_ascii_digit()) {
            let (parent, last) = a.rsplit_once('.').unwrap_or(("", a));
            let (other, next) = b.rsplit_once('.').unwrap_or(("", b));
            let old = last.parse::<u64>().ok()?;
            let new = next.parse::<u64>().ok()?;
            return (parent == other).then_some(new > old);
        }
        if !b.as_bytes()[0].is_ascii_alphabetic()
            || a.as_bytes()[0].is_ascii_uppercase() != b.as_bytes()[0].is_ascii_uppercase()
        {
            return None;
        }
        // (i) can start a Roman child of (a), or follow (h) as a letter.
        if let ([x], [y]) = (a.as_bytes(), b.as_bytes()) {
            if opens_child
                && b.eq_ignore_ascii_case("i")
                && article_ordinal(&a.to_ascii_uppercase()).is_none()
            {
                return None;
            }
            return Some(y > x);
        }
        let old = article_ordinal(&a.to_ascii_uppercase())?;
        let new = article_ordinal(&b.to_ascii_uppercase())?;
        Some(new > old)
    }
}

enum Introduction {
    Governing,
    Neutral,
    Other,
}

fn introduction(text: &str) -> Introduction {
    let text = text.trim_end_matches([':', '-', '–', '—']).trim_end();
    let lower = text.to_lowercase();
    let words: Vec<_> = lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect();
    if lower.contains("n't")
        || lower.contains("n’t")
        || words.iter().any(|word| {
            matches!(
                *word,
                "no" | "not"
                    | "never"
                    | "cannot"
                    | "except"
                    | "excluding"
                    | "exclude"
                    | "excludes"
                    | "excluded"
                    | "exclusion"
                    | "exclusions"
                    | "restriction"
                    | "restrictions"
                    | "prohibited"
                    | "limitations"
                    | "unless"
                    | "if"
                    | "provided"
                    | "conditional"
                    | "without"
                    | "only"
            )
        })
        || words.windows(2).any(|w| w == ["subject", "to"])
    {
        return Introduction::Governing;
    }
    if matches!(
        words.as_slice(),
        [.., "agree" | "agrees", "as", "follows"]
            | [.., "agree" | "agrees", "to", "the", "following"]
            | [.., "agree" | "agrees", "to", "the", "following", "terms"]
            | [.., "the", "following", "terms", "apply"]
            | [
                ..,
                "the",
                "following",
                "terms",
                "and",
                "conditions",
                "apply"
            ]
            | ["terms"]
            | ["terms", "and", "conditions"]
            | ["general" | "payment", "terms"]
    ) {
        Introduction::Neutral
    } else {
        Introduction::Other
    }
}

#[derive(Default)]
pub(super) struct Sequence {
    enclosing: Option<Marker>,
    levels: Vec<Marker>,
    opens_child: bool,
}

impl Sequence {
    // The introducer's own level is outside this run. A return to any
    // inner level closes its descendants, even after an unfinished item.
    fn advance(&mut self, marker: Marker) -> bool {
        let later = |last: &Marker| marker.later(last, self.opens_child);
        if self.enclosing.as_ref().and_then(later).is_some() {
            return false;
        }
        if let Some((depth, advances)) = self
            .levels
            .iter()
            .enumerate()
            .find_map(|(i, last)| later(last).map(|advances| (i, advances)))
        {
            if !advances {
                return false;
            }
            self.levels.truncate(depth);
        } else if !self.opens_child
            || (self.enclosing.is_some() || !self.levels.is_empty()) && !marker.starts_level()
        {
            return false;
        }
        self.levels.push(marker);
        true
    }

    pub(super) fn resume(&mut self, opening: &str, unfinished: bool) -> bool {
        match item(opening) {
            Some((marker, _)) => self.advance(marker),
            None => unfinished && after_marker(opening).is_none(),
        }
    }
}

#[derive(Default)]
pub(super) struct Run {
    pub consumed: usize,
    pub finished: bool,
    pub carry: Option<Sequence>,
}

// Commit intervening prose only once the next item proves continuity.
// A heading or unrelated ordinal ends the scan even if a later number fits.
pub(super) fn bind(source: &str, first: &mut Unit, rest: &[Unit], prior: Option<Sequence>) -> Run {
    let text = |u: &Unit| &source[u.start..u.end];
    let intro = text(first);
    let opening = item(intro);
    let mut needs_body = opening.as_ref().is_some_and(|(_, body)| body.is_empty());
    let mut governing_heading = false;
    let mut sequence = if let Some(sequence) = prior {
        sequence
    } else {
        if first.complete || needs_body {
            return Run::default();
        }
        match introduction(intro) {
            Introduction::Governing => {
                // Only a heading can stand alone across a break without
                // a colon or items. A condition in a form is not a heading.
                governing_heading =
                    eligibility::heading_title(intro, 1) || intro.chars().all(char::is_alphabetic);
            }
            Introduction::Neutral => {
                return Run {
                    finished: true,
                    ..Run::default()
                }
            }
            Introduction::Other if lone_label(intro) || eligibility::heading_title(intro, 1) => {
                return Run::default();
            }
            Introduction::Other => {}
        }
        Sequence {
            enclosing: opening.map(|(marker, _)| marker),
            ..Sequence::default()
        }
    };
    sequence.opens_child = !first.complete && !needs_body;
    let mut consumed = 0;
    for (index, part) in rest.iter().enumerate() {
        let row = text(part);
        if let Some((marker, body)) = item(row) {
            if !sequence.advance(marker) {
                break;
            }
            needs_body = body.is_empty();
        } else if after_marker(row).is_some() {
            break;
        } else if needs_body {
            needs_body = false;
        } else if sequence.levels.is_empty() {
            break;
        } else {
            continue;
        }
        consumed = index + 1;
        sequence.opens_child = !part.complete && !needs_body;
    }
    let last = rest[..consumed].last().unwrap_or(first);
    let end = last.end;
    let finished = last.complete;
    let open = !sequence.levels.is_empty() || governing_heading || intro.ends_with(':');
    first.complete = finished && source[first.start..end].chars().count() <= MAX_CLAIM_CHARACTERS;
    first.end = end;
    Run {
        consumed,
        finished,
        carry: open.then_some(sequence),
    }
}

#[test]
fn a_marker_on_its_own_is_a_prefix_for_the_heading_parser() {
    let source = "1.\n\nDelivery Terms. Service begins tomorrow.";
    let mut parts = super::groups(source, MAX_CLAIM_CHARACTERS)
        .into_iter()
        .flat_map(|group| super::list_prose(source, group, false));
    let mut marker = parts.next().unwrap();
    assert_eq!(&source[marker.start..marker.end], "1.");
    assert!(!marker.complete);
    let rest = parts.collect::<Vec<_>>();
    let run = bind(source, &mut marker, &rest, None);
    assert_eq!(run.consumed, 0);
    assert_eq!(marker.end, "1.".len());
}

#[test]
fn a_phone_area_code_is_not_a_list_ordinal() {
    assert!(item("(555) 555-0100").is_none());
    assert!(item("(555) Payment is due.").is_some());
}
