// SPDX-License-Identifier: GPL-3.0-or-later
//! Store/MSIX package model and parser, ported from C# `AppxPackage` and `AppxPackageParser`
//! (card V10-R3-10).

use serde_json::Value;

/// One installed MSIX/Store package reported by `Get-AppxPackage`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppxPackage {
    /// Package name, for example `Microsoft.WindowsCalculator`.
    pub name: String,
    /// Full package name used as the exact removal target.
    pub package_full_name: String,
    /// Package version text.
    pub version: String,
    /// Publisher text with the `CN=` prefix removed by the query script.
    pub publisher: String,
    /// Install folder reported by Windows.
    pub install_location: String,
    /// Signature kind text (`Store`, `System`, `Developer`, `Enterprise`, `None`).
    pub signature_kind: String,
    /// True for framework packages.
    pub is_framework: bool,
    /// True for resource packages.
    pub is_resource_package: bool,
}

impl AppxPackage {
    /// True when Windows signs the package as a system component.
    #[must_use]
    pub fn is_system(&self) -> bool {
        self.signature_kind.eq_ignore_ascii_case("System")
    }

    /// True for Microsoft PC Manager itself, which this app never removes.
    #[must_use]
    pub fn is_microsoft_pc_manager(&self) -> bool {
        let needle = "microsoftpcmanager";
        self.name.to_ascii_lowercase().contains(needle)
            || self.package_full_name.to_ascii_lowercase().contains(needle)
    }

    /// True when this app may offer removal for the package.
    #[must_use]
    pub fn can_uninstall(&self) -> bool {
        !self.is_framework
            && !self.is_resource_package
            && !self.is_system()
            && !self.is_microsoft_pc_manager()
            && !self.package_full_name.trim().is_empty()
    }

    /// Subtitle: publisher, version, or both, joined with ` · `.
    #[must_use]
    pub fn subtitle(&self) -> String {
        let mut parts = Vec::new();
        if !self.publisher.trim().is_empty() {
            parts.push(self.publisher.clone());
        }
        if !self.version.trim().is_empty() {
            parts.push(format!("v{}", self.version));
        }
        if parts.is_empty() {
            "MSIX package".to_owned()
        } else {
            parts.join(" · ")
        }
    }
}

fn read_string(element: &Value, name: &str) -> String {
    match element.get(name) {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Number(number)) => number.to_string(),
        _ => String::new(),
    }
}

fn read_signature_kind(element: &Value) -> String {
    match element.get("SignatureKind") {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Number(number)) => match number.as_i64() {
            Some(1) => "Developer".to_owned(),
            Some(2) => "Enterprise".to_owned(),
            Some(3) => "Store".to_owned(),
            Some(4) => "System".to_owned(),
            _ => "None".to_owned(),
        },
        _ => String::new(),
    }
}

fn read_bool(element: &Value, name: &str) -> bool {
    matches!(element.get(name), Some(Value::Bool(true)))
}

/// Parses the compact JSON emitted by `Get-AppxPackage`; unreadable text gives an empty list.
#[must_use]
pub fn parse(json: Option<&str>) -> Vec<AppxPackage> {
    let Some(text) = json.map(str::trim).filter(|text| !text.is_empty()) else {
        return Vec::new();
    };
    let Ok(root) = serde_json::from_str::<Value>(text) else {
        return Vec::new();
    };
    let elements: Vec<&Value> = match &root {
        Value::Array(items) => items.iter().collect(),
        Value::Object(_) => vec![&root],
        _ => Vec::new(),
    };
    let mut packages = Vec::new();
    for element in elements {
        let full_name = read_string(element, "PackageFullName");
        let name = read_string(element, "Name");
        if full_name.trim().is_empty() && name.trim().is_empty() {
            continue;
        }
        let package = AppxPackage {
            name: if name.trim().is_empty() {
                full_name.clone()
            } else {
                name
            },
            package_full_name: full_name,
            version: read_string(element, "Version"),
            publisher: read_string(element, "Publisher"),
            install_location: read_string(element, "InstallLocation"),
            signature_kind: read_signature_kind(element),
            is_framework: read_bool(element, "IsFramework"),
            is_resource_package: read_bool(element, "IsResourcePackage"),
        };
        if package.can_uninstall() {
            packages.push(package);
        }
    }
    packages.sort_by(|left, right| {
        left.name
            .to_lowercase()
            .cmp(&right.name.to_lowercase())
            .then_with(|| left.name.cmp(&right.name))
    });
    packages
}
