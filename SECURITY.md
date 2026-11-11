# Security Policy

## Supported Versions

Insightron is actively maintained. Security updates are provided for the following releases:

| Version | Supported          |
| ------- | ------------------ |
| 4.1.x   | :white_check_mark: |
| 4.0.x   | :x:                |
| < 4.0   | :x:                |

## Offline & Privacy Guarantees

Insightron is designed as a **100% local, offline-first application**:
- **Zero Cloud Uploads**: Audio files, model weights, and transcripts remain strictly on your local machine.
- **Zero Telemetry**: Insightron does not include analytics, tracking beacons, or usage telemetry.
- **Optional Network Access**: The only network requests occur when downloading Whisper models from Hugging Face during first-time use (or if you explicitly configure an external OpenAI-compatible API in multi-pass LLM post-processing).

## Reporting a Vulnerability

If you discover a security vulnerability or security bug in Insightron, please report it responsibly:

1. **Do NOT open a public GitHub issue** with sensitive vulnerability details.
2. Email the maintainer or report via GitHub Private Vulnerability Reporting (Security -> Advisories -> "Report a vulnerability").
3. Include detailed steps to reproduce the issue, the affected version, and your environment (OS, Python version).
4. You will receive an acknowledgment within 48 hours, followed by updates on triage and mitigation.

Thank you for helping keep Insightron and its users safe!
