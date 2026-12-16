# Network Design (V03-6 — design only, no network implementation yet)

Status: **NOT IMPLEMENTED.** There is no network API in the current Quand runtime (total deny by default).

Requirements that must be met before any implementation:
1. Explicit permission per host:port/protocol via the manifest (allowlist pattern like fs in ADR-0006); no outbound/listening without a grant.
2. A single DNS resolution with validation: reject private/link-local/loopback addresses unless the host is declared explicitly (anti-SSRF); pin the resolved address for the connection (anti DNS-rebinding TOCTOU).
3. Redirects: no cross-host following without a new grant; a redirect-count limit.
4. Request/response size limits, connection & total timeouts, a concurrency limit.
5. TLS mandatory for the https scheme with certificate verification by default (no "ignore certificate" flag in the default profile).
6. Audit grant/deny events to stderr without body/secrets.
7. Networking only via a capability handle, not an ambient global builtin.

Implementation requires a tested network/TLS dependency → separate owner approval (like sha2/ml-kem). Until then the status is BLOCKED-by-design.
