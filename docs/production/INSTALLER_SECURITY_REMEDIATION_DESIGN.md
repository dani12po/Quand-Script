# Installer Security Remediation Design (F1 + F2)

Date: 2026-12-16 · Baseline `8aa0be574c1596a17d627a18275ea486a035cbfbd0cb6245b7b001119f2d9a0e`
Status: **DESIGN ONLY — no implementation authorized or performed.**
Readiness remains **Level 2 — Locally Verified**.

## 1. Exact source references

F2 (ZIP extraction): `crates/quand/src/installer.rs:254-323`
(`install_from_zip_bytes`): entry cap 10,000 (`:259`), header-size aggregate
accounting with `checked_add` (`:298-303`), full-entry `read_to_end` into `Vec`
(`:311-315`), write to staging after read (`:308-317`), stage cleanup on all
paths (`:321`). Path validation: `validate_rel_path` (`:344-356`, Normal
components only), `validate_version` (`:331-342`), symlink rejection via
`unix_mode` (`:279-283`), case-insensitive duplicate detection on
Windows/macOS (`:290-297`). Download bound: `MAX_DOWNLOAD_BYTES` 512 MiB
(`:74`, enforced `:195`), `download_limited` (`:97-122`) reads at most
limit+1 bytes (in-memory caller already holds the byte slice).

F1 (staging lifecycle): `.zipstage-{pid}` (`installer.rs:265-268`, pre-delete
`:266`, cleanup `:321`); `.urlstage-{pid}` (`:210-211`, cleanup `:240`);
transactional `.staging-{pid}-{version}` (`:714-745`: exists→pre-delete `:716`,
`copy_tree` into it `:719`, rename `:733`, cleanup `:745`);
`cleanup_stale_staging` (`:526-535`, caller must hold lock, removes any
`.staging-*` dir). Lock/fencing: `InstallerLock` + `assert_held` (`:513`),
drop compares token before removing lock file (`:537-545`).

Trust pipeline (context, no finding): `trust.rs:299-379` `verify` (signature
before freshness; expiry, not-yet-valid, sequence floor, size, revocation,
delegation windows `:327-350,364-375`); `verify_trust_metadata` (`:523-556`,
root signature + expiry; **observation:** no not-before check on metadata —
low impact because a root signature is required regardless).

## 2. Root causes

### F2 — header-trusting limit accounting
Our aggregate/per-entry accounting trusts central-directory `uncompressed_size`
(`entry.size()`) and then buffers each entry with unbounded `read_to_end`.
**Empirical correction to the first audit:** with the pinned `zip 9.9.0` and
default `ZipReadOptions`, the reader itself enforces the declared size
(`types.rs`: `size_limit = uncompressed_size` unless `size_unknown`;
`Crc32Reader::with_size_limit` errors past the limit). A crafted archive with
declared size 10 but 1,000,000 actual bytes was rejected with *"File is larger
than its declared uncompressed size"* and failed closed; the valid control
archive extracted normally. The residual issue is therefore **defense in
depth**, not an unbounded-read hole on current dependency versions: (a) the
bound depends on library-default semantics that a future `zip` upgrade could
change; (b) a single legitimately-declared entry up to the 1 GiB aggregate is
still fully buffered in memory before writing.

### F1 — predictable staging names + pre-delete
Staging names are `pid` (+version). Creation first `remove_dir_all`s the
predicted path, then `create_dir_all`s it. Predictability lets a local actor
who can write inside the victim's `QUAND_HOME` pre-plant the path (file,
directory, or junction). Empirical probe (Windows, rustc `remove_dir_all` on
a junction): the **link itself** is removed and the target's contents survive
— so blind pre-delete does not delete through a top-level junction. Residual
risks: files planted *inside* a pre-created real staging dir survive the
pre-delete race window (extraction then writes alongside them; `install_from`
checksum verification over the staged tree is the mitigating control);
plain directories at predicted paths are removed without ownership proof;
POSIX `remove_dir_all` symlink semantics were not executed on this host
(library-documented behavior only).

## 3. Attack preconditions & threat model

| | Remote attacker | Local attacker (write to victim QUAND_HOME) | Malicious archive supplier |
|---|---|---|---|
| F2 memory exhaustion | **No** — crafted claims are capped by zip-rs reader + our aggregate pre-check on current versions | N/A (archive already local) | **Partially** — can force up to the accepted 1 GiB in memory (self-DoS of the installing process) via a *truthfully declared* large entry; lying headers fail closed |
| F1 staging interference | **No** | **Yes, precondition** — write access to victim's install root (same-user trust domain that already owns `installer.lock`) | No (archive contents cannot create the staging dir itself) |

Both findings assume the victim installs an archive/package; neither is
reachable by a network-only attacker. Signed-channel installs additionally
require valid signatures before extraction of the synthesized package, which
further narrows F2 exposure to the local/unsigned path where the user has
already chosen to install the bytes.

## 4. Reproduction analysis (evidence gathered)

- Lying-header ZIP (declared 10 B, actual 1,000,000 B deflate): installer
  rejects fast with the zip-rs size-limit error; no oversized allocation
  observed; staging dir cleaned (no leftovers under the test QUAND_HOME).
