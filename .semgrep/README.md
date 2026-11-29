# Semgrep config for ERA One (SQ-1)
# Run: semgrep --config .semgrep --error
# CI: job sast-semgrep; fail-on-new High/Critical after baseline-2026-08-04

Rules live in `era-rules.yaml` (6+ ERA custom rules).

Local (optional install): `pip install semgrep` or use CI container.

Suppressions: add `nosemgrep` comment with SEC-ID + expiry note in backlog — do not blanket-ignore.
