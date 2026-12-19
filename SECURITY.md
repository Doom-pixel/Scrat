# Security Policy

## Local-First Security Model
Scrat is designed to run entirely on your machine without mandatory external servers:
- **API keys (BYOK)** are stored exclusively in your operating system's native keychain via the `keyring` crate (Windows Credential Manager, macOS Keychain, Linux Secret Service).
- **Context baskets, screenshots, history, and usage metrics** are stored locally in SQLite and your OS app data directory.
- **Outbound requests** are sent only to the AI providers or local CLI tools you explicitly configure and invoke.

## Reporting a Vulnerability
If you discover a security issue (e.g., secret leakage, IPC privilege escalation, unsafe subprocess execution, or hook handling issue):
1. **Do not** open a public GitHub issue with exploit details or sensitive data.
2. Open a private GitHub Security Advisory on the repository (**Security → Advisories → Report a vulnerability**).
3. Include steps to reproduce, affected OS/version, and impact assessment.

## Supported Versions
Only the latest release / `main` branch receives security fixes.
