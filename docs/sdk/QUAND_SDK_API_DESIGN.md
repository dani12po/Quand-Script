# Quand SDK API / CLI Design

## Implemented & tested

```bash
quand sdk info    # CLI version, compiler, platform, extensions, backends (exit 0)
quand new <name>  # main.qd template (present since Phase 02)
quand check|run|test|fmt|build|clean  # existing core workflow
```

`quand sdk <other>` fails with usage + exit 2 (does not pretend to succeed) —
tested in `sdk_info_command`.

## Designed, not yet implemented

| Command | Design | Blocker |
|---|---|---|
| `quand sdk doctor` | check bin/runtime/permissions/PATH; report PASS/FAIL per item | final installation layout definition required |
| `quand sdk list` | list installed SDKs (version/platform) | no local installation registry yet |
| `quand sdk update` | download + verify + explicit confirmation, roll back the previous folder | channel/signing required (see the Distribution document) |
| `quand create` | framework template alias | Quand Framework Phase 09 |
| `quand add/update/remove` package | Phase 07 package manager | resolver does not exist yet |

Principle: every new command is born together with its implementation + tests + accurate help;
exit codes are consistent (0 success, 1 operational error, 2 usage).
