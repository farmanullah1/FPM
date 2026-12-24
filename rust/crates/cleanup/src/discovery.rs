// SPDX-License-Identifier: GPL-3.0-or-later
//! Rule discovery: expands `data/cleanup/rules.json` templates against the file system
//! (card V10-R2-02). Mirrors `CleanupRuleCatalog.BuildRules`/`BuildNotes` in the C# oracle.

use crate::catalog::{Confidence, Discovery, Rule, RuleTemplate, RulesDocument};
use crate::environment::{CatalogRoots, FsProbe, join};

/// Builds the discovered rules and notes for one environment.
pub(crate) fn build_catalog<P: FsProbe + ?Sized>(
    document: &RulesDocument,
    roots: &CatalogRoots,
    probe: &P,
    debug_attached: bool,
) -> (Vec<Rule>, Vec<String>) {
    let mut rules = Vec::new();
    for template in &document.rules {
        match template.discovery {
            Discovery::Static | Discovery::RecycleBin => rules.push(static_rule(template, roots)),
            Discovery::ChromiumProfiles => {
                if let Some(rule) = chromium_rule(document, template, roots, probe) {
                    rules.push(rule);
                }
            }
            Discovery::FirefoxProfiles => {
                if let Some(rule) = firefox_rule(document, template, roots, probe) {
                    rules.push(rule);
                }
            }
            Discovery::ExistingRoots => {
                if let Some(rule) = existing_roots_rule(template, roots, probe) {
                    rules.push(rule);
                }
            }
            Discovery::AiAppCaches => {
                if let Some(rule) = ai_app_rule(document, template, roots, probe) {
                    rules.push(rule);
                }
            }
        }
    }
    (rules, build_notes(document, roots, probe, debug_attached))
}

fn static_rule(template: &RuleTemplate, roots: &CatalogRoots) -> Rule {
    let evidence = if template.evidence.is_empty() {
        String::new()
    } else {
        roots.resolve(&template.evidence)
    };
    emit(
        template,
        template
            .roots
            .iter()
            .map(|root| roots.resolve(root))
            .collect(),
        template.confidence.unwrap_or(Confidence::Verified),
        evidence,
    )
}

fn chromium_rule<P: FsProbe + ?Sized>(
    document: &RulesDocument,
    template: &RuleTemplate,
    roots: &CatalogRoots,
    probe: &P,
) -> Option<Rule> {
    let user_data = roots.resolve(template.roots.first()?);
    let profiles: Vec<String> = discover_child_folders(&user_data, probe, |child| {
        let folder = last_segment(child);
        let matches_folder = document
            .chromium_profile_folders
            .iter()
            .any(|name| eq_ignore_case(&folder, name));
        let matches_prefix = document
            .chromium_profile_prefixes
            .iter()
            .any(|prefix| folder.to_lowercase().starts_with(&prefix.to_lowercase()));
        (matches_folder || matches_prefix).then(|| child.to_owned())
    });
    if profiles.is_empty() {
        return None;
    }
    let mut found = Vec::new();
    for profile in &profiles {
        for cache_name in &document.chromium_cache_folders {
            let cache = join(profile, cache_name);
            if probe.directory_exists(&cache) {
                found.push(cache);
            }
        }
    }
    if found.is_empty() {
        return None;
    }
    let evidence = format!(
        "{} profile(s), {} cache folder(s)",
        profiles.len(),
        found.len()
    );
    Some(emit(
        template,
        dedupe_ci(found),
        Confidence::Verified,
        evidence,
    ))
}

fn firefox_rule<P: FsProbe + ?Sized>(
    document: &RulesDocument,
    template: &RuleTemplate,
    roots: &CatalogRoots,
    probe: &P,
) -> Option<Rule> {
    let profiles_parent = roots.resolve(template.roots.first()?);
    let cache_root = document.firefox_profile_cache_folder.as_str();
    let caches = discover_child_folders(&profiles_parent, probe, |profile| {
        let cache = join(profile, cache_root);
        cache_exists(probe, &cache).then_some(cache)
    });
    if caches.is_empty() {
        return None;
    }
    let evidence = format!("{} profile cache folder(s)", caches.len());
    Some(emit(template, caches, Confidence::Verified, evidence))
}

/// The C# `DiscoverChildFolders` filter already checks existence on the selected path.
fn cache_exists<P: FsProbe + ?Sized>(probe: &P, path: &str) -> bool {
    probe.directory_exists(path)
}

