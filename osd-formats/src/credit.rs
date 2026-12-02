//! What the two text formats without a field for a source share: the sentence that carries the
//! credit and the licence of a device's sources, and the words of an address.

use osd::{Device, Source};

/// One source as a sentence: who made it, where, under which licence, of which kind, and from
/// which provider when it names one.
fn source_text(s: &Source) -> String {
    let mut parts: Vec<String> = [&s.author, &s.attribution, &s.url].into_iter().flatten().filter(|p| !p.trim().is_empty()).cloned().collect();
    if let Some(l) = s.license.as_ref().filter(|l| !l.trim().is_empty()) {
        parts.push(l.clone());
    }
    let mut text = parts.join(", ");
    if !s.kind.is_empty() {
        text.push_str(&format!(" ({})", s.kind));
    }
    if let Some(p) = &s.provider {
        text.push_str(&format!(" from {p}"));
    }
    text
}

/// One line of the credit of a device, and the entry it credits: its list, its index there.
pub(crate) struct Credited<'a> {
    pub list: &'static str,
    pub index: usize,
    pub source: &'a Source,
    pub line: String,
}

/// The credit of a device, which every export writes: a line per entry of `sources`, as written,
/// then per entry of `midi_of_sources` whose line is not already written.
pub(crate) fn credited(d: &Device) -> Vec<Credited<'_>> {
    let mut out: Vec<Credited> = Vec::new();
    for (list, sources) in source_lists(d) {
        for (index, source) in sources.iter().enumerate() {
            let line = source_text(source);
            if list == "midi_of_sources" && out.iter().any(|c| c.line == line) {
                continue;
            }
            out.push(Credited { list, index, source, line });
        }
    }
    out
}

/// The lines of [`credited`] as one text.
pub(crate) fn device_credit(d: &Device) -> String {
    credited(d).into_iter().map(|c| c.line).collect::<Vec<_>>().join("; ")
}

/// Each field of an entry of either list of sources that `device_credit` does not carry: the list,
/// the index of the entry and the field.
pub(crate) fn uncarried_device_source_fields(d: &Device) -> Vec<(&'static str, usize, String)> {
    let mut out = Vec::new();
    for (list, sources) in source_lists(d) {
        for (n, s) in sources.iter().enumerate() {
            out.extend(uncarried_source_fields(s).into_iter().map(|field| (list, n, field)));
        }
    }
    out
}

/// The lists of sources of a device, each under its name, in the order they are credited.
fn source_lists(d: &Device) -> [(&'static str, &[Source]); 2] {
    [("sources", d.sources.as_deref().unwrap_or_default()), ("midi_of_sources", d.midi_of_sources.as_deref().unwrap_or_default())]
}

/// The keys of a source that no text carries: its id, firmware, commit, import date, notes and
/// the keys of its own.
fn uncarried_source_fields(s: &Source) -> Vec<String> {
    let mut out = Vec::new();
    for (name, present) in [("id", s.id.is_some()), ("firmware", s.firmware.is_some()), ("commit", s.commit.is_some()), ("imported_at", s.imported_at.is_some()), ("notes", s.notes.is_some())] {
        if present {
            out.push(name.to_string());
        }
    }
    out.extend(s.extra.keys().cloned());
    out
}

/// The words of an address: `/filter/cutoff` is `Filter Cutoff`, `/amp_env/attack` is
/// `Amp Env Attack`.
pub(crate) fn address_words(address: &str) -> String {
    address
        .split(['/', '_', '-', ' '])
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut cs = w.chars();
            cs.next().map(|f| f.to_uppercase().chain(cs).collect::<String>()).unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// A name as the segment of an address: lower case, its words joined by underscores.
pub(crate) fn name_segment(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars().flat_map(char::to_lowercase) {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.is_empty() && !out.ends_with('_') {
            out.push('_');
        }
    }
    out.trim_end_matches('_').to_string()
}
