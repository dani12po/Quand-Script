use std::io::Write;
use std::process::{Command, Output};

fn quand() -> &'static str {
    env!("CARGO_BIN_EXE_quand")
}

fn run_src(name: &str, src: &str, mode: &str) -> Output {
    let dir = std::env::temp_dir().join(format!("quand-test-{}-{}", std::process::id(), name));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("prog.quand");
    let mut f = std::fs::File::create(&path).unwrap();
    f.write_all(src.as_bytes()).unwrap();
    drop(f);
    Command::new(quand()).arg(mode).arg(&path).output().unwrap()
}

fn run_ok(name: &str, src: &str) -> String {
    let out = run_src(name, src, "run");
    assert!(
        out.status.success(),
        "expected success, stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

fn check_err(name: &str, src: &str) -> String {
    let out = run_src(name, src, "check");
    assert!(
        !out.status.success(),
        "expected failure, stdout: {}",
        String::from_utf8_lossy(&out.stdout)
    );
    String::from_utf8(out.stderr).unwrap()
}

fn run_err(name: &str, src: &str) -> String {
    let out = run_src(name, src, "run");
    assert!(!out.status.success(), "expected runtime failure");
    String::from_utf8(out.stderr).unwrap()
}

#[test]
fn hello_world() {
    let src = "fn greet(name: String) -> String:\n    return \"Hello, \" + name\n\nfn main():\n    let user: String = \"Developer\"\n    print(greet(user))\n";
    assert_eq!(run_ok("hello", src), "Hello, Developer\n");
}

#[test]
fn arithmetic_precedence() {
    let src = "fn main():\n    print(2 + 3 * 4)\n    print((2 + 3) * 4)\n    print(17 % 5)\n    print(7 / 2)\n    print(1.5 + 2.25)\n";
    assert_eq!(run_ok("arith", src), "14\n20\n2\n3\n3.75\n");
}

#[test]
fn functions_recursion_and_scope() {
    let src = "fn fact(n: Int) -> Int:\n    if n <= 1:\n        return 1\n    return n * fact(n - 1)\n\nfn main():\n    let x: Int = 1\n    if true:\n        let x: Int = 2\n        print(x)\n    print(x)\n    print(fact(6))\n";
    assert_eq!(run_ok("scope", src), "2\n1\n720\n");
}

#[test]
fn mutable_while_and_branches() {
    let src = "fn classify(n: Int) -> String:\n    if n < 0:\n        return \"negative\"\n    elif n == 0:\n        return \"zero\"\n    else:\n        return \"positive\"\n\nfn main():\n    mut total: Int = 0\n    mut i: Int = 1\n    while i <= 4:\n        total = total + i\n        i = i + 1\n    print(total)\n    print(classify(0 - 1))\n    print(classify(0))\n    print(classify(9))\n";
    assert_eq!(run_ok("loop", src), "10\nnegative\nzero\npositive\n");
}

#[test]
fn logic_and_comparison() {
    let src = "fn main():\n    print(true and not false)\n    print(1 < 2)\n    print(\"a\" == \"a\")\n    print(false or 3 >= 4)\n";
    assert_eq!(run_ok("logic", src), "true\ntrue\ntrue\nfalse\n");
}

#[test]
fn invalid_syntax_is_rejected_with_location() {
    let e = check_err("badsyntax", "fn main():\n    let x: Int = \n");
    assert!(e.contains(":2:"), "diagnostic lacks line 2: {}", e);
    assert!(e.contains("error"), "diagnostic lacks 'error': {}", e);
}

#[test]
fn type_mismatch_is_rejected() {
    let e = check_err("type", "fn main():\n    let x: String = 42\n");
    assert!(e.contains("type mismatch"), "unexpected: {}", e);
}

#[test]
fn unknown_identifier_is_rejected() {
    let e = check_err("unknown", "fn main():\n    print(missing)\n");
    assert!(
        e.contains("unknown identifier 'missing'"),
        "unexpected: {}",
        e
    );
}

#[test]
fn immutable_assignment_is_rejected() {
    let e = check_err("immutable", "fn main():\n    let x: Int = 1\n    x = 2\n");
    assert!(e.contains("immutable"), "unexpected: {}", e);
}

#[test]
fn missing_return_is_rejected() {
    let e = check_err(
        "missret",
        "fn f() -> Int:\n    let x: Int = 1\n\nfn main():\n    print(1)\n",
    );
    assert!(e.contains("without returning"), "unexpected: {}", e);
}

#[test]
fn division_by_zero_is_runtime_error() {
    let e = run_err("divzero", "fn main():\n    print(1 / 0)\n");
    assert!(e.contains("division by zero"), "unexpected: {}", e);
}

#[test]
fn deep_nesting_does_not_crash_host() {
    let mut src = String::from("fn main():\n    print(");
    for _ in 0..500 {
        src.push('(');
    }
    src.push('1');
    for _ in 0..500 {
        src.push(')');
    }
    src.push_str(")\n");
    let e = check_err("deep", &src);
    assert!(e.contains("too deep"), "unexpected: {}", e);
}

#[test]
fn list_for_index_and_len() {
    let src = "fn sum_all(nums: List[Int]) -> Int:\n    mut total: Int = 0\n    for n in nums:\n        total = total + n\n    return total\n\nfn main():\n    let nums: List[Int] = [10, 20, 12]\n    print(sum_all(nums))\n    print(nums[1])\n    print(len(nums))\n    print(len(\"héllo\"))\n    let empty: List[String] = []\n    print(len(empty))\n    print(nums)\n";
    assert_eq!(run_ok("list", src), "42\n20\n3\n5\n0\n[10, 20, 12]\n");
}

#[test]
fn list_index_out_of_bounds_is_runtime_error() {
    let e = run_err(
        "oob",
        "fn main():\n    let xs: List[Int] = [1, 2]\n    print(xs[5])\n",
    );
    assert!(e.contains("index out of bounds"), "unexpected: {}", e);
    let e2 = run_err(
        "negidx",
        "fn main():\n    let xs: List[Int] = [1, 2]\n    print(xs[0 - 1])\n",
    );
    assert!(e2.contains("index out of bounds"), "unexpected: {}", e2);
}

#[test]
fn heterogeneous_list_is_type_error() {
    let e = check_err("hetero", "fn main():\n    let xs = [1, \"two\"]\n");
    assert!(e.contains("type mismatch"), "unexpected: {}", e);
}

#[test]
fn empty_list_without_annotation_is_rejected() {
    let e = check_err("emptylist", "fn main():\n    let xs = []\n");
    assert!(e.contains("cannot infer element type"), "unexpected: {}", e);
}

#[test]
fn for_over_non_list_is_type_error() {
    let e = check_err(
        "fornonlist",
        "fn main():\n    for x in 42:\n        print(x)\n",
    );
    assert!(e.contains("for loop expects List[T]"), "unexpected: {}", e);
}

#[test]
fn float_non_finite_result_is_runtime_error() {
    let e = run_err("floatinf", "fn main():\n    print(1.0 / 0.0)\n");
    assert!(e.contains("non-finite float"), "unexpected: {}", e);
}

#[test]
fn oversized_source_is_rejected() {
    let mut src = String::from("fn main():\n    print(1)\n");
    while src.len() <= 1_048_576 {
        src.push_str("#padpadpadpad\n");
    }
    let e = check_err("bigsrc", &src);
    assert!(e.contains("source file too large"), "unexpected: {}", e);
}

fn run_files(name: &str, files: &[(&str, &str)], argv: &[&str]) -> (Output, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!("quand-test2-{}-{}", std::process::id(), name));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for (rel, content) in files {
        let p = dir.join(rel);
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(&p, content).unwrap();
    }
    let main_rel = files
        .iter()
        .find(|(rel, _)| rel == &"main.qd" || rel == &"main.quand" || rel == &"prog.txt")
        .map(|(rel, _)| *rel)
        .unwrap_or("main.quand");
    let main_path = dir.join(main_rel);
    let args: Vec<String> = argv
        .iter()
        .map(|a| {
            a.replace("{MAIN}", &main_path.to_string_lossy())
                .replace("{DIR}", &dir.to_string_lossy())
        })
        .collect();
    let out = Command::new(quand())
        .args(&args)
        .current_dir(&dir)
        .output()
        .unwrap();
    (out, dir)
}

#[test]
fn core_option_result_struct_enum_match() {
    let src = "struct Point:\n    x: Int\n    y: Int\n\nenum Shape:\n    Circle(Int)\n    Square(Int)\n    Empty\n\nfn area(s: Shape) -> Int:\n    match s:\n        Circle(r): return r * r * 3\n        Square(a): return a * a\n        Empty: return 0\n\nfn parse_or_zero(s: String) -> Int:\n    match to_int(s):\n        Ok(v): return v\n        Err(e): return 0 - 1\n\nfn maybe_name(flag: Bool) -> Option[String]:\n    if flag:\n        return Some(\"yes\")\n    return None\n\nfn main():\n    let p: Point = Point(3, 4)\n    print(p.x + p.y)\n    print(area(Circle(2)))\n    print(area(Square(5)))\n    print(area(Empty))\n    print(parse_or_zero(\"42\"))\n    print(parse_or_zero(\"nope\"))\n    match maybe_name(true):\n        Some(v): print(v)\n        None: print(\"none\")\n    match maybe_name(false):\n        Some(v): print(v)\n        None: print(\"none\")\n";
    assert_eq!(run_ok("core", src), "7\n12\n25\n0\n42\n-1\nyes\nnone\n");
}

#[test]
fn nonexhaustive_match_is_rejected() {
    let src = "enum Shape:\n    Circle(Int)\n    Empty\n\nfn f(s: Shape) -> Int:\n    match s:\n        Circle(r): return r\n\nfn main():\n    print(f(Empty))\n";
    let e = check_err("nonexh", src);
    assert!(e.contains("non-exhaustive"), "unexpected: {}", e);
    assert!(e.contains("Empty"), "missing variant not named: {}", e);
}

#[test]
fn conversions_and_text_unicode() {
    let src = "fn main():\n    print(upper(\"héllo\"))\n    print(contains(\"héllo\", \"é\"))\n    print(to_string(42))\n    match to_float(\"1.5\"):\n        Ok(v): print(v)\n        Err(e): print(e)\n    match split_once(\"a:b:c\", \":\"):\n        Ok(parts): print(parts[1])\n        Err(e): print(e)\n";
    assert_eq!(run_ok("conv", src), "HÉLLO\ntrue\n42\n1.5\nb:c\n");
}

#[test]
fn local_module_import_and_cycle() {
    let main = "import util\n\nfn main():\n    print(util_double(21))\n";
    let util = "fn util_double(n: Int) -> Int:\n    return n * 2\n";
    // flat namespace MVP: imported fn is callable by its plain name is NOT the design;
    // our loader merges namespaces, so use the plain name:
    let main2 = "import util\n\nfn main():\n    print(util_double(21))\n";
    let (out, _) = run_files(
        "mod",
        &[("main.quand", main), ("util.quand", util)],
        &["run", "{MAIN}"],
    );
    let _ = main2;
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8(out.stdout).unwrap(), "42\n");
    let a = "import b\n\nfn main():\n    print(1)\n";
    let b = "import a\n\nfn fa() -> Int:\n    return 1\n";
    let (out2, _) = run_files(
        "cycle",
        &[("main.quand", a), ("a.quand", a), ("b.quand", b)],
        &["check", "{MAIN}"],
    );
    assert!(!out2.status.success());
    assert!(String::from_utf8_lossy(&out2.stderr).contains("circular import"));
}

#[test]
fn fs_sandbox_allowlist_and_traversal() {
    let prog = "fn main():\n    match fs_read(\"data/hello.txt\"):\n        Ok(s): print(s)\n        Err(e): print(\"denied\")\n    match fs_read(\"../secret.txt\"):\n        Ok(s): print(\"escaped\")\n        Err(e): print(\"denied\")\n    match fs_write(\"out/result.txt\", \"written\"):\n        Ok(b): print(\"wrote\")\n        Err(e): print(\"denied\")\n";
    let manifest = "read: data\nwrite: out\n";
    let (out, dir) = run_files(
        "fs",
        &[
            ("main.quand", prog),
            ("quand.manifest", manifest),
            ("data/hello.txt", "hello-data"),
            ("secret.txt", "SECRET"),
        ],
        &["run", "{MAIN}"],
    );
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "hello-data\ndenied\nwrote\n"
    );
    assert_eq!(
        std::fs::read_to_string(dir.join("out/result.txt")).unwrap(),
        "written"
    );
    // without manifest: default deny
    let (out2, _) = run_files(
        "fsdeny",
        &[("main.quand", prog), ("data/hello.txt", "hello-data")],
        &["run", "{MAIN}"],
    );
    assert_eq!(
        String::from_utf8(out2.stdout).unwrap(),
        "denied\ndenied\ndenied\n"
    );
}

#[test]
fn fmt_is_idempotent_and_runs() {
    let messy = "fn main():\n    let x:Int=1+2*3\n    print( x )\n";
    let (out, dir) = run_files("fmt", &[("main.quand", messy)], &["fmt", "{MAIN}"]);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let after1 = std::fs::read_to_string(dir.join("main.quand")).unwrap();
    let (out2, _) = run_files(
        "fmt2",
        &[("main.quand", &after1)],
        &["fmt", "--check", "{MAIN}"],
    );
    assert!(
        out2.status.success(),
        "fmt --check after fmt failed: {}",
        String::from_utf8_lossy(&out2.stderr)
    );
    let (out3, _) = run_files("fmt3", &[("main.quand", &after1)], &["run", "{MAIN}"]);
    assert_eq!(String::from_utf8(out3.stdout).unwrap(), "7\n");
}

#[test]
fn quand_test_runner_and_explain_and_new() {
    let src = "fn test_ok():\n    assert(1 + 1 == 2, \"math\")\n\nfn test_bad():\n    assert(false, \"boom\")\n\nfn main():\n    print(1)\n";
    let (out, _) = run_files("qtest", &[("main.quand", src)], &["test", "{MAIN}"]);
    assert!(!out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(stdout.contains("test_ok: ok"), "stdout: {}", stdout);
    assert!(stdout.contains("test_bad: FAIL"), "stdout: {}", stdout);
    let out2 = Command::new(quand())
        .args(["explain", "E005"])
        .output()
        .unwrap();
    assert!(out2.status.success());
    assert!(String::from_utf8_lossy(&out2.stdout).contains("out of bounds"));
    let out3 = Command::new(quand())
        .args(["explain", "E999"])
        .output()
        .unwrap();
    assert!(!out3.status.success());
    let (out4, dir4) = run_files("newproj", &[], &["new", "demoapp"]);
    assert!(
        out4.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out4.stderr)
    );
    assert!(dir4.join("demoapp/main.qd").exists());
    assert!(!dir4.join("demoapp/main.quand").exists());
    assert!(dir4.join("demoapp/quand.manifest").exists());
}

