# Quand Standard Library (builtin, V04)

All builtins are reserved names (ADR-0007). Predictable failures are returned as `Result[_, String]`, not a panic/exit.

| Function | Type | Semantics | Permission |
|---|---|---|---|
| `print` | (T non-Unit) -> Unit | write to stdout | — |
| `len` | List[T] -> Int; String -> Int | number of elements / number of Unicode scalars (not bytes, not graphemes) | — |
| `to_int` | String -> Result[Int, String] | strict i64 parse (no trim); failure -> Err | — |
| `to_float` | String -> Result[Float, String] | f64 parse; non-finite -> Err | — |
| `to_string` | Int/Float/Bool -> String | display formatting | — |
| `contains`, `starts_with`, `ends_with` | (String, String) -> Bool | Unicode scalar substring | — |
| `upper`, `lower` | String -> String | Rust Unicode case mapping | — |
| `split_once` | (String, String) -> Result[List[String], String] | split on the first separator; empty/not found -> Err | — |
| `abs` | Int -> Int (checked); Float -> Float | abs overflow for i64::MIN -> runtime error | — |
| `min`, `max` | (T, T) -> T, T = Int/Float/String | compare values | — |
| `list_contains` | (List[T], T) -> Bool | value equality | — |
| `assert` | (Bool, String) -> Unit | false -> located runtime error containing the message | — |
| `fs_read` | String -> Result[String, String] | read a UTF-8 file, ≤1MiB, under the `read:` root | manifest |
| `fs_write` | (String, String) -> Result[Bool, String] | write, ≤1MiB, under the `write:` root (create parent folder, rename) | manifest |
| `time_now` | () -> Result[Int, String] | Unix seconds | manifest `time` |
| `random_int` | Int -> Result[Int, String] | xorshift64* **deterministic per process, NOT a CSPRNG**; for non-security use only | manifest `random` |
| `pq_kem_keygen` | () -> Result[String, String] | ML-KEM-768 "pk_hex:sk_hex" (ADR-0008) | — |
| `pq_kem_encap` | String -> Result[String, String] | "ct_hex:shared_hex" | — |
| `pq_kem_decap` | (String, String) -> Result[String, String] | shared secret hex (implicit rejection) | — |

Tested examples: `examples/core.qd`, `examples/list.qd`, `examples/withmod.qd` (run `quand run`).
