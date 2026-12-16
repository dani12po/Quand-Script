# Production Trust Provisioning

Current status: **NOT READY** — `PRODUCTION_ROOT_KEYS` empty (locked by unit test).

Provisioning (owner, after the `OWNER_KEY_CEREMONY.md`):
1. Add an entry `(key_id, [pubkey;32])` to `PRODUCTION_ROOT_KEYS` via a reviewed release PR.
2. That release binary is the trust source. `quand trust status` must change
   to CONFIGURED with the same number of keys (proof of provisioning).
3. The developer trust file (`QUAND_TRUST_ROOT_FILE`) remains only for local testing;
   doctor labels it "developer trust file" and never
   equates it with production roots.

Proven (test): an empty ring rejects all keys (including test keys);
unknown keys are rejected; developer metadata does not automatically become
production trust (doctor still reports NOT CONFIGURED without the file/env).