- Valid control ZIP: extracts, proceeds to manifest validation (fails there
  on the deliberately incomplete fixture manifest — extraction itself worked).
- Junction probe: `remove_dir_all(junction)` → link removed, target intact.
- Existing regressions: duplicate/case-colliding ZIP entries, traversal
  version, stale staging cleanup + symlink rejection, lock fencing, crash
  rollback — all PASS in the current suite (55+89).

## 5. Recommended implementation design (not implemented)

### F2 — bounded streaming extraction
Keep all existing traversal/symlink/duplicate checks. Replace
`read_to_end` + `write_all(buf)` with: open dest file first, then
`io::copy` through `entry.take(remaining_entry_budget + 1)` where the budget
is `min(declared_size, MAX_TOTAL - total_so_far)`; after the copy, require
actual bytes written `== entry.size()` (catches both lying directions) and
increment the aggregate by *actual* bytes written. On any error the existing
stage cleanup (`:321`) removes the staging tree. This bounds memory to a
fixed copy buffer regardless of library defaults and detects oversize during
reading, not after allocation. Streaming-to-file is preferred here because
entries are already destined for disk under staging; memory buffering buys
nothing except atomicity that the transactional rename already provides.

### F1 — exclusive GUID staging
Replace pid-based names with `.{kind}stage-{guid}` (same GUID generation the
certify workspace already uses) and create with `create_dir` (exclusive):
- If creation fails because the path exists → fail closed (new GUID each
  attempt makes collision effectively impossible; an existing path is by
  definition not ours).
- **Remove all pre-delete calls** for staging paths (`:211`, `:266`, `:716`).
- Cleanup keeps `remove_dir_all` on the exact path this attempt created
  (ownership by construction), and `cleanup_stale_staging` is narrowed to
  entries that are real directories (not reparse points — check
  `file_type().is_symlink()`/reparse attribute before removal) matching the
  GUID naming shape, still under the installer lock.
- Preserve rename-based transactional switch and lock fencing unchanged.

## 6. Regression-test specifications (observable properties)

F2: (a) entry with declared size > per-entry cap rejected before/without
full allocation; (b) aggregate >1 GiB across entries rejected mid-stream with
stage cleaned; (c) lying-header archive (size patched small) rejected, no
stage leftovers; (d) valid multi-entry archive at ~90% of limits installs;
(e) integer-boundary: declared sizes summing near u64 limits rejected by
checked arithmetic; (f) traversal/symlink/duplicate regressions unchanged.
F1: (g) pre-existing *file* at predicted staging path → install fails closed,
file untouched; (h) pre-existing symlink/junction at staging path → rejected,
target contents intact; (i) two concurrent installs (same QUAND_HOME) → lock
serializes, neither stage interferes; (j) simulated crash (existing crash
hooks) leaves stage that next run's cleanup removes only under lock;
(k) PID-reuse simulation (pre-create `.zipstage-<own pid>` with marker file)
→ new code ignores/refuses rather than deleting the marker.
Windows reparse cases are testable locally; POSIX symlink cases run in CI
once available.

## 7. Compatibility risks

F2 streaming: none semantic (same outputs); watch decompression-error
taxonomy so invalid archives still fail as E004. F1 renaming: external
tooling that pattern-matches `.staging-*` for crash cleanup must keep the
prefix; GUID suffix changes only the tail. `cleanup_stale_staging` narrowing
may leave ancient pid-named dirs behind after upgrade — acceptable, they are
inert and namespaced.

## 8. Implementation order (when authorized)

1. F2 bounded streaming in `install_from_zip_bytes` + tests (a)–(f).
2. F1 exclusive GUID staging at the three sites + cleanup narrowing + tests (g)–(k).
3. Full gates + certify + ZIP/installer regression suites; SBOM unaffected
   (no dependency changes); regenerate `SHA256SUMS` last in admission flow.

## 9. Acceptance criteria

Crafted lying-header and oversize archives fail closed with bounded memory
and no staging leftovers; pre-planted staging paths (file/dir/junction) are
rejected untouched; concurrent installs serialize via existing lock; all
prior traversal/symlink/trust/rollback tests still pass; no behavior change
for valid packages.

## 10. Remaining uncertainties

POSIX `remove_dir_all` top-level symlink semantics not executed locally
(library documentation only); exact filesystem race windows under a hostile
same-user process are bounded by the QUAND_HOME trust assumption; zip-rs
size-limit enforcement verified on pinned 9.9.0 — re-verify on any upgrade.

## Classification

- **F2: Partially Confirmed — Low** (downgraded from the preliminary
  Medium/Low suspicion after library enforcement was proven empirically;
  residual is defense-in-depth + up-to-accepted-limit memory buffering).
  Does not block distribution; fix is cheap and scheduled before any signed
  public channel relies on ZIP installs at scale.
- **F1: Partially Confirmed — Low** (local-write precondition; junction
  target-deletion disproven empirically on Windows). Does not block
  distribution under the current per-user trust model; fix aligns staging
  with the certify-workspace pattern already proven in this codebase.