#[test]
fn diagnostic_has_code_and_caret() {
    let e = check_err("diagcode", "fn main():\n    let x: String = 42\n");
    assert!(e.contains("error[E003]"), "missing code: {}", e);
    assert!(e.contains('^'), "missing caret snippet: {}", e);
}

#[test]
fn pqc_kem_roundtrip_via_quand() {
    let src = "fn main():\n    match pq_kem_keygen():\n        Ok(kv):\n            match split_once(kv, \":\"):\n                Ok(parts):\n                    match pq_kem_encap(parts[0]):\n                        Ok(enc):\n                            match split_once(enc, \":\"):\n                                Ok(ep):\n                                    match pq_kem_decap(parts[1], ep[0]):\n                                        Ok(shared):\n                                            assert(shared == ep[1], \"kem shared secrets differ\")\n                                            print(\"pq-ok\")\n                                        Err(e): print(\"decap-err\")\n                                Err(e): print(\"split-err\")\n                        Err(e): print(\"encap-err\")\n                Err(e): print(\"split-err\")\n        Err(e): print(\"keygen-err\")\n";
    assert_eq!(run_ok("pq", src), "pq-ok\n");
}

#[test]
fn package_install_verify_and_tamper() {
    let (out, dir) = run_files(
        "pkg",
        &[
            ("srcpkg/quand.pkg", "name: demo-lib\nversion: 1.0.0\n"),
            ("srcpkg/data.txt", "payload"),
        ],
        &["install", "{DIR}/srcpkg"],
    );
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let installed = dir.join(".quand/packages/demo-lib-1.0.0");
    let (out2, _) = run_files(
        "pkgv",
        &[],
        &["verify", "{DIR}/.quand/packages/demo-lib-1.0.0"],
    );
    // run_files created a fresh dir; verify against the first dir instead:
    let _ = out2;
    let out3 = Command::new(quand())
        .arg("verify")
        .arg(format!("{}/.quand/packages/demo-lib-1.0.0", dir.display()))
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        out3.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out3.stderr)
    );
    std::fs::write(installed.join("data.txt"), "tampered").unwrap();
    let out4 = Command::new(quand())
        .arg("verify")
        .arg(format!("{}/.quand/packages/demo-lib-1.0.0", dir.display()))
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(!out4.status.success());
    assert!(String::from_utf8_lossy(&out4.stderr).contains("integrity check failed"));
    // typosquat-ish name rejected
    let (out5, _) = run_files(
        "pkgbad",
        &[
            ("bad/quand.pkg", "name: Demo_Lib\nversion: 1\n"),
            ("bad/f.txt", "x"),
        ],
        &["install", "{DIR}/bad"],
    );
    assert!(!out5.status.success());
}

#[test]
fn malformed_corpus_never_panics() {
    let cases: &[&str] = &[
        "fn main(:\n",
        "fn main():\n    let x = \"unterminated\n",
        "fn main():\n\tprint(1)\n",
        "fn main():\n    print(1\n",
        "fn main():\n    if true print(1)\n",
        "struct:\n",
        "enum E:\n    A(\nfn main():\n    print(1)\n",
        "fn main():\n    match 42:\n        _: print(1)\n",
        "fn main():\n    let x: List[Int] = [1, \"a\"]\n",
        "fn main():\n    print(None)\n",
        "fn main():\n    print(Some(1, 2))\n",
        "fn main():\n    for x in \"abc\":\n        print(x)\n",
        "\u{0}fn main():\n    print(1)\n",
        "fn main():\n    let \u{1f600} = 1\n",
        "import nonexistent_module_xyz\n\nfn main():\n    print(1)\n",
    ];
    for (i, src) in cases.iter().enumerate() {
        let out = run_src(&format!("corpus{}", i), src, "check");
        assert!(!out.status.success(), "case {} unexpectedly succeeded", i);
        let stderr = String::from_utf8_lossy(&out.stderr).to_string();
        assert!(
            !stderr.contains("panicked"),
            "case {} panicked: {}",
            i,
            stderr
        );
        assert!(
            stderr.contains("error["),
            "case {} has no coded diagnostic: {}",
            i,
            stderr
        );
    }
}

#[test]
fn property_arithmetic_differential() {
    // Deterministic LCG; expected values computed in Rust with i128.
    let mut state: u64 = 0x1234_5678_9abc_def0;
    let mut next = move |modulo: i64| -> i64 {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((state >> 33) % (modulo as u64)) as i64
    };
    let mut src = String::from("fn main():\n");
    let mut expected = String::new();
    for _ in 0..40 {
        let a = next(1000) - 500;
        let b = next(1000) - 500;
        let c = next(100) + 1;
        src.push_str(&format!(
            "    print(({} * 3 + {}) % {} + {} / 7)\n",
            a,
            b * 3,
            c + 500,
            a * 7
        ));
        // mirror quand semantics in i128 (no overflow in these ranges); % is Rust-style remainder
        let v = ((a as i128 * 3 + b as i128 * 3) % (c as i128 + 500)) + (a as i128 * 7) / 7;
        expected.push_str(&format!("{}\n", v));
    }
    assert_eq!(run_ok("prop", &src), expected);
}

#[test]
fn fuzz_smoke_mutations_do_not_crash() {
    let base = "fn fib(n: Int) -> Int:\n    if n < 2:\n        return n\n    return fib(n - 1) + fib(n - 2)\n\nfn main():\n    print(fib(10))\n";
    let mut state: u64 = 0xdead_beef_cafe_f00d;
    let mut rnd = move || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        (state >> 33) as usize
    };
    let bytes = base.as_bytes();
    for i in 0..40 {
        let mut mutated: Vec<u8> = bytes.to_vec();
        let pos = rnd() % mutated.len();
        mutated[pos] = (rnd() % 128) as u8;
        if i % 3 == 0 {
            mutated.truncate(rnd() % mutated.len().max(1));
        }
        let src = String::from_utf8_lossy(&mutated).to_string();
        let out = run_src(&format!("fuzz{}", i), &src, "run");
        let stderr = String::from_utf8_lossy(&out.stderr).to_string();
        assert!(
            !stderr.contains("panicked"),
            "mutation {} panicked: {}",
            i,
            stderr
        );
    }
}

#[test]
fn build_cache_incremental_and_clean() {
    let main = "import util\n\nfn main():\n    print(util_double(21))\n";
    let util = "fn util_double(n: Int) -> Int:\n    return n * 2\n";
    let (out, dir) = run_files(
        "build1",
        &[("main.quand", main), ("util.quand", util)],
        &["build", "{MAIN}"],
    );
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(stdout.contains("cold"), "stdout: {}", stdout);
    let bundle = dir.join("main.qbuild");
    assert!(bundle.exists(), "bundle not written");
    // run the bundle
    let r1 = Command::new(quand())
        .arg("run")
        .arg(&bundle)
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        r1.status.success(),
        "bundle run stderr: {}",
        String::from_utf8_lossy(&r1.stderr)
    );
    assert_eq!(String::from_utf8(r1.stdout).unwrap().trim(), "42");
    // second build: cache hit
    let b2 = Command::new(quand())
        .arg("build")
        .arg(dir.join("main.quand"))
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        b2.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&b2.stderr)
    );
    assert!(String::from_utf8_lossy(&b2.stdout).contains("cache hit"));
    // change one module -> incremental rebuild, new behaviour
    std::fs::write(
        dir.join("util.quand"),
        "fn util_double(n: Int) -> Int:\n    return n * 3\n",
    )
    .unwrap();
    let b3 = Command::new(quand())
        .arg("build")
        .arg(dir.join("main.quand"))
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        b3.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&b3.stderr)
    );
    let s3 = String::from_utf8_lossy(&b3.stdout).to_string();
    assert!(s3.contains("incremental"), "stdout: {}", s3);
    let r2 = Command::new(quand())
        .arg("run")
        .arg(&bundle)
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(String::from_utf8(r2.stdout).unwrap().trim(), "63");
    // tampered cache bundle is not trusted: corrupt cached bundle -> rebuild not hit
    let manifest_text = std::fs::read_to_string(dir.join(".quand-cache/manifest.txt")).unwrap();
    let bundle_name = manifest_text
        .lines()
        .find_map(|l| l.strip_prefix("bundle "))
        .and_then(|r| r.split_whitespace().next())
        .expect("bundle entry in manifest")
        .to_string();
    std::fs::write(dir.join(".quand-cache").join(&bundle_name), "tampered").unwrap();
    let b4 = Command::new(quand())
        .arg("build")
        .arg(dir.join("main.quand"))
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(b4.status.success());
    assert!(
        !String::from_utf8_lossy(&b4.stdout).contains("cache hit"),
        "tampered cache was trusted"
    );
    // clean removes cache
    let c1 = Command::new(quand())
        .arg("clean")
        .arg(dir.join("main.quand"))
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(c1.status.success());
    assert!(!dir.join(".quand-cache").exists());
    // profile release separate cache key
    let b5 = Command::new(quand())
        .args(["build", "--profile", "release"])
        .arg(dir.join("main.quand"))
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        b5.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&b5.stderr)
    );
    assert!(String::from_utf8_lossy(&b5.stdout).contains("cold"));
}

fn run_backend(name: &str, src: &str, backend: &str, extra: &[&str]) -> Output {
    let dir = std::env::temp_dir().join(format!("quand-parity-{}-{}", std::process::id(), name));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("prog.quand");
    std::fs::write(&path, src).unwrap();
    let mut cmd = Command::new(quand());
    cmd.arg("run");
    if !backend.is_empty() {
        cmd.args(["--backend", backend]);
    }
    cmd.args(extra).arg(&path).current_dir(&dir);
    cmd.output().unwrap()
}

#[test]
fn parity_three_backends_agree() {
    let cases: &[(&str, &str, &str)] = &[
        ("arith", "fn main():\n    print(2 + 3 * 4 - 10 / 3)\n    print(17 % 5)\n    print(0 - 5 * 2)\n", "11\n2\n-10\n"),
        ("fact", "fn fact(n: Int) -> Int:\n    if n <= 1:\n        return 1\n    return n * fact(n - 1)\n\nfn main():\n    print(fact(10))\n", "3628800\n"),
        ("loop", "fn main():\n    mut s: Int = 0\n    mut i: Int = 1\n    while i <= 100:\n        s = s + i\n        i = i + 1\n    print(s)\n", "5050\n"),
        ("branches", "fn cls(n: Int) -> Int:\n    if n < 0:\n        return 1\n    elif n == 0:\n        return 2\n    else:\n        return 3\n\nfn main():\n    print(cls(0 - 7))\n    print(cls(0))\n    print(cls(9))\n", "1\n2\n3\n"),
        ("bools", "fn main():\n    print(true and not false)\n    print(1 < 2 and 3 >= 3)\n    print(false or 5 == 6)\n", "true\ntrue\nfalse\n"),
        ("shortcircuit", "fn boom() -> Bool:\n    print(1 / 0)\n    return true\n\nfn main():\n    print(false and boom())\n    print(true or boom())\n", "false\ntrue\n"),
        ("shadow", "fn main():\n    let x: Int = 1\n    if true:\n        let x: Int = 2\n        print(x)\n    print(x)\n", "2\n1\n"),
        ("fib15", "fn fib(n: Int) -> Int:\n    if n < 2:\n        return n\n    return fib(n - 1) + fib(n - 2)\n\nfn main():\n    print(fib(15))\n", "610\n"),
        ("nested_calls", "fn a(x: Int) -> Int:\n    return x * 2 + 1\n\nfn main():\n    print(a(a(a(1))))\n", "15\n"),
    ];
    for (name, src, expected) in cases {
        for backend in ["", "irinterp", "native"] {
            let out = run_backend(
                &format!(
                    "{}-{}",
                    name,
                    if backend.is_empty() {
                        "interp"
                    } else {
                        backend
                    }
                ),
                src,
                backend,
                &[],
            );
            assert!(
                out.status.success(),
                "{} backend={} stderr: {}",
                name,
                backend,
                String::from_utf8_lossy(&out.stderr)
            );
            assert_eq!(
                String::from_utf8(out.stdout).unwrap(),
                *expected,
                "{} backend={}",
                name,
                backend
            );
        }
        // native without optimization must agree too
        let out = run_backend(&format!("{}-noopt", name), src, "native", &["--no-opt"]);
        assert!(
            out.status.success(),
            "{} no-opt stderr: {}",
            name,
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(
            String::from_utf8(out.stdout).unwrap(),
            *expected,
            "{} no-opt",
            name
        );
    }
}

#[test]
fn parity_runtime_errors_exit_nonzero_everywhere() {
    let ovf = "fn main():\n    print(9223372036854775807 + 1)\n";
    for backend in ["", "irinterp", "native"] {
        let out = run_backend(
            &format!(
                "ovf-{}",
                if backend.is_empty() {
                    "interp"
                } else {
                    backend
                }
            ),
            ovf,
            backend,
            &[],
        );
        assert!(
            !out.status.success(),
            "overflow backend={} unexpectedly succeeded",
            backend
        );
    }
    let dz = "fn main():\n    print(1 / 0)\n";
    for backend in ["", "irinterp", "native"] {
        let out = run_backend(
            &format!(
                "dz-{}",
                if backend.is_empty() {
                    "interp"
                } else {
                    backend
                }
            ),
            dz,
            backend,
            &[],
        );
        assert!(
            !out.status.success(),
            "divzero backend={} unexpectedly succeeded",
            backend
        );
        assert!(!String::from_utf8_lossy(&out.stderr).contains("panicked"));
    }
}

#[test]
fn native_rejects_unsupported_features_explicitly() {
    let src = "fn main():\n    let s: String = \"hi\"\n    print(s)\n";
    let out = run_backend("unsupported", src, "native", &[]);
    assert!(!out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("unsupported in native backend"),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn build_native_executable_and_cache_separation() {
    let main = "fn fib(n: Int) -> Int:\n    if n < 2:\n        return n\n    return fib(n - 1) + fib(n - 2)\n\nfn main():\n    print(fib(20))\n";
    let (out, dir) = run_files(
        "nativebuild",
        &[("main.quand", main)],
        &["build", "--backend", "native", "{MAIN}"],
    );
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let exe = dir.join("main.exe");
    assert!(exe.exists(), "native exe not produced");
    let run = Command::new(&exe).current_dir(&dir).output().unwrap();
    assert!(run.status.success());
    assert_eq!(String::from_utf8(run.stdout).unwrap().trim(), "6765");
    // second native build -> cache hit
    let b2 = Command::new(quand())
        .args(["build", "--backend", "native"])
        .arg(dir.join("main.quand"))
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        b2.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&b2.stderr)
    );
    assert!(String::from_utf8_lossy(&b2.stdout).contains("cache hit"));
    // interpreter build is separate artifact
    let b3 = Command::new(quand())
        .args(["build", "--backend", "interpreter"])
        .arg(dir.join("main.quand"))
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        b3.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&b3.stderr)
    );
    assert!(
        dir.join("main.qbuild").exists(),
        "interpreter bundle missing"
    );
}

