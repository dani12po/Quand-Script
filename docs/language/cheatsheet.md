# Quand Cheat Sheet (one page)

```quand
# variabel (immutable default; mut eksplisit)
let x: Int = 42
mut y = 0
y = y + 1

# fungsi & return type
fn add(a: Int, b: Int) -> Int:
    return a + b

# kontrol alur
if x > 10:
    print("big")
elif x == 10:
    print("ten")
else:
    print("small")
while y < 3:
    y = y + 1
for n in [1, 2, 3]:
    print(n)

# list: List[T], indexing bounds-checked, len
let xs: List[Int] = [10, 20, 30]
print(xs[1])      # 20
print(len(xs))    # 3

# struct & field
struct Point:
    x: Int
    y: Int
let p: Point = Point(3, 4)
print(p.x)

# enum + match (wajib lengkap / pakai _)
enum Shape:
    Circle(Int)
    Empty
match Circle(2):
    Circle(r): print(r)
    Empty: print(0)

# Option / Result (ambil nilai hanya lewat match)
let o: Option[Int] = Some(7)
match o:
    Some(v): print(v)
    None: print(0)
match to_int("42"):
    Ok(v): print(v)
    Err(e): print(e)

# teks (len = jumlah karakter Unicode), konversi selalu eksplisit
print(len("héllo"))        # 5
print(upper("abc"))        # ABC
print(contains("abc", "b"))
print(to_string(42))

# modul lokal (file sefolder, tanpa internet)
import util

# builtin: print, len, abs, min, max, assert(cond, "msg")
# izin sistem (default deny, lewat quand.manifest):
#   fs_read(path) -> Result[String,String]   fs_write(path, s) -> Result[Bool,String]
#   time_now() -> Result[Int,String]         random_int(n) -> Result[Int,String]  (BUKAN CSPRNG)
#   pq_kem_keygen/encap/decap (ML-KEM-768 via library; lihat ADR-0008)
```

Keyword (19): `fn let mut if elif else while for in match struct enum import return true false and or not`
CLI: `quand version|check|run|test|fmt [--check]|new|explain <E0xx>|install|verify <file/folder>`
