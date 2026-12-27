// SPDX-License-Identifier: GPL-3.0-or-later
//! Windows Sandbox policy and `.wsb` configuration builder (card V10-R3-08), ported from C#
//! `SandboxPolicy` and `AgentCatalog.BuildSandboxConfiguration`.

/// Pure Windows-edition and optional-feature decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SandboxAvailabilityState {
    /// Feature detected and edition supported.
    Available,
    /// Windows Home/Core editions.
    HomeEdition,
    /// Supported edition but optional feature off.
    FeatureOff,
    /// Edition could not be read.
    Unknown,
}

impl SandboxAvailabilityState {
    /// C# enum name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Available => "Available",
            Self::HomeEdition => "HomeEdition",
            Self::FeatureOff => "FeatureOff",
            Self::Unknown => "Unknown",
        }
    }
}

/// Measured edition and feature decision with guidance shown on the card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SandboxAvailability {
    /// Decision state.
    pub state: SandboxAvailabilityState,
    /// Windows edition label.
    pub edition: String,
    /// True when the sandbox executable was found.
    pub feature_detected: bool,
    /// Reason shown on the card.
    pub reason: String,
    /// Guidance shown on the card.
    pub guidance: String,
}

impl SandboxAvailability {
    /// The C# default availability before measurement.
    #[must_use]
    pub fn unknown() -> Self {
        Self {
            state: SandboxAvailabilityState::Unknown,
            edition: "Unavailable".to_owned(),
            feature_detected: false,
            reason: "Windows Sandbox has not been measured yet.".to_owned(),
            guidance: "Refresh to check the edition and optional feature.".to_owned(),
        }
    }

    /// True only when the sandbox is available.
    #[must_use]
    pub const fn is_available(&self) -> bool {
        matches!(self.state, SandboxAvailabilityState::Available)
    }

    /// Status label from `SandboxAvailability.StatusText`.
    #[must_use]
    pub const fn status_text(&self) -> &'static str {
        match self.state {
            SandboxAvailabilityState::Available => "Windows Sandbox is available",
            SandboxAvailabilityState::HomeEdition => "Not available on Windows Home",
            SandboxAvailabilityState::FeatureOff => "Windows Sandbox feature is off",
            SandboxAvailabilityState::Unknown => "Windows Sandbox status could not be verified",
        }
    }
}

/// `SandboxPolicy.Evaluate`.
#[must_use]
pub fn evaluate_sandbox(edition: &str, executable_exists: bool) -> SandboxAvailability {
    let label = if edition.trim().is_empty() {
        "Unavailable"
    } else {
        edition.trim()
    };
    if edition.trim().is_empty() {
        return SandboxAvailability {
            state: SandboxAvailabilityState::Unknown,
            edition: label.to_owned(),
            feature_detected: executable_exists,
            reason: "Windows did not expose its edition, so FPM cannot verify Windows Sandbox."
                .to_owned(),
            guidance:
                "Open Windows Features to check whether Windows Sandbox is available on this PC."
                    .to_owned(),
        };
    }
    let home = label.to_ascii_lowercase().contains("home")
        || label.eq_ignore_ascii_case("Core")
        || label.eq_ignore_ascii_case("CoreSingleLanguage");
    if home {
        return SandboxAvailability {
            state: SandboxAvailabilityState::HomeEdition,
            edition: label.to_owned(),
            feature_detected: false,
            reason: "Windows Sandbox is not available on Windows Home. FPM will not pretend to deploy one."
                .to_owned(),
            guidance: "Use a disposable virtual machine for risky agent work, or move to Windows Pro, Enterprise or Education. FPM does not enable Windows features or restart the PC."
                .to_owned(),
        };
    }
    if !executable_exists {
        return SandboxAvailability {
            state: SandboxAvailabilityState::FeatureOff,
            edition: label.to_owned(),
            feature_detected: false,
            reason: "Windows Sandbox is supported by this edition, but its optional feature is off."
                .to_owned(),
            guidance: "FPM can enable the optional feature with your confirmation, or open Windows Features for a manual tick. Either way, restart Windows before using the sandbox."
                .to_owned(),
        };
    }
    SandboxAvailability {
        state: SandboxAvailabilityState::Available,
        edition: label.to_owned(),
        feature_detected: true,
        reason: "Windows Sandbox is enabled; FPM can generate a read-only .wsb and launch it."
            .to_owned(),
        guidance:
            "The sandbox uses a disposable Windows environment. Mapped host folders are read-only by default."
                .to_owned(),
    }
}

/// One host folder mapped into the sandbox.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SandboxMappedFolder {
    /// Host folder path.
    pub host_folder: String,
    /// Folder path inside the sandbox.
    pub sandbox_folder: String,
    /// Read-only mapping flag.
    pub read_only: bool,
}

/// Options for the generated `.wsb` file.
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)]
pub struct SandboxOptions {
    /// Keep mapped folders read-only.
    pub read_only_folders: bool,
    /// Enable networking.
    pub networking: bool,
    /// Enable clipboard redirection.
    pub clipboard: bool,
    /// Enable vGPU.
    pub video_gpu: bool,
    /// Mapped folders.
    pub folders: Vec<SandboxMappedFolder>,
    /// Optional launch command.
    pub launch_command: Option<String>,
}

impl Default for SandboxOptions {
    fn default() -> Self {
        Self {
            read_only_folders: true,
            networking: false,
            clipboard: false,
            video_gpu: false,
            folders: Vec::new(),
            launch_command: None,
        }
    }
}

fn xml_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Builds the `.wsb` XML exactly as `AgentCatalog.BuildSandboxConfiguration` does.
#[must_use]
#[allow(clippy::format_push_string)]
pub fn build_sandbox_configuration(options: &SandboxOptions) -> String {
    let flag = |on: bool| if on { "Enable" } else { "Disable" };
    let mut out = String::from("<Configuration>\r\n");
    out.push_str(&format!("  <VGpu>{}</VGpu>\r\n", flag(options.video_gpu)));
    out.push_str(&format!(
        "  <Networking>{}</Networking>\r\n",
        flag(options.networking)
    ));
    out.push_str(&format!(
        "  <ClipboardRedirection>{}</ClipboardRedirection>\r\n",
        flag(options.clipboard)
    ));
    if options.folders.is_empty() {
        out.push_str("  <MappedFolders />\r\n");
    } else {
        out.push_str("  <MappedFolders>\r\n");
        for folder in &options.folders {
            out.push_str("    <MappedFolder>\r\n");
            out.push_str(&format!(
                "      <HostFolder>{}</HostFolder>\r\n",
                xml_escape(&folder.host_folder)
            ));
            out.push_str(&format!(
                "      <SandboxFolder>{}</SandboxFolder>\r\n",
                xml_escape(&folder.sandbox_folder)
            ));
            out.push_str(&format!(
                "      <ReadOnly>{}</ReadOnly>\r\n",
                if folder.read_only { "true" } else { "false" }
            ));
            out.push_str("    </MappedFolder>\r\n");
        }
        out.push_str("  </MappedFolders>\r\n");
    }
    let launch = options.launch_command.as_deref().unwrap_or("");
    if !launch.trim().is_empty() {
        out.push_str("  <LogonCommand>\r\n");
        out.push_str(&format!(
            "    <Command>{}</Command>\r\n",
            xml_escape(launch)
        ));
        out.push_str("  </LogonCommand>\r\n");
    }
    out.push_str("</Configuration>");
    out
}