#[test]
fn sdk_info_command() {
    let out = Command::new(quand())
        .args(["sdk", "info"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let s = String::from_utf8(out.stdout).unwrap();
    assert!(s.contains("quand 0.2.0"), "stdout: {}", s);
    assert!(s.contains("compiler:"), "stdout: {}", s);
    assert!(s.contains(".qd"), "stdout: {}", s);
    let bad = Command::new(quand())
        .args(["sdk", "bogus"])
        .output()
        .unwrap();
    assert!(
        !bad.status.success(),
        "unimplemented sdk subcommand must fail"
    );
}

fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(bytes);
    format!("{:x}", h.finalize())
}

fn make_fake_sdk(dir: &std::path::Path, version: &str) -> std::path::PathBuf {
    use std::io::Write;
    let sdk = dir.join(format!("sdk-{}", version));
    std::fs::create_dir_all(sdk.join("bin")).unwrap();
    let bin = sdk.join("bin").join("quand.exe");
    std::fs::write(&bin, b"fake-quand-binary").unwrap();
    let bin_hash = sha256_hex(b"fake-quand-binary");
    let manifest = format!(
        "{{\"name\":\"quand-sdk\",\"cli_version\":\"{}\",\"compiler_version\":\"qc-test\",\"platform\":\"test\",\"bin\":{{\"path\":\"bin/quand.exe\",\"sha256\":\"{}\"}}}}",
        version, bin_hash
    );
    std::fs::write(sdk.join("sdk-manifest.json"), &manifest).unwrap();
    let m_hash = sha256_hex(manifest.as_bytes());
    let mut checks = format!("{}  bin/quand.exe\n", bin_hash);
    checks.push_str(&format!("{}  sdk-manifest.json\n", m_hash));
    let mut f = std::fs::File::create(sdk.join("checksums.sha256")).unwrap();
    f.write_all(checks.as_bytes()).unwrap();
    sdk
}

fn quand_env(
    args: &[&str],
    home: &std::path::Path,
    path_extra: Option<&std::path::Path>,
) -> Output {
    let mut cmd = Command::new(quand());
    cmd.args(args).env("QUAND_HOME", home);
    let trust_file = home.with_file_name("trust-dev.txt");
    if trust_file.exists() {
        cmd.env("QUAND_TRUST_ROOT_FILE", &trust_file);
    }
    if let Some(extra) = path_extra {
        let sep = if cfg!(windows) { ";" } else { ":" };
        let cur = std::env::var("PATH").unwrap_or_default();
        cmd.env("PATH", format!("{}{}{}", extra.display(), sep, cur));
    }
    cmd.output().unwrap()
}

#[test]
fn sdk_offline_install_list_use_doctor_uninstall() {
    let base = std::env::temp_dir().join(format!("quand-sdk-e2e-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let root = base.join("home");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("keep.txt"), "user file").unwrap();

    let bare = quand_env(&["install"], &root, None);
    assert!(!bare.status.success());
    assert!(String::from_utf8_lossy(&bare.stderr).contains("no official release channel"));

    let sdk1 = make_fake_sdk(&base, "1.2.3");
    let out = quand_env(&["install", "--from", sdk1.to_str().unwrap()], &root, None);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("installed SDK 1.2.3"));

    let sdk2 = make_fake_sdk(&base, "1.2.4");
    let out = quand_env(&["install", "--from", sdk2.to_str().unwrap()], &root, None);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let out = quand_env(&["list"], &root, None);
    let s = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(s.contains("1.2.3"), "list: {}", s);
    assert!(s.contains("1.2.4 (active)"), "list: {}", s);

    let out = quand_env(&["use", "1.2.3"], &root, None);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    // developer trust file so `doctor` can pass its trust-root check
    std::fs::write(
        base.join("trust-dev.txt"),
        format!("test-key:{}ab\n", "ab".repeat(31)),
    )
    .unwrap();
    let bin_dir = root.join("versions").join("1.2.3").join("bin");
    let out = quand_env(&["doctor"], &root, Some(&bin_dir));
    assert!(
        out.status.success(),
        "doctor: {}",
        String::from_utf8_lossy(&out.stdout)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("binary integrity"));

    let out = quand_env(&["uninstall", "1.2.3"], &root, None);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        root.join("keep.txt").exists(),
        "unrelated user file removed!"
    );
    let out = quand_env(&["list"], &root, None);
    let s = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(!s.contains("1.2.3"), "list after uninstall: {}", s);
    assert!(s.contains("1.2.4"), "list after uninstall: {}", s);

    let out = quand_env(&["uninstall", "../evil"], &root, None);
    assert!(!out.status.success(), "traversal uninstall must fail");
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn trust_status_reports_configuration_honestly() {
    let out = Command::new(quand())
        .args(["trust", "status"])
        .env_remove("QUAND_TRUST_ROOT_FILE")
        .output()
        .unwrap();
    assert!(out.status.success());
    let s = String::from_utf8(out.stdout).unwrap();
    assert!(s.contains("Root of Trust"), "stdout: {}", s);
    assert!(s.contains("NOT CONFIGURED"), "stdout: {}", s);
    assert!(s.contains("Production roots    : 0"), "stdout: {}", s);
}

#[test]
fn sdk_concurrent_installs_are_consistent() {
    let base = std::env::temp_dir().join(format!("quand-sdk-conc-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let root = base.join("home");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("keep.txt"), "user file").unwrap();
    let sdk_a = make_fake_sdk(&base, "2.0.0");
    let sdk_b = make_fake_sdk(&base, "2.0.1");
    let mut handles = Vec::new();
    for sdk in [sdk_a, sdk_b] {
        let root_c = root.clone();
        handles.push(std::thread::spawn(move || {
            Command::new(quand())
                .args(["install", "--from", sdk.to_str().unwrap()])
                .env("QUAND_HOME", &root_c)
                .output()
                .unwrap()
        }));
    }
    for h in handles {
        let out = h.join().unwrap();
        assert!(
            out.status.success(),
            "concurrent install stderr: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let out = quand_env(&["list"], &root, None);
    let s = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(s.contains("2.0.0") && s.contains("2.0.1"), "list: {}", s);
    assert!(root.join("keep.txt").exists());
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn trust_verify_and_delegated_official_install() {
    use ed25519_dalek::{Signer, SigningKey};
    let base = std::env::temp_dir().join(format!("quand-trust-e2e-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let root = base.join("home");
    std::fs::create_dir_all(&root).unwrap();

    let root_sk = SigningKey::from_bytes(&[7u8; 32]);
    let rel_sk = SigningKey::from_bytes(&[11u8; 32]);
    let hex = |b: &[u8]| b.iter().map(|x| format!("{:02x}", x)).collect::<String>();
    std::fs::write(
        base.join("trust-dev.txt"),
        format!("root-test:{}\n", hex(&root_sk.verifying_key().to_bytes())),
    )
    .unwrap();

    // delegated trust metadata signed by root
    let meta_payload = format!(
        "schema_version=1\nmetadata_version=1\nexpires_at=4102444800\nmin_release_sequence=1\nkey_id=root-test\nsignature_algorithm=ed25519\nkey=rel-test:{}:0:inf\n",
        hex(&rel_sk.verifying_key().to_bytes())
    );
    let meta_sig = root_sk.sign(meta_payload.as_bytes());
    let meta_text = format!("{}signature={}\n", meta_payload, hex(&meta_sig.to_bytes()));
    let meta_path = base.join("trust-metadata.txt");
    std::fs::write(&meta_path, &meta_text).unwrap();

    // SDK package (real fake-sdk layout from helper)
    let sdk = make_fake_sdk(&base, "3.0.0");
    let bin_path = sdk.join("bin").join("quand.exe");
    let artifact = std::fs::read(&bin_path).unwrap();
    let payload = format!(
        "schema_version=1\nproduct=quand-sdk\nrelease_version=3.0.0\nrelease_channel=stable\nrelease_sequence=7\npublished_at=0\nexpires_at=4102444800\nminimum_bootstrap_version=0.2.0\nplatform=test\narchitecture=x86_64\nartifact_name=quand.exe\nartifact_size={}\nartifact_sha256={}\nartifact_url=https://example.invalid/quand.exe\nkey_id=rel-test\nsignature_algorithm=ed25519\n",
        artifact.len(),
        sha256_hex(&artifact)
    );
    let sig = rel_sk.sign(payload.as_bytes());
    let manifest_text = format!("{}signature={}\n", payload, hex(&sig.to_bytes()));
    let manifest_path = base.join("release-manifest.txt");
    std::fs::write(&manifest_path, &manifest_text).unwrap();

    let out = quand_env(
        &[
            "trust",
            "verify",
            manifest_path.to_str().unwrap(),
            bin_path.to_str().unwrap(),
            "--trust-metadata",
            meta_path.to_str().unwrap(),
        ],
        &root,
        None,
    );
    assert!(
        out.status.success(),
        "trust verify stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("TRUSTED_SIGNER_VERIFIED"));

    // tampered artifact must fail verification
    let bad_bin = base.join("bad.exe");
    std::fs::write(&bad_bin, b"tampered").unwrap();
    let out = quand_env(
        &[
            "trust",
            "verify",
            manifest_path.to_str().unwrap(),
            bad_bin.to_str().unwrap(),
            "--trust-metadata",
            meta_path.to_str().unwrap(),
        ],
        &root,
        None,
    );
    assert!(!out.status.success(), "tampered artifact must be rejected");

    // official install through the delegation chain
    let out = quand_env(
        &[
            "install",
            "--from",
            sdk.to_str().unwrap(),
            "--manifest",
            manifest_path.to_str().unwrap(),
            "--trust-metadata",
            meta_path.to_str().unwrap(),
        ],
        &root,
        None,
    );
    assert!(
        out.status.success(),
        "install stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("signature verified"));
    let state = std::fs::read_to_string(root.join("trust-state.txt")).unwrap();
    assert!(state.contains("highest_sequence=7"), "state: {}", state);
    assert!(state.contains("metadata_version=1"), "state: {}", state);
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn sdk_subcommands_version_path_list_verify() {
    let base = std::env::temp_dir().join(format!("quand-sdkcmd-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let root = base.join("home");
    let sdk = make_fake_sdk(&base, "4.0.0");
    let out = quand_env(&["install", "--from", sdk.to_str().unwrap()], &root, None);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let out = quand_env(&["sdk", "version"], &root, None);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("quand 0.2.0"));

    let out = quand_env(&["sdk", "path"], &root, None);
    let s = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(s.contains("4.0.0"), "path: {}", s);

    let out = quand_env(&["sdk", "list"], &root, None);
    assert!(String::from_utf8_lossy(&out.stdout).contains("4.0.0 (active)"));

    let out = quand_env(&["sdk", "verify", sdk.to_str().unwrap()], &root, None);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("verified"));

    let out = quand_env(&["sdk", "verify", base.to_str().unwrap()], &root, None);
    assert!(
        !out.status.success(),
        "non-package dir must fail sdk verify"
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn sdk_install_from_url_local_server() {
    use ed25519_dalek::{Signer, SigningKey};
    use std::io::{Read as IoRead, Write as IoWrite};
    use std::net::TcpListener;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    let base = std::env::temp_dir().join(format!("quand-url-e2e-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let hex = |b: &[u8]| b.iter().map(|x| format!("{:02x}", x)).collect::<String>();
    let root_sk = SigningKey::from_bytes(&[7u8; 32]);
    let rel_sk = SigningKey::from_bytes(&[11u8; 32]);
    std::fs::write(
        base.join("trust-dev.txt"),
        format!("root-test:{}\n", hex(&root_sk.verifying_key().to_bytes())),
    )
    .unwrap();

    let artifact = std::fs::read(quand()).unwrap();
    let meta_payload = format!(
        "schema_version=1\nmetadata_version=1\nexpires_at=4102444800\nmin_release_sequence=1\nkey_id=root-test\nsignature_algorithm=ed25519\nkey=rel-test:{}:0:inf\n",
        hex(&rel_sk.verifying_key().to_bytes())
    );
    let meta_text = format!(
        "{}signature={}\n",
        meta_payload,
        hex(&root_sk.sign(meta_payload.as_bytes()).to_bytes())
    );
    let payload = format!(
        "schema_version=1\nproduct=quand-sdk\nrelease_version=3.0.0\nrelease_channel=stable\nrelease_sequence=5\npublished_at=0\nexpires_at=4102444800\nminimum_bootstrap_version=0.1.0\nplatform={}\narchitecture={}\nartifact_name=quand.exe\nartifact_size={}\nartifact_sha256={}\nartifact_url=quand.exe\nkey_id=rel-test\nsignature_algorithm=ed25519\n",
        std::env::consts::OS,
        std::env::consts::ARCH,
        artifact.len(),
        sha256_hex(&artifact)
    );
    let manifest_text = format!(
        "{}signature={}\n",
        payload,
        hex(&rel_sk.sign(payload.as_bytes()).to_bytes())
    );

    let routes: Vec<(String, Vec<u8>)> = vec![
        ("/trust-metadata.txt".into(), meta_text.clone().into_bytes()),
        (
            "/release-manifest.txt".into(),
            manifest_text.clone().into_bytes(),
        ),
        ("/quand.exe".into(), artifact.clone()),
    ];
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    listener.set_nonblocking(true).unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    let stop_c = stop.clone();
    let server = std::thread::spawn(move || {
        while !stop_c.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let _ = stream.set_nonblocking(false);
                    let mut raw = Vec::new();
                    let mut buf = [0u8; 4096];
                    loop {
                        match stream.read(&mut buf) {
                            Ok(0) => break,
                            Ok(n) => {
                                raw.extend_from_slice(&buf[..n]);
                                if raw.windows(4).any(|w| w == b"\r\n\r\n") {
                                    break;
                                }
                            }
                            Err(_) => break,
                        }
                    }
                    let req = String::from_utf8_lossy(&raw).to_string();
                    let path = req
                        .split_whitespace()
                        .nth(1)
                        .unwrap_or("/")
                        .split('?')
                        .next()
                        .unwrap_or("/")
                        .to_string();
                    let (code, body) = match routes.iter().find(|(p, _)| *p == path) {
                        Some((_, b)) => ("200 OK", b.clone()),
                        None => ("404 Not Found", b"not found".to_vec()),
                    };
                    let _ = write!(
                        stream,
                        "HTTP/1.1 {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        code,
                        body.len()
                    );
                    let _ = stream.write_all(&body);
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(std::time::Duration::from_millis(20));
                }
                Err(_) => break,
            }
        }
    });

    let root_home = base.join("home");
    let url = format!("http://127.0.0.1:{}/", port);
    let out = quand_env(&["install", "--url", &url], &root_home, None);
    stop.store(true, Ordering::SeqCst);
    let _ = server.join();
    assert!(
        out.status.success(),
        "url install stderr: {} stdout: {}",
        String::from_utf8_lossy(&out.stderr),
        String::from_utf8_lossy(&out.stdout)
    );
    let installed_bin = root_home
        .join("versions")
        .join("3.0.0")
        .join("bin")
        .join(if cfg!(windows) { "quand.exe" } else { "quand" });
    assert!(installed_bin.is_file(), "installed binary missing");
    let run = Command::new(&installed_bin)
        .args(["sdk", "info"])
        .output()
        .unwrap();
    assert!(run.status.success(), "installed binary cannot run");
    let state = std::fs::read_to_string(root_home.join("trust-state.txt")).unwrap();
    assert!(state.contains("highest_sequence=5"), "state: {}", state);
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn sdk_install_from_zip_offline() {
    use std::io::Write as _;
    let base = std::env::temp_dir().join(format!("quand-zip-e2e-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let root = base.join("home");
    let bin_bytes = b"fake-quand-binary";
    let bin_hash = sha256_hex(bin_bytes);
    let manifest = format!(
        "{{\"name\":\"quand-sdk\",\"cli_version\":\"7.0.0\",\"compiler_version\":\"qc\",\"platform\":\"test\",\"git_commit\":\"zip\",\"bin\":{{\"path\":\"bin/quand.exe\",\"sha256\":\"{}\"}}}}",
        bin_hash
    );
    let m_hash = sha256_hex(manifest.as_bytes());
    let checks = format!(
        "{}  bin/quand.exe\n{}  sdk-manifest.json\n",
        bin_hash, m_hash
    );
    let mut buf = Vec::new();
    {
        let cur = std::io::Cursor::new(&mut buf);
        let mut zw = zip::ZipWriter::new(cur);
        let opts = zip::write::SimpleFileOptions::default();
        zw.start_file("bin/quand.exe", opts).unwrap();
        zw.write_all(bin_bytes).unwrap();
        zw.start_file("sdk-manifest.json", opts).unwrap();
        zw.write_all(manifest.as_bytes()).unwrap();
        zw.start_file("checksums.sha256", opts).unwrap();
        zw.write_all(checks.as_bytes()).unwrap();
        zw.finish().unwrap();
    }
    let zip_path = base.join("sdk.zip");
    std::fs::write(&zip_path, &buf).unwrap();
    let out = quand_env(
        &["install", "--from-zip", zip_path.to_str().unwrap()],
        &root,
        None,
    );
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("installed SDK 7.0.0"));
    assert!(root.join("versions/7.0.0/bin/quand.exe").is_file());

    // traversal entries are rejected
    let mut bad = Vec::new();
    {
        let cur = std::io::Cursor::new(&mut bad);
        let mut zw = zip::ZipWriter::new(cur);
        let opts = zip::write::SimpleFileOptions::default();
        zw.start_file("../evil.txt", opts).unwrap();
        zw.write_all(b"x").unwrap();
        zw.finish().unwrap();
    }
    let bad_path = base.join("bad.zip");
    std::fs::write(&bad_path, &bad).unwrap();
    let out = quand_env(
        &["install", "--from-zip", bad_path.to_str().unwrap()],
        &root,
        None,
    );
    assert!(!out.status.success(), "traversal ZIP must be rejected");
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn bootstrap_clean_env_installs_and_runs() {
    let base = std::env::temp_dir().join(format!("quand-bootstrap-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let root = base.join("home");
    // fake SDK whose bin is the real quand binary bytes
    let sdk = base.join("sdk");
    std::fs::create_dir_all(sdk.join("bin")).unwrap();
    let real = std::fs::read(quand()).unwrap();
    let bin_name = if cfg!(windows) { "quand.exe" } else { "quand" };
    std::fs::write(sdk.join("bin").join(bin_name), &real).unwrap();
    let bin_hash = sha256_hex(&real);
    let manifest = format!(
        "{{\"name\":\"quand-sdk\",\"cli_version\":\"8.0.0\",\"compiler_version\":\"qc\",\"platform\":\"test\",\"git_commit\":\"boot\",\"bin\":{{\"path\":\"bin/{}\",\"sha256\":\"{}\"}}}}",
        bin_name, bin_hash
    );
    std::fs::write(sdk.join("sdk-manifest.json"), &manifest).unwrap();
    let m_hash = sha256_hex(manifest.as_bytes());
    std::fs::write(
        sdk.join("checksums.sha256"),
        format!(
            "{}  bin/{}\n{}  sdk-manifest.json\n",
            bin_hash, bin_name, m_hash
        ),
    )
    .unwrap();

    // clean environment: no PATH, no QUAND_HOME preset, no cargo vars
    let out = Command::new(quand())
        .env_clear()
        .env("QUAND_HOME", &root)
        .args(["install", "--from", sdk.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let installed = root
        .join("versions")
        .join("8.0.0")
        .join("bin")
        .join(bin_name);
    let run = Command::new(&installed)
        .env_clear()
        .args(["sdk", "info"])
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "installed binary env_clear run failed"
    );
    assert!(String::from_utf8_lossy(&run.stdout).contains("quand 0.2.0"));
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn new_library_template_generates_lib_qd() {
    let (out, dir) = run_files("newlib", &[], &["new", "mylib", "--template", "library"]);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(dir.join("mylib/lib.qd").exists());
    assert!(!dir.join("mylib/main.qd").exists());
    let check = Command::new(quand())
        .arg("check")
        .arg(dir.join("mylib/lib.qd"))
        .output()
        .unwrap();
    assert!(
        check.status.success(),
        "lib check stderr: {}",
        String::from_utf8_lossy(&check.stderr)
    );
}

#[cfg(windows)]
#[test]
fn packager_relative_outdir_produces_installable_sdk() {
    // Regression: package-sdk.ps1 with a RELATIVE -OutDir used to corrupt
    // checksums.sha256 relative paths (absolute FullName stripped by the
    // relative length). The installer fail-closed on it; the packager now
    // normalizes OutDir to an absolute path.
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let out_rel = repo.join("dist").join("packager-regression-test");
    let _ = std::fs::remove_dir_all(&out_rel);
    let script = repo.join("scripts").join("package-sdk.ps1");
    let out = Command::new("powershell")
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
            script.to_str().unwrap(),
            "-OutDir",
            "dist\\packager-regression-test",
        ])
        .current_dir(repo)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "packager failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let bin = out_rel.join("bin").join("quand.exe");
    assert!(bin.is_file(), "packaged binary missing");
    let home = std::env::temp_dir().join(format!("quand-pkgreg-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    let inst = Command::new(&bin)
        .args(["install", "--from", out_rel.to_str().unwrap()])
        .env("QUAND_HOME", &home)
        .output()
        .unwrap();
    assert!(
        inst.status.success(),
        "install from relative-outdir package failed: {}",
        String::from_utf8_lossy(&inst.stderr)
    );
    let _ = std::fs::remove_dir_all(&out_rel);
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn reinstall_same_version_rejected_active_unchanged() {
    let base = std::env::temp_dir().join(format!("quand-reinstall-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let root = base.join("home");
    let sdk = make_fake_sdk(&base, "6.0.0");
    let out1 = quand_env(&["install", "--from", sdk.to_str().unwrap()], &root, None);
    assert!(
        out1.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out1.stderr)
    );
    let out2 = quand_env(&["install", "--from", sdk.to_str().unwrap()], &root, None);
    assert!(
        !out2.status.success(),
        "reinstalling same version must fail"
    );
    assert!(String::from_utf8_lossy(&out2.stderr).contains("already installed"));
    let list = quand_env(&["list"], &root, None);
    let s = String::from_utf8_lossy(&list.stdout).to_string();
    assert!(
        s.contains("6.0.0 (active)"),
        "active changed after failed reinstall: {}",
        s
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn zip_corrupted_and_stale_staging_rejected_or_cleaned() {
    use std::io::Write as _;
    let base = std::env::temp_dir().join(format!("quand-adv-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let root = base.join("home");
    std::fs::create_dir_all(root.join(".staging-999-junk")).unwrap();
    std::fs::write(root.join(".staging-999-junk/junk.txt"), "x").unwrap();

    // corrupted (truncated) zip must fail without installing anything
    let mut buf = Vec::new();
    {
        let cur = std::io::Cursor::new(&mut buf);
        let mut zw = zip::ZipWriter::new(cur);
        zw.start_file("bin/quand.exe", zip::write::SimpleFileOptions::default())
            .unwrap();
        zw.write_all(b"hello").unwrap();
        zw.finish().unwrap();
    }
    buf.truncate(20);
    let bad = base.join("corrupt.zip");
    std::fs::write(&bad, &buf).unwrap();
    let out = quand_env(
        &["install", "--from-zip", bad.to_str().unwrap()],
        &root,
        None,
    );
    assert!(!out.status.success(), "corrupted ZIP must be rejected");

    // a valid install afterwards succeeds and cleans stale staging
    let sdk = make_fake_sdk(&base, "6.1.0");
    let out = quand_env(&["install", "--from", sdk.to_str().unwrap()], &root, None);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        !root.join(".staging-999-junk").exists(),
        "stale staging not cleaned"
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[cfg(any(windows, target_os = "macos"))]
#[test]
fn zip_case_colliding_entries_rejected() {
    use std::io::Write as _;
    let base = std::env::temp_dir().join(format!("quand-zipcase-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let root = base.join("home");
    let mut buf = Vec::new();
    {
        let cur = std::io::Cursor::new(&mut buf);
        let mut zw = zip::ZipWriter::new(cur);
        let opts = zip::write::SimpleFileOptions::default();
        zw.start_file("Bin/quand.exe", opts).unwrap();
        zw.write_all(b"a").unwrap();
        zw.start_file("bin/quand.exe", opts).unwrap();
        zw.write_all(b"b").unwrap();
        zw.finish().unwrap();
    }
    let zp = base.join("case.zip");
    std::fs::write(&zp, &buf).unwrap();
    let out = quand_env(
        &["install", "--from-zip", zp.to_str().unwrap()],
        &root,
        None,
    );
    assert!(
        !out.status.success(),
        "case-colliding entries must be rejected"
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[cfg(windows)]
#[test]
fn certify_quick_produces_valid_report_schema() {
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let out_dir = std::env::temp_dir().join(format!("quand-cert-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out_dir);
    let script = repo.join("scripts").join("certify.ps1");
    let out = Command::new("powershell")
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
            script.to_str().unwrap(),
            "-Quick",
            "-OutDir",
            out_dir.to_str().unwrap(),
        ])
        .current_dir(repo)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "certify -Quick failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let json = std::fs::read_to_string(out_dir.join("certification-report.json")).unwrap();
    assert!(
        json.contains("\"schema_version\":  1") || json.contains("\"schema_version\": 1"),
        "schema missing: {}",
        &json[..200.min(json.len())]
    );
    assert!(json.contains("\"overall_status\""), "overall missing");
    assert!(
        json.contains("reproducibility"),
        "reproducibility field missing"
    );
    assert!(
        json.contains("crash_recovery"),
        "crash_recovery field missing"
    );
    assert!(json.contains("attestation"), "attestation field missing");
    assert!(
        json.contains("working_tree_clean"),
        "working_tree_clean missing"
    );
    assert!(json.contains("source_identity"), "source_identity missing");
    assert!(json.contains("\"external_blockers\""), "blockers missing");
    let _ = std::fs::remove_dir_all(&out_dir);
}

#[cfg(windows)]
const STALE_OLD_RUN: &str = "11111111-1111-1111-1111-111111111111";

#[cfg(windows)]
fn plant_stale_report(dir: &std::path::Path) {
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(
        dir.join("certification-report.json"),
        format!(
            "{{\"schema_version\": 1, \"run_id\": \"{STALE_OLD_RUN}\", \"overall_status\": \"PASS\"}}"
        ),
    )
    .unwrap();
}

#[cfg(windows)]
fn extract_json_string(json: &str, field: &str) -> Option<String> {
    let key = format!("\"{field}\"");
    let at = json.find(&key)? + key.len();
    let rest = &json[at..];
    let start = rest.find('"')? + 1;
    let end = rest[start..].find('"')? + start;
    Some(rest[start..end].to_string())
}

#[cfg(windows)]
fn run_certify_quick(
    script: &std::path::Path,
    cwd: &std::path::Path,
    out_dir: &std::path::Path,
) -> std::process::Output {
    Command::new("powershell")
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
            script.to_str().unwrap(),
            "-Quick",
            "-OutDir",
            out_dir.to_str().unwrap(),
        ])
        .current_dir(cwd)
        .output()
        .unwrap()
}

#[cfg(windows)]
fn stale_files_containing(dir: &std::path::Path, needle: &str) -> Vec<std::path::PathBuf> {
    std::fs::read_dir(dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            p.file_name().unwrap().to_string_lossy().contains("stale-")
                && std::fs::read_to_string(p)
                    .map(|s| s.contains(needle))
                    .unwrap_or(false)
        })
        .collect()
}

#[cfg(windows)]
#[test]
fn certify_reused_outdir_quarantines_stale_and_publishes_fresh_run() {
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let base = std::env::temp_dir().join(format!("quand-stale-reused-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let out_dir = base.join("out");
    plant_stale_report(&out_dir);
    let out = run_certify_quick(&repo.join("scripts").join("certify.ps1"), repo, &out_dir);
    assert!(
        out.status.success(),
        "certify -Quick reused failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let json = std::fs::read_to_string(out_dir.join("certification-report.json")).unwrap();
    assert!(json.trim_end().ends_with('}'), "report truncated/torn");
    let new_run = extract_json_string(&json, "run_id").expect("new report has run_id");
    assert_ne!(new_run, STALE_OLD_RUN, "stale run_id published as fresh");
    assert!(
        json.contains("PASS"),
        "fresh report overall not PASS: {json}"
    );
    let stale = stale_files_containing(&out_dir, STALE_OLD_RUN);
    assert_eq!(
        stale.len(),
        1,
        "expected exactly one quarantined stale report"
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[cfg(windows)]
#[test]
fn certify_invalid_git_reused_outdir_leaves_no_canonical_report() {
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let base = std::env::temp_dir().join(format!("quand-stale-nogit-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let fake_root = base.join("notrepo");
    std::fs::create_dir_all(fake_root.join("scripts")).unwrap();
    std::fs::copy(
        repo.join("scripts").join("certify.ps1"),
        fake_root.join("scripts").join("certify.ps1"),
    )
    .unwrap();
    let out_dir = base.join("out");
    plant_stale_report(&out_dir);
    let out = run_certify_quick(
        &fake_root.join("scripts").join("certify.ps1"),
        &fake_root,
        &out_dir,
    );
    assert!(!out.status.success(), "non-git context must fail nonzero");
    assert!(
        !out_dir.join("certification-report.json").exists(),
        "stale canonical report must not survive a failed run"
    );
    let stale = stale_files_containing(&out_dir, STALE_OLD_RUN);
    assert_eq!(
        stale.len(),
        1,
        "stale report must be quarantined, not deleted"
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[cfg(windows)]
#[test]
fn certify_detached_head_reused_outdir_publishes_detached_identity() {
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let base = std::env::temp_dir().join(format!("quand-stale-detached-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let wt = base.join("wt");
    let add = Command::new("git")
        .args([
            "-C",
            repo.to_str().unwrap(),
            "worktree",
            "add",
            "--detach",
            wt.to_str().unwrap(),
            "HEAD",
        ])
        .output()
        .unwrap();
    assert!(
        add.status.success(),
        "git worktree add failed: {}",
        String::from_utf8_lossy(&add.stderr)
    );
    // The worktree checks out committed HEAD; exercise the working-tree script
    // under test by copying it over the committed copy inside the worktree.
    // Create scripts/ first: in a freshly created repository whose HEAD tree
    // may not contain it yet (bootstrap), the copy target parent is absent.
    std::fs::create_dir_all(wt.join("scripts")).unwrap();
    std::fs::copy(
        repo.join("scripts").join("certify.ps1"),
        wt.join("scripts").join("certify.ps1"),
    )
    .unwrap();
    let out_dir = base.join("out");
    plant_stale_report(&out_dir);
    let out = run_certify_quick(&wt.join("scripts").join("certify.ps1"), &wt, &out_dir);
    assert!(
        out.status.success(),
        "detached certify failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let json = std::fs::read_to_string(out_dir.join("certification-report.json")).unwrap();
    assert!(
        json.contains("DETACHED"),
        "branch identity not DETACHED: {json}"
    );
    let new_run = extract_json_string(&json, "run_id").expect("detached report has run_id");
    assert_ne!(new_run, STALE_OLD_RUN);
    assert_eq!(stale_files_containing(&out_dir, STALE_OLD_RUN).len(), 1);
    let _ = Command::new("git")
        .args([
            "-C",
            repo.to_str().unwrap(),
            "worktree",
            "remove",
            "--force",
            wt.to_str().unwrap(),
        ])
        .output();
    let _ = std::fs::remove_dir_all(&base);
}

#[cfg(windows)]
#[test]
fn certify_partial_tmp_report_is_ignored_not_published() {
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let base = std::env::temp_dir().join(format!("quand-stale-partial-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let out_dir = base.join("out");
    std::fs::create_dir_all(&out_dir).unwrap();
    let tmp = out_dir.join("certification-report.json.tmp-deadbeef");
    std::fs::write(&tmp, "{\"schema_version\": 1, \"run_id\": \"partial").unwrap();
    let out = run_certify_quick(&repo.join("scripts").join("certify.ps1"), repo, &out_dir);
    assert!(
        out.status.success(),
        "certify failed with partial tmp present"
    );
    let json = std::fs::read_to_string(out_dir.join("certification-report.json")).unwrap();
    assert!(json.trim_end().ends_with('}'), "canonical report torn");
    assert!(
        !json.contains("partial"),
        "partial tmp content leaked into canonical report"
    );
    assert_eq!(
        std::fs::read_to_string(&tmp).unwrap(),
        "{\"schema_version\": 1, \"run_id\": \"partial",
        "foreign tmp file must be left untouched"
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[cfg(windows)]
#[test]
fn certify_concurrent_runs_same_outdir_never_torn_report() {
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let base = std::env::temp_dir().join(format!("quand-stale-concurrent-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let out_dir = base.join("out");
    plant_stale_report(&out_dir);
    let script = repo.join("scripts").join("certify.ps1");
    let spawn = || {
        Command::new("powershell")
            .args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
                script.to_str().unwrap(),
                "-Quick",
                "-OutDir",
                out_dir.to_str().unwrap(),
            ])
            .current_dir(repo)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap()
    };
    let c1 = spawn();
    let c2 = spawn();
    let o1 = c1.wait_with_output().unwrap();
    let o2 = c2.wait_with_output().unwrap();
    // With the fail-fast per-OutDir lock, exactly one overlapping run wins; the
    // loser exits nonzero with the lock message before touching any report.
    // (If the second spawn lands after the first finished, both may succeed
    // sequentially — then the canonical report is the later run's.)
    let stdout = |o: &std::process::Output| String::from_utf8_lossy(&o.stdout).to_string();
    let winners: Vec<String> = [&o1, &o2]
        .iter()
        .filter(|o| o.status.success())
        .filter_map(|o| {
            let s = stdout(o);
            s.lines()
                .find_map(|l| l.strip_prefix("run_id: "))
                .map(|s| s.trim().to_string())
        })
        .collect();
    assert!(
        !winners.is_empty(),
        "at least one concurrent run must succeed"
    );
    for o in [&o1, &o2] {
        if !o.status.success() {
            assert!(
                stdout(o).contains("refusing concurrent run"),
                "lock loser must fail with the lock message, got: {}",
                stdout(o)
            );
        }
    }
    let json = std::fs::read_to_string(out_dir.join("certification-report.json")).unwrap();
    assert!(
        json.trim_end().ends_with('}'),
        "canonical report torn under concurrency"
    );
    let run = extract_json_string(&json, "run_id").expect("concurrent report has run_id");
    assert_ne!(run, STALE_OLD_RUN, "stale report survived concurrent runs");
    assert!(
        winners.contains(&run),
        "canonical run_id {run} is not a winning run {winners:?}"
    );
    // Any leftover tmp files must be run-unique, never the canonical name.
    for entry in std::fs::read_dir(&out_dir).unwrap().flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        assert!(
            name == "certification-report.json"
                || name == "certification-report.md"
                || name == "certification-report.lock"
                || name.contains(".stale-")
                || name.contains(".tmp-"),
            "unexpected file in shared OutDir: {name}"
        );
    }
    let _ = std::fs::remove_dir_all(&base);
}

#[cfg(windows)]
#[test]
fn certify_concurrent_different_outdirs_both_publish_fresh() {
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let base = std::env::temp_dir().join(format!("quand-stale-diffout-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let script = repo.join("scripts").join("certify.ps1");
    let spawn = |out_dir: &std::path::Path| {
        Command::new("powershell")
            .args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
                script.to_str().unwrap(),
                "-Quick",
                "-OutDir",
                out_dir.to_str().unwrap(),
            ])
            .current_dir(repo)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap()
    };
    let out1 = base.join("out1");
    let out2 = base.join("out2");
    plant_stale_report(&out1);
    plant_stale_report(&out2);
    let c1 = spawn(&out1);
    let c2 = spawn(&out2);
    let o1 = c1.wait_with_output().unwrap();
    let o2 = c2.wait_with_output().unwrap();
    assert!(
        o1.status.success() && o2.status.success(),
        "different OutDirs must not block each other (per-OutDir lock)"
    );
    let j1 = std::fs::read_to_string(out1.join("certification-report.json")).unwrap();
    let j2 = std::fs::read_to_string(out2.join("certification-report.json")).unwrap();
    let r1 = extract_json_string(&j1, "run_id").unwrap();
    let r2 = extract_json_string(&j2, "run_id").unwrap();
    assert_ne!(r1, r2, "each OutDir must publish its own run");
    assert_ne!(r1, STALE_OLD_RUN);
    assert_ne!(r2, STALE_OLD_RUN);
    let _ = std::fs::remove_dir_all(&base);
}

#[cfg(windows)]
#[test]
fn certify_success_vs_failure_shared_outdir_never_stale_canonical() {
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let base = std::env::temp_dir().join(format!("quand-stale-svf-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let fake_root = base.join("notrepo");
    std::fs::create_dir_all(fake_root.join("scripts")).unwrap();
    std::fs::copy(
        repo.join("scripts").join("certify.ps1"),
        fake_root.join("scripts").join("certify.ps1"),
    )
    .unwrap();
    let out_dir = base.join("out");
    plant_stale_report(&out_dir);
    let spawn = |script: &std::path::Path, cwd: &std::path::Path| {
        Command::new("powershell")
            .args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
                script.to_str().unwrap(),
                "-Quick",
                "-OutDir",
                out_dir.to_str().unwrap(),
            ])
            .current_dir(cwd)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap()
    };
    let ca = spawn(&repo.join("scripts").join("certify.ps1"), repo);
    let cb = spawn(&fake_root.join("scripts").join("certify.ps1"), &fake_root);
    let oa = ca.wait_with_output().unwrap();
    let ob = cb.wait_with_output().unwrap();
    assert!(
        !ob.status.success(),
        "invalid-git run must always fail (identity or lock)"
    );
    let canonical = out_dir.join("certification-report.json");
    if canonical.exists() {
        let json = std::fs::read_to_string(&canonical).unwrap();
        let run = extract_json_string(&json, "run_id").expect("canonical has run_id");
        assert_ne!(run, STALE_OLD_RUN, "stale planted report became canonical");
        assert!(json.trim_end().ends_with('}'), "canonical torn");
        let a_out = String::from_utf8_lossy(&oa.stdout).to_string();
        assert!(
            oa.status.success() && a_out.contains(&format!("run_id: {run}")),
            "canonical run {run} is not the successful A run"
        );
    }
    // The planted report is preserved, quarantined, whichever run won the lock.
    assert_eq!(
        stale_files_containing(&out_dir, STALE_OLD_RUN).len(),
        1,
        "planted stale report must be quarantined exactly once"
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[cfg(windows)]
#[test]
fn certify_failure_vs_failure_shared_outdir_no_canonical() {
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let base = std::env::temp_dir().join(format!("quand-stale-fvf-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let fake_root = base.join("notrepo");
    std::fs::create_dir_all(fake_root.join("scripts")).unwrap();
    std::fs::copy(
        repo.join("scripts").join("certify.ps1"),
        fake_root.join("scripts").join("certify.ps1"),
    )
    .unwrap();
    let out_dir = base.join("out");
    plant_stale_report(&out_dir);
    let script = fake_root.join("scripts").join("certify.ps1");
    let spawn = || {
        Command::new("powershell")
            .args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
                script.to_str().unwrap(),
                "-Quick",
                "-OutDir",
                out_dir.to_str().unwrap(),
            ])
            .current_dir(&fake_root)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap()
    };
    let c1 = spawn();
    let c2 = spawn();
    let o1 = c1.wait_with_output().unwrap();
    let o2 = c2.wait_with_output().unwrap();
    assert!(
        !o1.status.success() && !o2.status.success(),
        "both invalid-git runs must fail"
    );
    assert!(
        !out_dir.join("certification-report.json").exists(),
        "failure vs failure must leave no canonical report"
    );
    assert_eq!(
        stale_files_containing(&out_dir, STALE_OLD_RUN).len(),
        1,
        "exactly one lock winner quarantines the planted report"
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[cfg(windows)]
#[test]
fn certify_interruption_after_quarantine_leaves_no_canonical_and_releases_lock() {
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let base = std::env::temp_dir().join(format!("quand-stale-interrupt-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let out_dir = base.join("out");
    plant_stale_report(&out_dir);
    let script = repo.join("scripts").join("certify.ps1");
    // Full mode: long-running stages give a wide kill window after quarantine.
    let mut child = Command::new("powershell")
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
            script.to_str().unwrap(),
            "-OutDir",
            out_dir.to_str().unwrap(),
        ])
        .current_dir(repo)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let mut quarantined = false;
    for _ in 0..300 {
        if !stale_files_containing(&out_dir, STALE_OLD_RUN).is_empty() {
            quarantined = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    assert!(quarantined, "run never quarantined the planted report");
    child.kill().unwrap();
    let _ = child.wait();
    assert!(
        !out_dir.join("certification-report.json").exists(),
        "interrupted run must leave no canonical report"
    );
    // OS released the lock handle on kill: a fresh run in the same OutDir works.
    let out = run_certify_quick(&script, repo, &out_dir);
    assert!(
        out.status.success(),
        "post-kill run deadlocked on stale lock: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let json = std::fs::read_to_string(out_dir.join("certification-report.json")).unwrap();
    let run = extract_json_string(&json, "run_id").unwrap();
    assert_ne!(run, STALE_OLD_RUN);
    let _ = std::fs::remove_dir_all(&base);
}

#[cfg(windows)]
#[test]
fn certify_quick_workspace_cleaned_and_foreign_dir_preserved() {
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let base = std::env::temp_dir().join(format!("quand-ws-clean-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let foreign =
        std::env::temp_dir().join(format!("quand-certify-foreign-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&foreign);
    std::fs::create_dir_all(&foreign).unwrap();
    std::fs::write(foreign.join("keep.txt"), "not yours to delete").unwrap();
    let out_dir = base.join("out");
    let out = run_certify_quick(&repo.join("scripts").join("certify.ps1"), repo, &out_dir);
    assert!(
        out.status.success(),
        "certify -Quick failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let run_id = stdout
        .lines()
        .find_map(|l| l.strip_prefix("run_id: "))
        .expect("certify must print run_id")
        .trim()
        .to_string();
    let own_ws = std::env::temp_dir().join(format!("quand-certify-{run_id}"));
    assert!(
        !own_ws.exists(),
        "own run workspace must be cleaned on success: {own_ws:?}"
    );
    assert_eq!(
        std::fs::read_to_string(foreign.join("keep.txt")).unwrap(),
        "not yours to delete",
        "foreign quand-certify-* directory must be preserved"
    );
    let _ = std::fs::remove_dir_all(&base);
    let _ = std::fs::remove_dir_all(&foreign);
}

#[cfg(windows)]
#[test]
fn certify_interruption_workspace_leftover_is_ignored_not_active() {
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let base = std::env::temp_dir().join(format!("quand-ws-leftover-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let snapshot = || -> std::collections::HashSet<std::path::PathBuf> {
        std::fs::read_dir(std::env::temp_dir())
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with("quand-certify-")
            })
            .collect()
    };
    let before = snapshot();
    let out_dir = base.join("out");
    plant_stale_report(&out_dir);
    let script = repo.join("scripts").join("certify.ps1");
    let mut child = Command::new("powershell")
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
            script.to_str().unwrap(),
            "-OutDir",
            out_dir.to_str().unwrap(),
        ])
        .current_dir(repo)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let mut quarantined = false;
    for _ in 0..300 {
        if !stale_files_containing(&out_dir, STALE_OLD_RUN).is_empty() {
            quarantined = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    assert!(quarantined, "run never quarantined the planted report");
    child.kill().unwrap();
    let _ = child.wait();
    // Workspaces created during our run and still present after the kill:
    // ours (uncleaned) plus possibly a parallel quick test's transient dir.
    let candidates: Vec<std::path::PathBuf> = snapshot().difference(&before).cloned().collect();
    assert!(
        !candidates.is_empty(),
        "killed run must leave its workspace behind (no cleanup ran)"
    );
    // Retry succeeds (lock released by OS) and publishes a fresh identity.
    let out = run_certify_quick(&script, repo, &out_dir);
    assert!(
        out.status.success(),
        "retry after interruption failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let json = std::fs::read_to_string(out_dir.join("certification-report.json")).unwrap();
    let fresh_run = extract_json_string(&json, "run_id").unwrap();
    // At least one leftover workspace persists untouched with its own marker:
    // killed-run garbage is ignored, never adopted, never deleted by others.
    let mut persistent_leftover = None;
    for cand in &candidates {
        let marker = cand.join("workspace-owner.txt");
        if cand.exists() && marker.exists() {
            let content = std::fs::read_to_string(&marker).unwrap();
            let content = content.trim();
            if !content.is_empty() && content != fresh_run {
                persistent_leftover = Some((cand.clone(), content.to_string()));
                break;
            }
        }
    }
    let (leftover, leftover_run) =
        persistent_leftover.expect("a killed run's workspace must persist as ignored garbage");
    assert_ne!(leftover_run, fresh_run);
    // Intentionally do NOT delete candidate workspaces: they may belong to a
    // parallel certify test. Unique GUID dirs in TEMP are inert garbage.
    drop(leftover);
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn bare_update_honors_release_base_env_and_fails_closed_without_it() {
    let base = std::env::temp_dir().join(format!("quand-relbase-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let root = base.join("home");
    // Without the env var: fail-closed channel guidance, nonzero exit.
    let out = Command::new(quand())
        .arg("update")
        .env("QUAND_HOME", &root)
        .env_remove("QUAND_RELEASE_BASE")
        .output()
        .unwrap();
    assert!(
        !out.status.success(),
        "bare update without channel must fail"
    );
    let err = String::from_utf8_lossy(&out.stderr).to_string();
    assert!(
        err.contains("no official release channel"),
        "expected channel guidance, got: {err}"
    );
    // With QUAND_RELEASE_BASE set (loopback closed port): the official URL path
    // must be attempted (trust-metadata download), proving the env is honored
    // rather than falling through to the no-channel message.
    let out2 = Command::new(quand())
        .arg("update")
        .env("QUAND_HOME", &root)
        .env("QUAND_RELEASE_BASE", "http://127.0.0.1:9/quand-release")
        .output()
        .unwrap();
    assert!(
        !out2.status.success(),
        "unreachable endpoint must fail closed"
    );
    let err2 = String::from_utf8_lossy(&out2.stderr).to_string();
    assert!(
        !err2.contains("no official release channel"),
        "QUAND_RELEASE_BASE was ignored: {err2}"
    );
    assert!(
        err2.contains("trust-metadata") || err2.contains("download"),
        "expected trust-metadata download attempt, got: {err2}"
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn sbom_generator_produces_valid_cyclonedx_without_local_paths() {
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let python = ["python3", "python"].into_iter().find(|p| {
        Command::new(p)
            .arg("--version")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    });
    let Some(python) = python else {
        // No python on this host: generator is stdlib-only and CI runners
        // provide python3; absence here is an environment limit, not a pass.
        eprintln!("python not available; SBOM generator test skipped by environment");
        return;
    };
    let base = std::env::temp_dir().join(format!("quand-sbom-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let meta = Command::new("cargo")
        .args(["metadata", "--locked", "--format-version", "1"])
        .current_dir(repo)
        .output()
        .unwrap();
    assert!(meta.status.success(), "cargo metadata failed");
    let meta_path = base.join("cargo-metadata.json");
    std::fs::write(&meta_path, &meta.stdout).unwrap();
    let out = base.join("SBOM.cdx.json");
    let run = Command::new(python)
        .args([
            repo.join("scripts")
                .join("generate-sbom.py")
                .to_str()
                .unwrap(),
            "--metadata-file",
            meta_path.to_str().unwrap(),
            out.to_str().unwrap(),
        ])
        .current_dir(repo)
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "SBOM generator failed: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    let text = std::fs::read_to_string(&out).unwrap();
    assert!(
        text.contains("\"bomFormat\": \"CycloneDX\""),
        "not CycloneDX: {text}"
    );
    assert!(
        text.contains("\"specVersion\": \"1.5\""),
        "wrong spec version"
    );
    assert!(
        text.contains("pkg:cargo/quand@"),
        "root workspace component missing: {text}"
    );
    assert!(
        !text.contains("C:\\") && !text.contains("D:\\"),
        "local absolute path leaked into SBOM"
    );
    // Structural validator accepts the generated SBOM...
    let valid = Command::new(python)
        .arg(repo.join("scripts").join("generate-sbom.py"))
        .args(["--validate", out.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        valid.status.success(),
        "SBOM --validate rejected generated SBOM: {}",
        String::from_utf8_lossy(&valid.stderr)
    );
    // ...and rejects a tampered SBOM (fail-closed).
    let tampered_path = base.join("SBOM-tampered.json");
    std::fs::write(
        &tampered_path,
        text.replace("\"bomFormat\": \"CycloneDX\"", "\"bomFormat\": \"Bogus\""),
    )
    .unwrap();
    let bad = Command::new(python)
        .arg(repo.join("scripts").join("generate-sbom.py"))
        .args(["--validate", tampered_path.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(!bad.status.success(), "tampered SBOM must be rejected");
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn rollback_command_switches_and_fails_closed_without_previous() {
    let base = std::env::temp_dir().join(format!("quand-rollback-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let root = base.join("home");
    // No active version at all: clear nonzero error, no state created.
    let out = quand_env(&["rollback"], &root, None);
    assert!(
        !out.status.success(),
        "rollback with nothing installed must fail"
    );
    let err = String::from_utf8_lossy(&out.stderr).to_string();
    assert!(err.contains("no active SDK version"), "{err}");
    // Install 0.2.0 then 0.3.0; active becomes 0.3.0.
    let sdk_old = make_fake_sdk(&base, "0.2.0");
    let out = quand_env(
        &["install", "--from", sdk_old.to_str().unwrap()],
        &root,
        None,
    );
    assert!(
        out.status.success(),
        "install 0.2.0: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    std::thread::sleep(std::time::Duration::from_millis(15));
    let sdk_new = make_fake_sdk(&base, "0.3.0");
    let out = quand_env(
        &["install", "--from", sdk_new.to_str().unwrap()],
        &root,
        None,
    );
    assert!(
        out.status.success(),
        "install 0.3.0: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    // Rollback switches to previous and reports both versions.
    let out = quand_env(&["rollback"], &root, None);
    assert!(
        out.status.success(),
        "rollback failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(stdout.contains("rolled back: 0.3.0 -> 0.2.0"), "{stdout}");
    let active = std::fs::read_to_string(root.join("active.txt")).unwrap();
    assert_eq!(active.trim(), "0.2.0");
    // Single-version home: fresh root, one install, rollback must fail closed.
    let root2 = base.join("home2");
    let sdk_one = make_fake_sdk(&base, "0.2.0");
    let out = quand_env(
        &["install", "--from", sdk_one.to_str().unwrap()],
        &root2,
        None,
    );
    assert!(out.status.success());
    let out = quand_env(&["rollback"], &root2, None);
    assert!(
        !out.status.success(),
        "rollback with only one version must fail"
    );
    let err = String::from_utf8_lossy(&out.stderr).to_string();
    assert!(err.contains("no previous installed version"), "{err}");
    let active2 = std::fs::read_to_string(root2.join("active.txt")).unwrap();
    assert_eq!(
        active2.trim(),
        "0.2.0",
        "failed rollback must preserve active"
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn cli_from_zip_lying_header_preserves_active_version() {
    let base = std::env::temp_dir().join(format!("quand-zipfile-cli-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let root = base.join("home");
    // Install a valid SDK first so there is an active version to preserve.
    let sdk = make_fake_sdk(&base, "0.2.0");
    let out = quand_env(&["install", "--from", sdk.to_str().unwrap()], &root, None);
    assert!(
        out.status.success(),
        "setup install failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    // Craft a lying-header ZIP (declared 10, actual 200_000 zero bytes).
    use std::io::Write;
    let zip_path = base.join("lying.zip");
    {
        let f = std::fs::File::create(&zip_path).unwrap();
        let mut zw = zip::ZipWriter::new(f);
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        zw.start_file("bin/quand.exe", opts).unwrap();
        zw.write_all(&vec![0u8; 200_000]).unwrap();
        zw.finish().unwrap();
    }
    let mut bytes = std::fs::read(&zip_path).unwrap();
    let pos = bytes
        .windows(4)
        .position(|w| w == b"PK\x01\x02")
        .expect("central directory present");
    bytes[pos + 24..pos + 28].copy_from_slice(&10u32.to_le_bytes());
    std::fs::write(&zip_path, &bytes).unwrap();
    let out = quand_env(
        &["install", "--from-zip", zip_path.to_str().unwrap()],
        &root,
        None,
    );
    assert!(!out.status.success(), "lying-header ZIP must be rejected");
    let active = std::fs::read_to_string(root.join("active.txt")).unwrap();
    assert_eq!(
        active.trim(),
        "0.2.0",
        "failed ZIP install must preserve active version"
    );
    let leftovers: Vec<_> = std::fs::read_dir(&root)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with(".zipstage-") || n.starts_with(".staging-"))
        .collect();
    assert!(
        leftovers.is_empty(),
        "staging directories leaked: {leftovers:?}"
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn crash_during_install_recovers_to_previous_active() {
    let base = std::env::temp_dir().join(format!("quand-crash-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let root = base.join("home");

    let sdk1 = make_fake_sdk(&base, "6.0.0");
    let out = quand_env(&["install", "--from", sdk1.to_str().unwrap()], &root, None);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    // crash after rename, before activation of the new version
    let sdk2 = make_fake_sdk(&base, "6.1.0");
    let crashed = Command::new(quand())
        .args(["install", "--from", sdk2.to_str().unwrap()])
        .env("QUAND_HOME", &root)
        .env("QUAND_ALLOW_CRASH_INJECTION", "1")
        .env("QUAND_INSTALLER_CRASH_POINT", "after-rename")
        .output()
        .unwrap();
    assert_eq!(crashed.status.code(), Some(97), "crash injection exit code");

    // previous active version must be untouched
    let list = quand_env(&["list"], &root, None);
    let s = String::from_utf8_lossy(&list.stdout).to_string();
    assert!(
        s.contains("6.0.0 (active)"),
        "active changed after crash: {}",
        s
    );

    // simulate time passing so the dead lock becomes stale-reclaimable
    std::fs::write(root.join("installer.lock"), "pid=999999 ts=0\n").unwrap();
    // remove the renamed-but-never-activated dest, then reinstall cleanly
    let un = quand_env(&["uninstall", "6.1.0"], &root, None);
    assert!(
        un.status.success(),
        "uninstall partial dest: {}",
        String::from_utf8_lossy(&un.stderr)
    );
    let out = quand_env(&["install", "--from", sdk2.to_str().unwrap()], &root, None);
    assert!(
        out.status.success(),
        "recovery install stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let list = quand_env(&["list"], &root, None);
    let s = String::from_utf8_lossy(&list.stdout).to_string();
    assert!(s.contains("6.1.0 (active)"), "recovery list: {}", s);
    // no staging leftovers
    let leftovers: Vec<_> = std::fs::read_dir(&root)
        .unwrap()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with(".staging-"))
        .collect();
    assert!(leftovers.is_empty(), "staging leftovers remain");
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn crash_at_each_point_preserves_previous_active() {
    for point in ["after-staging-verify", "before-activate"] {
        let base = std::env::temp_dir().join(format!(
            "quand-crash-{}-{}",
            point.replace('-', "_"),
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        let root = base.join("home");
        let sdk1 = make_fake_sdk(&base, "6.0.0");
        let out = quand_env(&["install", "--from", sdk1.to_str().unwrap()], &root, None);
        assert!(
            out.status.success(),
            "point={point} stderr: {}",
            String::from_utf8_lossy(&out.stderr)
        );

        let sdk2 = make_fake_sdk(&base, "6.1.0");
        let crashed = Command::new(quand())
            .args(["install", "--from", sdk2.to_str().unwrap()])
            .env("QUAND_HOME", &root)
            .env("QUAND_ALLOW_CRASH_INJECTION", "1")
            .env("QUAND_INSTALLER_CRASH_POINT", point)
            .output()
            .unwrap();
        assert_eq!(crashed.status.code(), Some(97), "point={point} crash exit");

        let list = quand_env(&["list"], &root, None);
        let s = String::from_utf8_lossy(&list.stdout).to_string();
        assert!(
            s.contains("6.0.0 (active)"),
            "point={point} active changed after crash: {s}"
        );

        // stale-reclaim the dead lock, clear any partial dest, reinstall
        std::fs::write(root.join("installer.lock"), "pid=999999 ts=0\n").unwrap();
        let _ = quand_env(&["uninstall", "6.1.0"], &root, None);
        let out = quand_env(&["install", "--from", sdk2.to_str().unwrap()], &root, None);
        assert!(
            out.status.success(),
            "point={point} recovery stderr: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let list = quand_env(&["list"], &root, None);
        let s = String::from_utf8_lossy(&list.stdout).to_string();
        assert!(
            s.contains("6.1.0 (active)"),
            "point={point} recovery list: {s}"
        );
        let leftovers: Vec<_> = std::fs::read_dir(&root)
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().starts_with(".staging-"))
            .collect();
        assert!(
            leftovers.is_empty(),
            "point={point} staging leftovers remain"
        );
        let _ = std::fs::remove_dir_all(&base);
    }
}

#[test]
fn crash_at_lock_and_active_write_points() {
    // after-lock-acquire: nothing staged, previous active intact
    let base = std::env::temp_dir().join(format!("quand-crash2-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let root = base.join("home");
    let sdk1 = make_fake_sdk(&base, "6.0.0");
    assert!(
        quand_env(&["install", "--from", sdk1.to_str().unwrap()], &root, None)
            .status
            .success()
    );
    let sdk2 = make_fake_sdk(&base, "6.1.0");
    let crashed = Command::new(quand())
        .args(["install", "--from", sdk2.to_str().unwrap()])
        .env("QUAND_HOME", &root)
        .env("QUAND_ALLOW_CRASH_INJECTION", "1")
        .env("QUAND_INSTALLER_CRASH_POINT", "after-lock-acquire")
        .output()
        .unwrap();
    assert_eq!(crashed.status.code(), Some(97));
    let list = quand_env(&["list"], &root, None);
    let s = String::from_utf8_lossy(&list.stdout).to_string();
    assert!(
        s.contains("6.0.0 (active)"),
        "after-lock crash changed active: {s}"
    );
    assert!(
        !root.join("versions/6.1.0").exists(),
        "dest must not exist after early crash"
    );
    std::fs::write(root.join("installer.lock"), "pid=999999 ts=0\n").unwrap();
    let out = quand_env(&["install", "--from", sdk2.to_str().unwrap()], &root, None);
    assert!(
        out.status.success(),
        "recovery after lock crash: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    // after-active-write: activation already committed atomically; new version is validly active
    let sdk3 = make_fake_sdk(&base, "6.2.0");
    let crashed = Command::new(quand())
        .args(["install", "--from", sdk3.to_str().unwrap()])
        .env("QUAND_HOME", &root)
        .env("QUAND_ALLOW_CRASH_INJECTION", "1")
        .env("QUAND_INSTALLER_CRASH_POINT", "after-active-write")
        .output()
        .unwrap();
    assert_eq!(crashed.status.code(), Some(97));
    let list = quand_env(&["list"], &root, None);
    let s = String::from_utf8_lossy(&list.stdout).to_string();
    assert!(
        s.contains("6.2.0 (active)"),
        "after-active-write should already be active: {s}"
    );
    assert!(root.join("versions/6.2.0/bin/quand.exe").is_file());
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn concurrent_install_stress_repeated() {
    for round in 0..5 {
        let base =
            std::env::temp_dir().join(format!("quand-concstress-{}-{}", round, std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        let root = base.join("home");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("keep.txt"), "keep").unwrap();
        let sdk_a = make_fake_sdk(&base, "7.0.0");
        let sdk_b = make_fake_sdk(&base, "7.0.1");
        let mut handles = Vec::new();
        for sdk in [sdk_a, sdk_b] {
            let root_c = root.clone();
            handles.push(std::thread::spawn(move || {
                Command::new(quand())
                    .args(["install", "--from", sdk.to_str().unwrap()])
                    .env("QUAND_HOME", &root_c)
                    .output()
                    .unwrap()
            }));
        }
        for h in handles {
            let out = h.join().unwrap();
            assert!(
                out.status.success(),
                "round {round}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
        }
        let list = quand_env(&["list"], &root, None);
        let s = String::from_utf8_lossy(&list.stdout).to_string();
        assert!(
            s.contains("7.0.0") && s.contains("7.0.1"),
            "round {round}: {s}"
        );
        assert!(root.join("keep.txt").exists());
        let _ = std::fs::remove_dir_all(&base);
    }
}

#[test]
fn certify_harness_stage_parity() {
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let ps1 = std::fs::read_to_string(repo.join("scripts/certify.ps1")).unwrap();
    let sh = std::fs::read_to_string(repo.join("scripts/certify.sh")).unwrap();
    for stage in [
        "environment",
        "fmt-check",
        "clippy",
        "test",
        "build-release",
        "cargo-audit",
        "cargo-deny",
        "reproducible-build",
        "sdk-package-and-installer-smoke",
    ] {
        assert!(
            ps1.contains(&format!("\"{}\"", stage)),
            "ps1 missing stage {stage}"
        );
        assert!(
            sh.contains(&format!("\"{}\"", stage)),
            "sh missing stage {stage}"
        );
    }
    for field in [
        "schema_version",
        "overall_status",
        "external_blockers",
        "reproducibility",
    ] {
        assert!(
            ps1.contains(field) && sh.contains(field),
            "field {field} parity"
        );
    }
    // Stale-report handling must exist in both harnesses.
    for marker in [
        ".stale-",
        ".tmp-",
        "certification-report.lock",
        "workspace-owner.txt",
    ] {
        assert!(
            ps1.contains(marker) && sh.contains(marker),
            "stale-report marker {marker} parity"
        );
    }
    // Stage ORDER must also match in both harness sources.
    let order = [
        "environment",
        "fmt-check",
        "clippy",
        "test",
        "build-release",
        "cargo-audit",
        "cargo-deny",
        "reproducible-build",
        "sdk-package-and-installer-smoke",
    ];
    for (label, text) in [("ps1", &ps1), ("sh", &sh)] {
        let mut last = 0usize;
        for stage in order {
            let needle = format!("\"{}\"", stage);
            let idx = text[last..].find(&needle).map(|i| i + last);
            assert!(idx.is_some(), "{label} stage {stage} missing/out-of-order");
            last = idx.unwrap() + needle.len();
        }
    }
    // Fail-closed exit semantics present in both harnesses.
    assert!(ps1.contains("\"BLOCKED\""), "ps1 blocked handling");
    assert!(sh.contains("BLOCKED"), "sh blocked handling");
}

#[test]
fn crash_during_copy_recovers() {
    let base = std::env::temp_dir().join(format!("quand-crashcopy-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let root = base.join("home");
    let sdk1 = make_fake_sdk(&base, "6.0.0");
    assert!(
        quand_env(&["install", "--from", sdk1.to_str().unwrap()], &root, None)
            .status
            .success()
    );
    let sdk2 = make_fake_sdk(&base, "6.1.0");
    let crashed = Command::new(quand())
        .args(["install", "--from", sdk2.to_str().unwrap()])
        .env("QUAND_HOME", &root)
        .env("QUAND_ALLOW_CRASH_INJECTION", "1")
        .env("QUAND_INSTALLER_CRASH_POINT", "during-copy")
        .output()
        .unwrap();
    assert_eq!(crashed.status.code(), Some(97));
    let list = quand_env(&["list"], &root, None);
    let s = String::from_utf8_lossy(&list.stdout).to_string();
    assert!(
        s.contains("6.0.0 (active)"),
        "dying-copy changed active: {s}"
    );
    assert!(
        !root.join("versions/6.1.0").exists(),
        "partial dest must not exist"
    );
    std::fs::write(root.join("installer.lock"), "pid=999999 ts=0\n").unwrap();
    let out = quand_env(&["install", "--from", sdk2.to_str().unwrap()], &root, None);
    assert!(
        out.status.success(),
        "recovery: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let leftovers: Vec<_> = std::fs::read_dir(&root)
        .unwrap()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with(".staging-"))
        .collect();
    assert!(leftovers.is_empty(), "staging leftovers remain");
    let _ = std::fs::remove_dir_all(&base);
}

#[cfg(windows)]
#[test]
fn powershell_trust_tooling_negative_cases() {
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let base = std::env::temp_dir().join(format!("quand-pstools-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let run_ps = |script: &str, args: &[&str]| {
        Command::new("powershell")
            .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
            .arg(repo.join("scripts").join(script))
            .args(args)
            .current_dir(&base)
            .output()
            .unwrap()
    };
    let validate = repo.join("scripts/validate-public-key.ps1");
    assert!(validate.exists());
    // valid format
    let ok = run_ps(
        "validate-public-key.ps1",
        &["-KeyId", "owner-root-x", "-PublicKeyHex", &"ab".repeat(32)],
    );
    assert!(
        ok.status.success(),
        "valid pubkey rejected: {}",
        String::from_utf8_lossy(&ok.stderr)
    );
    // zero key rejected
    let zero = run_ps(
        "validate-public-key.ps1",
        &["-KeyId", "x", "-PublicKeyHex", &"00".repeat(32)],
    );
    assert!(!zero.status.success(), "zero key must be rejected");
    // truncated key rejected
    let short = run_ps(
        "validate-public-key.ps1",
        &["-KeyId", "x", "-PublicKeyHex", "abcd"],
    );
    assert!(!short.status.success(), "short key must be rejected");

    // attestation: digest-only pass, wrong digest fail, missing attestation fail
    std::fs::write(base.join("artifact.bin"), b"artifact-bytes").unwrap();
    let digest = sha256_hex(b"artifact-bytes");
    std::fs::write(
        base.join("att.json"),
        format!("{{\"digest\":\"{}\"}}", digest.to_uppercase()),
    )
    .unwrap();
    let pass = run_ps(
        "verify-attestation.ps1",
        &[
            "-Artifact",
            base.join("artifact.bin").to_str().unwrap(),
            "-ExpectedSha256",
            &digest,
            "-AttestationFile",
            base.join("att.json").to_str().unwrap(),
        ],
    );
    assert!(
        pass.status.success(),
        "digest-only pass expected: {}",
        String::from_utf8_lossy(&pass.stderr)
    );
    assert!(String::from_utf8_lossy(&pass.stdout).contains("PASS_DIGEST_ONLY"));
    let wrong = run_ps(
        "verify-attestation.ps1",
        &[
            "-Artifact",
            base.join("artifact.bin").to_str().unwrap(),
            "-ExpectedSha256",
            &"00".repeat(32),
            "-AttestationFile",
            base.join("att.json").to_str().unwrap(),
        ],
    );
    assert!(!wrong.status.success(), "wrong digest must fail");
    let missing = run_ps(
        "verify-attestation.ps1",
        &[
            "-Artifact",
            base.join("artifact.bin").to_str().unwrap(),
            "-ExpectedSha256",
            &digest,
            "-AttestationFile",
            base.join("nope.json").to_str().unwrap(),
        ],
    );
    assert!(!missing.status.success(), "missing attestation must fail");
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn crash_active_pointer_points_recover() {
    let base = std::env::temp_dir().join(format!("quand-crashptr-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let root = base.join("home");
    let sdk1 = make_fake_sdk(&base, "6.0.0");
    assert!(
        quand_env(&["install", "--from", sdk1.to_str().unwrap()], &root, None)
            .status
            .success()
    );
    let sdk2 = make_fake_sdk(&base, "6.1.0");
    assert!(
        quand_env(&["install", "--from", sdk2.to_str().unwrap()], &root, None)
            .status
            .success()
    );
    assert!(quand_env(&["use", "6.0.0"], &root, None).status.success());

    // crash after tmp written, before rename: old active pointer intact
    let crashed = Command::new(quand())
        .args(["use", "6.1.0"])
        .env("QUAND_HOME", &root)
        .env("QUAND_ALLOW_CRASH_INJECTION", "1")
        .env("QUAND_INSTALLER_CRASH_POINT", "active-tmp-written")
        .output()
        .unwrap();
    assert_eq!(crashed.status.code(), Some(97));
    let list = quand_env(&["list"], &root, None);
    let s = String::from_utf8_lossy(&list.stdout).to_string();
    assert!(
        s.contains("6.0.0 (active)"),
        "tmp crash changed active: {s}"
    );
    std::fs::write(root.join("installer.lock"), "pid=999999 ts=0\n").unwrap();

    // crash after rename: activation already committed atomically
    let crashed = Command::new(quand())
        .args(["use", "6.1.0"])
        .env("QUAND_HOME", &root)
        .env("QUAND_ALLOW_CRASH_INJECTION", "1")
        .env("QUAND_INSTALLER_CRASH_POINT", "after-active-rename")
        .output()
        .unwrap();
    assert_eq!(crashed.status.code(), Some(97));
    let list = quand_env(&["list"], &root, None);
    let s = String::from_utf8_lossy(&list.stdout).to_string();
    assert!(
        s.contains("6.1.0 (active)"),
        "post-rename crash should already be committed: {s}"
    );
    std::fs::write(root.join("installer.lock"), "pid=999999 ts=0\n").unwrap();

    // recovery is idempotent: use again succeeds, no tmp leftovers matter
    assert!(quand_env(&["use", "6.1.0"], &root, None).status.success());
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn doctor_classifies_trust_blocked_vs_pass() {
    let base = std::env::temp_dir().join(format!("quand-doctorcls-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let root = base.join("home");
    let sdk = make_fake_sdk(&base, "6.0.0");
    assert!(
        quand_env(&["install", "--from", sdk.to_str().unwrap()], &root, None)
            .status
            .success()
    );

    // no trust file -> BLOCKED (not PASS, not integrity FAIL), exit nonzero
    let out = quand_env(&["doctor"], &root, None);
    let s = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(s.contains("[BLOCKED] trust root"), "doctor: {s}");
    assert!(!out.status.success());

    // developer trust file + PATH -> trust PASS, overall doctor success
    std::fs::write(
        base.join("trust-dev.txt"),
        format!("test-key:{}ab\n", "ab".repeat(31)),
    )
    .unwrap();
    let bin_dir = root.join("versions").join("6.0.0").join("bin");
    let out = quand_env(&["doctor"], &root, Some(&bin_dir));
    let s = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(s.contains("[PASS] trust root"), "doctor: {s}");
    assert!(
        out.status.success(),
        "doctor should pass with trust+PATH: {s}"
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn release_binary_ignores_crash_injection_env() {
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let bin_name = if cfg!(windows) { "quand.exe" } else { "quand" };
    let rel_bin = repo.join("target/release").join(bin_name);
    if !rel_bin.is_file() {
        return; // release binary not built in this environment; nothing to prove
    }
    let base = std::env::temp_dir().join(format!("quand-relcrash-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let root = base.join("home");
    let sdk = make_fake_sdk(&base, "6.0.0");
    let out = Command::new(&rel_bin)
        .args(["install", "--from", sdk.to_str().unwrap()])
        .env("QUAND_HOME", &root)
        .env("QUAND_ALLOW_CRASH_INJECTION", "1")
        .env("QUAND_INSTALLER_CRASH_POINT", "after-rename")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "release binary must ignore crash env (exit {:?}): {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn process_kill_during_install_recovers() {
    use std::io::Write as _;
    let base = std::env::temp_dir().join(format!("quand-kill-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let root = base.join("home");
    let sdk1 = make_fake_sdk(&base, "6.0.0");
    assert!(
        quand_env(&["install", "--from", sdk1.to_str().unwrap()], &root, None)
            .status
            .success()
    );

    // big SDK: 300 data files so the copy phase lasts long enough to kill mid-flight
    let sdk2 = base.join("sdk-big");
    std::fs::create_dir_all(sdk2.join("bin")).unwrap();
    std::fs::create_dir_all(sdk2.join("data")).unwrap();
    std::fs::write(sdk2.join("bin/quand.exe"), b"fake-quand-binary").unwrap();
    let bin_hash = sha256_hex(b"fake-quand-binary");
    let mut checks = format!("{}  bin/quand.exe\n", bin_hash);
    for i in 0..300 {
        let rel = format!("data/f{:03}.bin", i);
        let content = vec![(i % 251) as u8; 50_000];
        std::fs::write(sdk2.join(&rel), &content).unwrap();
        checks.push_str(&format!("{}  {}\n", sha256_hex(&content), rel));
    }
    let manifest = format!(
        "{{\"name\":\"quand-sdk\",\"cli_version\":\"6.1.0\",\"compiler_version\":\"qc\",\"platform\":\"test\",\"bin\":{{\"path\":\"bin/quand.exe\",\"sha256\":\"{}\"}}}}",
        bin_hash
    );
    std::fs::write(sdk2.join("sdk-manifest.json"), &manifest).unwrap();
    checks.push_str(&format!(
        "{}  sdk-manifest.json\n",
        sha256_hex(manifest.as_bytes())
    ));
    std::fs::write(sdk2.join("checksums.sha256"), &checks).unwrap();
    let _ = std::io::sink().flush();

    let mut killed = false;
    for _attempt in 0..5 {
        let mut child = Command::new(quand())
            .args(["install", "--from", sdk2.to_str().unwrap()])
            .env("QUAND_HOME", &root)
            .spawn()
            .unwrap();
        // wait until the installer lock appears, then kill the process
        let lock = root.join("installer.lock");
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while !lock.exists() && std::time::Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        match child.try_wait().unwrap() {
            Some(_) => continue, // finished before we could kill; retry
            None => {
                child.kill().unwrap();
                let _ = child.wait();
                killed = true;
                break;
            }
        }
    }
    assert!(killed, "could not kill installer mid-flight in 5 attempts");

    let list = quand_env(&["list"], &root, None);
    let s = String::from_utf8_lossy(&list.stdout).to_string();
    assert!(s.contains("6.0.0 (active)"), "kill changed active: {s}");

    std::fs::write(root.join("installer.lock"), "pid=999999 ts=0\n").unwrap();
    let out = quand_env(&["install", "--from", sdk2.to_str().unwrap()], &root, None);
    assert!(
        out.status.success(),
        "recovery install: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let list = quand_env(&["list"], &root, None);
    let s = String::from_utf8_lossy(&list.stdout).to_string();
    assert!(s.contains("6.1.0 (active)"), "recovery list: {s}");
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn doctor_fails_on_corrupted_installed_binary() {
    let base = std::env::temp_dir().join(format!("quand-doctorfail-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let root = base.join("home");
    let sdk = make_fake_sdk(&base, "6.0.0");
    assert!(
        quand_env(&["install", "--from", sdk.to_str().unwrap()], &root, None)
            .status
            .success()
    );
    // corrupt the installed binary: doctor must report [FAIL] binary integrity
    let bin = root.join("versions/6.0.0/bin/quand.exe");
    std::fs::write(&bin, b"tampered-binary").unwrap();
    let out = quand_env(&["doctor"], &root, None);
    let s = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(s.contains("[FAIL] binary integrity"), "doctor: {s}");
    assert!(!out.status.success());
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn doctor_blocked_and_fail_together() {
    let base = std::env::temp_dir().join(format!("quand-doctorboth-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let root = base.join("home");
    let sdk = make_fake_sdk(&base, "6.0.0");
    assert!(
        quand_env(&["install", "--from", sdk.to_str().unwrap()], &root, None)
            .status
            .success()
    );
    std::fs::write(root.join("versions/6.0.0/bin/quand.exe"), b"tampered").unwrap();
    let out = quand_env(&["doctor"], &root, None);
    let s = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(s.contains("[FAIL] binary integrity"), "doctor: {s}");
    assert!(s.contains("[BLOCKED] trust root"), "doctor: {s}");
    assert!(!out.status.success());
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn version_command() {
    let out = Command::new(quand()).arg("version").output().unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8(out.stdout)
        .unwrap()
        .contains("quand 0.2.0"));
}

// ---- Phase 02 (.qd canonical migration) ----

#[test]
fn qd_run_check_and_mixed_imports() {
    let main =
        "import util\nimport legacyfn\n\nfn main():\n    print(util_double(20) + legacy_inc(1))\n";
    let util = "fn util_double(n: Int) -> Int:\n    return n * 2\n";
    let legacyfn = "fn legacy_inc(n: Int) -> Int:\n    return n + 1\n";
    let (out, _) = run_files(
        "qdmixed",
        &[
            ("main.qd", main),
            ("util.qd", util),
            ("legacyfn.quand", legacyfn),
        ],
        &["run", "{MAIN}"],
    );
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8(out.stdout).unwrap().trim(), "42");
    let (out2, _) = run_files(
        "qdcheck",
        &[
            ("main.qd", main),
            ("util.qd", util),
            ("legacyfn.quand", legacyfn),
        ],
        &["check", "{MAIN}"],
    );
    assert!(
        out2.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out2.stderr)
    );
}

#[test]
fn legacy_quand_entry_warns_on_stderr_only() {
    let (out, _) = run_files(
        "qlegacywarn",
        &[("main.quand", "fn main():\n    print(\"hi\")\n")],
        &["run", "{MAIN}"],
    );
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert_eq!(stdout, "hi\n");
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    assert!(stderr.contains("legacy"), "stderr: {}", stderr);
    assert!(!stdout.contains("legacy"));
}

#[test]
fn ambiguous_module_extension_is_deterministic_error() {
    let main = "import util\n\nfn main():\n    print(util_double(1))\n";
    let util = "fn util_double(n: Int) -> Int:\n    return n\n";
    let (out, _) = run_files(
        "qambig",
        &[("main.qd", main), ("util.qd", util), ("util.quand", util)],
        &["run", "{MAIN}"],
    );
    assert!(!out.status.success(), "ambiguous module must fail");
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    assert!(stderr.contains("ambiguous"), "stderr: {}", stderr);
}

#[test]
fn unsupported_extension_is_clear_error() {
    let (out, _) = run_files(
        "qunsup",
        &[("prog.txt", "fn main():\n    print(1)\n")],
        &["run", "{MAIN}"],
    );
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    assert!(
        stderr.contains("unsupported source extension"),
        "stderr: {}",
        stderr
    );
    assert!(stderr.contains(".qd"), "stderr: {}", stderr);
}

#[test]
fn qd_fmt_test_runner_and_build() {
    // fmt a .qd file, then run the formatted result.
    let messy = "fn main():\n    print(  7  )\n";
    let (out, dir) = run_files("qdfmt", &[("main.qd", messy)], &["fmt", "{MAIN}"]);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let after = std::fs::read_to_string(dir.join("main.qd")).unwrap();
    let (out_r, _) = run_files("qdfmtrun", &[("main.qd", &after)], &["run", "{MAIN}"]);
    assert!(out_r.status.success());
    assert_eq!(String::from_utf8(out_r.stdout).unwrap().trim(), "7");

    // test runner on .qd
    let tsrc = "fn test_ok():\n    assert(2 == 2, \"math\")\n\nfn main():\n    print(1)\n";
    let (out_t, _) = run_files("qdtest", &[("main.qd", tsrc)], &["test", "{MAIN}"]);
    assert!(
        out_t.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out_t.stderr)
    );
    assert!(String::from_utf8_lossy(&out_t.stdout).contains("test_ok: ok"));

    // build a .qd entry (with .qd import) and run the bundle
    let main = "import util\n\nfn main():\n    print(util_double(21))\n";
    let util = "fn util_double(n: Int) -> Int:\n    return n * 2\n";
    let (out_b, dir_b) = run_files(
        "qdbuild",
        &[("main.qd", main), ("util.qd", util)],
        &["build", "{MAIN}"],
    );
    assert!(
        out_b.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out_b.stderr)
    );
    let bundle = dir_b.join("main.qbuild");
    assert!(bundle.exists(), "bundle not written");
    let r = Command::new(quand())
        .arg("run")
        .arg(&bundle)
        .current_dir(&dir_b)
        .output()
        .unwrap();
    assert!(r.status.success(), "bundle run failed");
    assert_eq!(String::from_utf8(r.stdout).unwrap().trim(), "42");
}

#[test]
fn qd_build_cache_invalidates_on_source_change() {
    let main = "import util\n\nfn main():\n    print(util_double(21))\n";
    let util = "fn util_double(n: Int) -> Int:\n    return n * 2\n";
    let (out, dir) = run_files(
        "qdcache",
        &[("main.qd", main), ("util.qd", util)],
        &["build", "{MAIN}"],
    );
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    std::fs::write(
        dir.join("util.qd"),
        "fn util_double(n: Int) -> Int:\n    return n * 3\n",
    )
    .unwrap();
    let b2 = Command::new(quand())
        .arg("build")
        .arg(dir.join("main.qd"))
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(b2.status.success());
    let s2 = String::from_utf8_lossy(&b2.stdout).to_string();
    assert!(s2.contains("incremental"), "stdout: {}", s2);
    let r = Command::new(quand())
        .arg("run")
        .arg(dir.join("main.qbuild"))
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(String::from_utf8(r.stdout).unwrap().trim(), "63");
}

#[test]
fn qd_legacy_import_fallback_and_legacy_fmt() {
    // Entry .qd importing only a legacy .quand module.
    let main = "import old\n\nfn main():\n    print(old_val())\n";
    let old = "fn old_val() -> Int:\n    return 5\n";
    let (out, _) = run_files(
        "qdlegacyimp",
        &[("main.qd", main), ("old.quand", old)],
        &["run", "{MAIN}"],
    );
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8(out.stdout).unwrap().trim(), "5");
    // fmt still works on legacy .quand.
    let (out_f, _) = run_files(
        "legacyfmt",
        &[("main.quand", "fn main():\n    print(  9  )\n")],
        &["fmt", "{MAIN}"],
    );
    assert!(
        out_f.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out_f.stderr)
    );
}

#[test]
fn differential_interp_irinterp_richer_program() {
    // Int/Bool program exercising loops, recursion, and branching:
    // interpreter and IR interpreter must agree exactly (native also runs it).
    let src = "fn sum_to(n: Int) -> Int:\n    mut s: Int = 0\n    mut i: Int = 1\n    while i <= n:\n        if i % 2 == 0:\n            s = s + i\n        else:\n            s = s - 1\n        i = i + 1\n    return s\n\nfn main():\n    print(sum_to(10))\n    print(sum_to(0))\n    print(sum_to(3))\n";
    let interp = run_backend("diff-rich-interp", src, "", &[]);
    let ir = run_backend("diff-rich-ir", src, "irinterp", &[]);
    assert!(
        interp.status.success(),
        "interp stderr: {}",
        String::from_utf8_lossy(&interp.stderr)
    );
    assert!(
        ir.status.success(),
        "irinterp stderr: {}",
        String::from_utf8_lossy(&ir.stderr)
    );
    assert_eq!(interp.stdout, ir.stdout, "backend outputs diverged");
    assert_eq!(String::from_utf8(ir.stdout).unwrap(), "25\n0\n0\n");
}

#[test]
fn list_value_semantics_preserved_after_rc() {
    // Phase 04: lists are shared-immutable behind Rc; value semantics and
    // equality must be indistinguishable from deep-copy behaviour.
    let src = "fn main():\n    let xs: List[Int] = [1, 2, 3]\n    let ys: List[Int] = xs\n    print(xs[0] + ys[1] + xs[2])\n    print(xs == ys)\n    print(len(xs))\n";
    assert_eq!(run_ok("rc-list", src), "6\ntrue\n3\n");
}

#[test]
fn unreachable_after_return_is_rejected() {
    let e = check_err(
        "unreach",
        "fn f() -> Int:\n    return 1\n    print(2)\n\nfn main():\n    print(f())\n",
    );
    assert!(e.contains("unreachable"), "stderr: {}", e);
    assert!(e.contains("E004"), "stderr: {}", e);
}