fn existing_roots_rule<P: FsProbe + ?Sized>(
    template: &RuleTemplate,
    roots: &CatalogRoots,
    probe: &P,
) -> Option<Rule> {
    let resolved: Vec<String> = template
        .roots
        .iter()
        .map(|root| roots.resolve(root))
        .collect();
    let existing = dedupe_ci(
        resolved
            .into_iter()
            .filter(|root| probe.directory_exists(root))
            .collect(),
    );
    if existing.is_empty() {
        return None;
    }
    let marker = template.marker.as_deref().unwrap_or_default();
    let verified = existing
        .iter()
        .any(|root| probe.directory_exists(&join(root, marker)));
    let confidence = if verified {
        Confidence::Verified
    } else {
        Confidence::Probable
    };
    let evidence = existing.first().cloned().unwrap_or_default();
    Some(emit(template, existing, confidence, evidence))
}

fn ai_app_rule<P: FsProbe + ?Sized>(
    document: &RulesDocument,
    template: &RuleTemplate,
    roots: &CatalogRoots,
    probe: &P,
) -> Option<Rule> {
    let resolved: Vec<String> = template
        .roots
        .iter()
        .map(|root| roots.resolve(root))
        .collect();
    let existing = dedupe_ci(
        resolved
            .into_iter()
            .filter(|root| probe.directory_exists(root))
            .collect(),
    );
    if existing.is_empty() {
        return None;
    }
    let mut caches = Vec::new();
    for root in &existing {
        for junk in &document.ai_junk_folders {
            let candidate = join(root, junk);
            if probe.directory_exists(&candidate) {
                caches.push(candidate);
            }
        }
    }
    if caches.is_empty() {
        return None;
    }
    let verified = existing.iter().any(|root| {
        document
            .ai_profile_markers
            .iter()
            .any(|marker| probe.file_exists(&join(root, marker)))
    });
    let first = existing.first().cloned().unwrap_or_default();
    let (confidence, evidence) = if verified {
        (Confidence::Verified, format!("profile marker in {first}"))
    } else {
        (
            Confidence::Probable,
            format!("known application data folder {first}"),
        )
    };
    Some(emit(template, dedupe_ci(caches), confidence, evidence))
}

fn build_notes<P: FsProbe + ?Sized>(
    document: &RulesDocument,
    roots: &CatalogRoots,
    probe: &P,
    debug_attached: bool,
) -> Vec<String> {
    let mut notes = Vec::new();
    let existing: Vec<String> = document
        .omnirush_roots
        .iter()
        .map(|root| roots.resolve(root))
        .filter(|root| probe.directory_exists(root))
        .collect();
    if !existing.is_empty() {
        let has_known_cache = existing.iter().any(|root| {
            document
                .ai_junk_folders
                .iter()
                .any(|junk| probe.directory_exists(&join(root, junk)))
        });
        if !has_known_cache {
            notes.push(document.omnirush_note.clone());
        }
    }
    if debug_attached {
        notes.push(document.debug_note.clone());
    }
    notes
}

fn emit(
    template: &RuleTemplate,
    roots: Vec<String>,
    confidence: Confidence,
    evidence: String,
) -> Rule {
    Rule {
        id: template.id.clone(),
        category: template.category.clone(),
        application: template.application.clone(),
        name: template.name.clone(),
        description: template.description.clone(),
        safety_note: template.safety_note.clone(),
        rebuild_impact: template.rebuild_impact.clone(),
        tier: template.tier,
        confidence,
        evidence,
        action: template.action,
        roots,
        extensions: template.extensions.clone(),
        minimum_age_minutes: template.minimum_age_minutes,
        requires_elevation: template.requires_elevation,
        requires_app_closed: template.requires_app_closed,
        process_name: template.process_name.clone(),
    }
}

/// Lists child folders of `parent` where `select` returns `Some(path)` and the path exists.
fn discover_child_folders<P, F>(parent: &str, probe: &P, select: F) -> Vec<String>
where
    P: FsProbe + ?Sized,
    F: Fn(&str) -> Option<String>,
{
    if !probe.directory_exists(parent) {
        return Vec::new();
    }
    probe
        .directories(parent)
        .iter()
        .filter_map(|child| select(child))
        .filter(|path| probe.directory_exists(path))
        .collect()
}

/// Every distinct entry, compared case-insensitively, in first-seen order.
fn dedupe_ci(values: Vec<String>) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::with_capacity(values.len());
    for value in values {
        if seen.insert(value.to_lowercase()) {
            out.push(value);
        }
    }
    out
}

fn last_segment(path: &str) -> String {
    path.rsplit(['\\', '/'])
        .next()
        .unwrap_or_default()
        .to_owned()
}

fn eq_ignore_case(left: &str, right: &str) -> bool {
    left.to_lowercase() == right.to_lowercase()
}

#[cfg(test)]
mod tests;
