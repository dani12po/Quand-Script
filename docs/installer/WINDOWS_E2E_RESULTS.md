# Windows E2E Results

Environment: this session's Windows x86_64 host (not a clean VM / not CI).
Tested: package-sdk.ps1 → RC ZIP → offline & ZIP & URL-loopback install →
doctor → sdk info → new/run/test/build → update --from → use → uninstall;
clean-env (env_clear) bootstrap install+run; konkurensi dua proses.
Status: locally VERIFIED (not fresh-machine production).
