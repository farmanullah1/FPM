# Skill: fpm-installer-packaging — the installer and the portable build

- **Installer:** Inno Setup (`installer.iss` at the repo root; its AppId never changes) installs to `C:\Program Files\FPM`, per-machine, with an uninstaller that removes program files but asks before removing user data in `%LOCALAPPDATA%\FarmanullahPCManager`. Inno is not installed on the CI image today; the first release card installs it and records the version.
- **Alpha builds** use a separate script (`installer-alpha.iss`), a different AppId, folder (`FPM Alpha`) and data directory. They import a **copy** of the v1 data and never write to v1 data. Only `v2.0.0` replaces the stable install.
- **Never** repack or reuse the Microsoft installer blob; history rewrite V9-01b removes it. No Microsoft code, art, icons, text or trademarks.
- **Manifest:** the app is `asInvoker`; the privileged helper is a separate signed-when-possible executable with `requireAdministrator`, started only on demand.
- **Silent switches:** `/SILENT`, `/VERYSILENT`, `/DIR=`, `/NOICONS`, `/LOG=`. Test install → run → upgrade → uninstall in a clean Windows 10 and 11 VM (owner hardware matrix).
- **Release assets:** `FPM-Setup-x.y.z.exe`, `FPM-x.y.z-portable.zip`, `SHA256SUMS.txt`, `SBOM` (CycloneDX), release notes from `docs/templates/RELEASE_NOTES.md`. Unsigned builds say so in the notes (SmartScreen warning explained in the README).
- **Never** create a tag or release without the owner's explicit confirmation; a CI workflow drafts, the owner publishes.
