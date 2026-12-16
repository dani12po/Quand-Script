mod ast;
mod build;
mod checker;
mod cranelift_backend;
mod diag;
mod ext;
mod fmt;
mod installer;
mod interp;
mod ir;
mod irinterp;
mod lexer;
mod lower;
mod parser;
mod pkg;
mod pq;
mod trust;

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::exit;

const VERSION: &str = "0.2.0";
const MAX_SOURCE_BYTES: usize = 1_048_576;
const MAX_IMPORT_FILES: usize = 64;

fn usage() {
    eprintln!("quand {VERSION} — Quand language toolchain (interpreter backend)");
    eprintln!("usage:");
    eprintln!("  quand version");
    eprintln!("  quand check <file.qd>");
    eprintln!("  quand run   <file.qd>");
    eprintln!("  quand test  <file.qd>             run test_* functions (or main)");
    eprintln!("  quand fmt [--check] <file.qd>     format source in place");
    eprintln!("  quand new <name>                  scaffold a new project");
    eprintln!("  quand explain <E0xx>              explain a diagnostic code");
    eprintln!("  quand install <folder>            install local package into .quand/packages");
    eprintln!("  quand verify <folder>             verify package integrity against lockfile");
    eprintln!("  quand build [--profile dev|release] [-o out.qbuild] <file.qd>");
    eprintln!("  quand clean <file-or-dir>         remove .quand-cache");
    eprintln!("  quand sdk info                    print SDK/compiler info");
    eprintln!("  quand sdk doctor                  diagnose SDK installation (same as doctor)");
    eprintln!(
        "  quand sdk list|path               list installed SDK versions / print active path"
    );
    eprintln!("  quand sdk verify <sdk-dir>        verify an SDK package dir");
    eprintln!("  quand install [--from <sdk-dir>]  install SDK (offline package dir)");
    eprintln!("  quand install --from-zip <zip>    install SDK from a local ZIP package");
    eprintln!("  quand install --url <base-url>    install SDK from official release endpoint");
    eprintln!("  quand list                        list installed SDK versions");
    eprintln!("  quand use <version>               select active SDK version");
    eprintln!("  quand rollback                    switch back to the most recently installed previous version");
    eprintln!(
        "  quand update [--from <sdk-dir>]   install newer SDK (local package or --url endpoint)"
    );
    eprintln!("  quand update --check              show active version and release channel status");
    eprintln!("  quand uninstall <version>         remove an installed SDK version");
    eprintln!("  quand doctor                      diagnose SDK installation");
    eprintln!("  note: bare install/update use $QUAND_RELEASE_BASE when set, else fail closed");
}

fn print_diag(path: &str, src: &str, d: &diag::Diag) {
    eprintln!("{}", d);
    if d.file == path {
        if let Some(line) = src.lines().nth(d.span.line.saturating_sub(1)) {
            eprintln!("  | {}", line);
            let caret_pad = " ".repeat(d.span.col.saturating_sub(1));
            eprintln!("  | {}^", caret_pad);
        }
    }
    if let Some(help) = d.help {
        eprintln!("  = help: {}", help);
    }
}

fn load(path: &str) -> String {
    match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{}:1:1: error[E000]: cannot read file: {}", path, e);
            exit(1);
        }
    }
}

fn parse_source(path: &str, src: &str) -> Result<ast::Program, diag::Diag> {
    if src.len() > MAX_SOURCE_BYTES {
        return Err(diag::Diag::coded(
            path,
            diag::Span { line: 1, col: 1 },
            "E001",
            format!(
                "source file too large ({} bytes, maximum {})",
                src.len(),
                MAX_SOURCE_BYTES
            ),
        ));
    }
    let toks = lexer::lex(path, src)?;
    parser::parse(path, &toks)
}

fn base_dir_of(path: &str) -> PathBuf {
    let p = Path::new(path);
    let parent = p
        .parent()
        .filter(|x| !x.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    std::fs::canonicalize(parent).unwrap_or_else(|_| parent.to_path_buf())
}

fn resolve_imports(
    entry_path: &str,
    prog: &mut ast::Program,
    dir: &Path,
    done: &mut HashSet<PathBuf>,
    stack: &mut Vec<PathBuf>,
    count: &mut usize,
) -> Result<(), diag::Diag> {
    let imports = prog.imports.clone();
    for (name, span) in imports {
        if *count >= MAX_IMPORT_FILES {
            return Err(diag::Diag::coded(
                entry_path,
                span,
                "E001",
                "too many imported files (maximum 64)",
            ));
        }
        let file = ext::resolve_module(dir, &name)
            .map_err(|msg| diag::Diag::coded(entry_path, span, "E000", msg))?;
        let canon = std::fs::canonicalize(&file).map_err(|_| {
            diag::Diag::coded(
                entry_path,
                span,
                "E000",
                format!("cannot load module '{}'", name),
            )
        })?;
        if !canon.starts_with(dir) {
            return Err(diag::Diag::coded(
                entry_path,
                span,
                "E000",
                format!("module '{}' escapes the project directory", name),
            ));
        }
        if stack.contains(&canon) {
            return Err(diag::Diag::coded(
                entry_path,
                span,
                "E000",
                format!("circular import detected at '{}'", name),
            ));
        }
        if done.contains(&canon) {
            continue;
        }
        ext::warn_legacy(&canon);
        *count += 1;
        let src = std::fs::read_to_string(&canon).map_err(|_| {
            diag::Diag::coded(
                entry_path,
                span,
                "E000",
                format!("cannot read module '{}'", name),
            )
        })?;
        let file_str = canon.to_string_lossy().to_string();
        let mut sub = parse_source(&file_str, &src)?;
        stack.push(canon.clone());
        let subdir = canon.parent().unwrap_or(dir).to_path_buf();
        resolve_imports(entry_path, &mut sub, &subdir, done, stack, count)?;
        stack.pop();
        done.insert(canon);
        prog.funcs.extend(sub.funcs);
        prog.structs.extend(sub.structs);
        prog.enums.extend(sub.enums);
    }
    Ok(())
}

/// Returns (program, entry source, base dir). Exits process on any diagnostic.
fn compile(path: &str) -> (ast::Program, String, PathBuf) {
    match ext::validate_entry(Path::new(path)) {
        Ok(Some(ext::SourceExt::Legacy)) => ext::warn_legacy(Path::new(path)),
        Ok(_) => {}
        Err(msg) => {
            eprintln!("{}:1:1: error[E004]: {}", path, msg);
            exit(1);
        }
    }
    let src = load(path);
    let mut prog = match parse_source(path, &src) {
        Ok(p) => p,
        Err(d) => {
            print_diag(path, &src, &d);
            exit(1);
        }
    };
    let base = base_dir_of(path);
    let mut done = HashSet::new();
    let mut stack = Vec::new();
    let mut count = 0usize;
    if let Err(d) = resolve_imports(path, &mut prog, &base, &mut done, &mut stack, &mut count) {
        print_diag(path, &src, &d);
        exit(1);
    }
    if let Err(d) = checker::check(path, &prog) {
        print_diag(path, &src, &d);
        exit(1);
    }
    (prog, src, base)
}

fn load_grants(base: &Path, announce: bool) -> interp::Grants {
    let mut g = interp::Grants::default();
    let manifest = base.join("quand.manifest");
    if !manifest.exists() {
        if announce {
            eprintln!("quand: permissions: none (default deny; no quand.manifest)");
        }
        return g;
    }
    let text = std::fs::read_to_string(&manifest).unwrap_or_default();
    let mut reads: Vec<String> = Vec::new();
    let mut writes: Vec<String> = Vec::new();
    for (i, raw_line) in text.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line == "time" {
            g.time = true;
        } else if line == "random" {
            g.random = true;
        } else if let Some(p) = line.strip_prefix("read:") {
            reads.push(p.trim().to_string());
        } else if let Some(p) = line.strip_prefix("write:") {
            writes.push(p.trim().to_string());
        } else {
            eprintln!("{}:{}:1: error[E004]: invalid manifest line '{}' (expected 'read: <path>', 'write: <path>', 'time', or 'random')", manifest.display(), i + 1, line);
            exit(1);
        }
    }
    for (kind, list, out) in [
        ("read", &reads, &mut g.read_roots),
        ("write", &writes, &mut g.write_roots),
    ] {
        for r in list {
            let p = Path::new(r);
            let joined = if p.is_absolute() {
                p.to_path_buf()
            } else {
                base.join(p)
            };
            let canon = std::fs::canonicalize(&joined).or_else(|_| {
                // Write roots may not exist yet: canonicalize parent + file name.
                let parent = joined.parent().unwrap_or_else(|| Path::new("."));
                let fname = joined.file_name().unwrap_or_default();
                std::fs::canonicalize(parent).map(|p| p.join(fname))
            });
            match canon {
                Ok(c) => out.push(c),
                Err(_) => {
                    eprintln!(
                        "{}:1:1: error[E000]: manifest {} root does not exist: '{}'",
                        manifest.display(),
                        kind,
                        r
                    );
                    exit(1);
                }
            }
        }
    }
    if announce {
        eprintln!(
            "quand: permissions: read={:?} write={:?} time={} random={}",
            reads, writes, g.time, g.random
        );
    }
    g
}

fn explain(code: &str) {
    let text = match code {
        "E000" => "generic error (see message)",
        "E001" => "resource limit exceeded (source size, tokens, call depth, steps, or nesting)",
        "E002" => "unknown name (identifier, function, type, variant, or field)",
        "E003" => "type mismatch (static typing; no implicit conversions)",
        "E004" => "syntax error or malformed input/manifest",
        "E005" => "list index out of bounds at runtime",
        "E006" => "capability permission denied (default deny; grant via quand.manifest)",
        "E007" => "assertion failed (assert builtin)",
        "E008" => "assignment to immutable variable (declare with 'mut')",
        "E009" => "missing return value",
        "E010" => "match is not exhaustive or has duplicate arms",
        "E011" => "numeric runtime error (division by zero, integer overflow, non-finite float)",
        other => {
            eprintln!("quand explain: unknown code '{}'", other);
            exit(2);
        }
    };
    println!("{}: {}", code, text);
}

fn cmd_new(name: &str, template: &str) {
    if template != "cli" && template != "library" {
        eprintln!(
            "quand new: unknown template '{}' (expected cli or library)",
            template
        );
        exit(2);
    }
    if name.is_empty()
        || !name
            .chars()
            .next()
            .map(|c| c.is_ascii_lowercase())
            .unwrap_or(false)
        || !name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
    {
        eprintln!("quand new: invalid project name '{}'", name);
        exit(1);
    }
    let dir = Path::new(name);
    if dir.exists() {
        eprintln!("quand new: '{}' already exists", name);
        exit(1);
    }
    if std::fs::create_dir_all(dir).is_err() {
        eprintln!("quand new: cannot create '{}'", name);
        exit(1);
    }
    let (file, src, readme) = if template == "library" {
        (
            format!("lib.{}", ext::CANONICAL_EXTENSION),
            "fn add(a: Int, b: Int) -> Int:\n    return a + b\n".to_string(),
            format!(
                "# {}\n\nLibrary template. Create a `main.qd` that imports this library, or rename `lib.qd` and `import lib` from your entry file.\n",
                name
            ),
        )
    } else {
        (
            format!("main.{}", ext::CANONICAL_EXTENSION),
            format!("fn main():\n    print(\"Hello from {}!\")\n", name),
            format!("# {}\n\nRun with: `quand run main.qd`\n", name),
        )
    };
    let _ = std::fs::write(dir.join(file), &src);
    let _ = std::fs::write(
        dir.join("quand.manifest"),
        "# No permissions granted by default. Examples:\n# read: data\n# write: out\n# time\n# random\n",
    );
    let _ = std::fs::write(dir.join("README.md"), readme);
    println!("created {}", name);
}

fn official_url_install(base: &str) {
    let root = installer::default_root();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    match installer::install_from_url(base, &root, &trust::effective_keyring(), now) {
        Ok(rep) => {
            println!("installed SDK {} -> {}", rep.version, rep.dir.display());
            println!("active version: {}", rep.version);
        }
        Err(e) => {
            eprintln!("quand install: error[E006]: {}", e);
            exit(1);
        }
    }
}

fn run_doctor() -> bool {
    let root = installer::default_root();
    let checks = installer::doctor(&root);
    let mut all_ok = true;
    for c in &checks {
        // Diagnostic classification (fail-closed exit semantics):
        // missing production trust root is BLOCKED (not an integrity
        // FAIL, never PASS); PATH absence is a WARNING; integrity or
        // consistency failures are FAIL. Exit 1 unless every check is
        // PASS or WARNING... except BLOCKED also fails closed.
        let level = if c.ok {
            "PASS"
        } else if c.name == "trust root" {
            "BLOCKED"
        } else if c.name == "PATH contains active bin" {
            "WARNING"
        } else {
            "FAIL"
        };
        if level == "FAIL" || level == "BLOCKED" {
            all_ok = false;
        }
        println!("[{}] {}: {}", level, c.name, c.detail);
    }
    all_ok
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        usage();
        exit(2);
    }
    match args[1].as_str() {
        "version" | "--version" | "-V" => println!("quand {}", VERSION),
        "help" | "--help" | "-h" => usage(),
        "explain" => {
            if args.len() != 3 {
                usage();
                exit(2);
            }
            explain(&args[2]);
        }
        "check" => {
            if args.len() != 3 {
                usage();
                exit(2);
            }
            compile(&args[2]);
            println!("{}: ok", args[2]);
        }
        "run" => {
            let mut backend = "interpreter".to_string();
            let mut file: Option<String> = None;
            let mut no_opt = false;
            let mut i = 2;
            while i < args.len() {
                match args[i].as_str() {
                    "--backend" if i + 1 < args.len() => {
                        backend = args[i + 1].clone();
                        i += 2;
                    }
                    "--no-opt" => {
                        no_opt = true;
                        i += 1;
                    }
                    s if !s.starts_with('-') && file.is_none() => {
                        file = Some(s.to_string());
                        i += 1;
                    }
                    _ => {
                        usage();
                        exit(2);
                    }
                }
            }
            let file = match file {
                Some(f) => f,
                None => {
                    usage();
                    exit(2);
                }
            };
            let (prog, src, base) = compile(&file);
            match backend.as_str() {
                "interpreter" => {
                    let grants = load_grants(&base, true);
                    if let Err(d) = interp::run_program(&file, &prog, grants, base) {
                        print_diag(&file, &src, &d);
                        exit(1);
                    }
                }
                "irinterp" | "native" => {
                    let mut module = match lower::lower_program(&prog) {
                        Ok(m) => m,
                        Err(e) => {
                            eprintln!("quand: error[E004]: {}", e);
                            exit(1);
                        }
                    };
                    if let Err(e) = ir::verify(&module) {
                        eprintln!("quand: error[E004]: IR verification failed: {}", e);
                        exit(1);
                    }
                    if !no_opt {
                        ir::optimize(&mut module);
                    }
                    let r = if backend == "irinterp" {
                        irinterp::run_ir_program(&file, &module).map_err(|d| d.msg)
                    } else {
                        cranelift_backend::run_jit(&module)
                    };
                    if let Err(e) = r {
                        eprintln!("{}", e);
                        exit(1);
                    }
                }
                other => {
                    eprintln!("quand run: unknown backend '{}'", other);
                    exit(2);
                }
            }
        }
        "test" => {
            if args.len() != 3 {
                usage();
                exit(2);
            }
            let (prog, src, base) = compile(&args[2]);
            let grants = load_grants(&base, true);
            let mut names: Vec<String> = prog
                .funcs
                .iter()
                .filter(|f| f.name.starts_with("test_") && f.params.is_empty())
                .map(|f| f.name.clone())
                .collect();
            names.sort();
            if names.is_empty() {
                names.push("main".to_string());
            }
            let results = interp::run_test_functions(&args[2], &prog, grants, base, &names);
            let mut failed = 0;
            for (name, ok, msg) in &results {
                if *ok {
                    println!("{}: ok", name);
                } else {
                    failed += 1;
                    let _ = src;
                    println!("{}: FAIL {}", name, msg);
                }
            }
            println!("{} passed, {} failed", results.len() - failed, failed);
            if failed > 0 {
                exit(1);
            }
        }
        "fmt" => {
            let (check_only, file) = if args.len() == 4 && args[2] == "--check" {
                (true, &args[3])
            } else if args.len() == 3 {
                (false, &args[2])
            } else {
                usage();
                exit(2);
            };
            match ext::validate_entry(Path::new(file)) {
                Ok(Some(ext::SourceExt::Legacy)) => ext::warn_legacy(Path::new(file)),
                Ok(_) => {}
                Err(msg) => {
                    eprintln!("{}:1:1: error[E004]: {}", file, msg);
                    exit(1);
                }
            }
            let src = load(file);
            let prog = match parse_source(file, &src) {
                Ok(p) => p,
                Err(d) => {
                    print_diag(file, &src, &d);
                    exit(1);
                }
            };
            let formatted = fmt::format_program(&prog);
            if check_only {
                if formatted != src {
                    eprintln!("{}: error[E004]: file is not formatted", file);
                    exit(1);
                }
                println!("{}: formatted", file);
            } else if std::fs::write(file, &formatted).is_err() {
                eprintln!("{}:1:1: error[E000]: cannot write formatted file", file);
                exit(1);
            } else {
                println!("{}: formatted", file);
            }
        }
        "new" => {
            if args.len() == 3 {
                cmd_new(&args[2], "cli");
            } else if args.len() == 5 && args[3] == "--template" {
                cmd_new(&args[2], &args[4]);
            } else {
                usage();
                exit(2);
            }
        }
        "install" => {
            // Two meanings, disambiguated deterministically:
            // - SDK install: `--from <sdk-dir>` or a dir containing sdk-manifest.json
            // - Package install (legacy): a folder containing quand.pkg
            let sdk_no_channel = |args: &[String]| -> ! {
                let _ = args;
                eprintln!("quand install: error: no official release channel is configured yet");
                eprintln!("install offline from a packaged SDK: quand install --from <sdk-dir>");
                eprintln!("or set QUAND_RELEASE_BASE to the official release endpoint base URL");
                exit(1);
            };
            let do_sdk_install = |src: &Path,
                                  manifest: Option<&Path>,
                                  trust_meta: Option<&Path>| {
                let mut verified: Option<(u64, u64)> = None; // (release_sequence, metadata_version)
                if let Some(mp) = manifest {
                    // Official path: verify signature chain BEFORE any install.
                    let mtext = match std::fs::read_to_string(mp) {
                        Ok(t) => t,
                        Err(e) => {
                            eprintln!(
                                "quand install: error[E004]: cannot read manifest '{}': {}",
                                mp.display(),
                                e
                            );
                            exit(1);
                        }
                    };
                    let artifact_rel = ["bin/quand.exe", "bin/quand"]
                        .iter()
                        .find(|r| src.join(r).is_file())
                        .copied();
                    let Some(rel) = artifact_rel else {
                        eprintln!(
                            "quand install: error[E004]: SDK package has no binary under bin/"
                        );
                        exit(1);
                    };
                    let artifact = match std::fs::read(src.join(rel)) {
                        Ok(b) => b,
                        Err(e) => {
                            eprintln!("quand install: error[E004]: cannot read artifact: {}", e);
                            exit(1);
                        }
                    };
                    let now = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_secs() as i64)
                        .unwrap_or(0);
                    let root_early = installer::default_root();
                    let stored = match installer::load_trust_state(&root_early) {
                        Ok(s) => s,
                        Err(e) => {
                            eprintln!("quand install: error[E006]: trust state unreadable, refusing official install: {}", e);
                            exit(1);
                        }
                    };
                    let mut ring = trust::effective_keyring();
                    let mut policy_min = 0u64;
                    let mut meta_version = stored.metadata_version;
                    if let Some(tp) = trust_meta {
                        let ttext = match std::fs::read_to_string(tp) {
                            Ok(t) => t,
                            Err(e) => {
                                eprintln!("quand install: error[E004]: cannot read trust metadata '{}': {}", tp.display(), e);
                                exit(1);
                            }
                        };
                        match trust::verify_trust_metadata(&ttext, &ring, now) {
                            Ok(policy) => {
                                if policy.metadata_version < stored.metadata_version {
                                    eprintln!("quand install: error[E006]: trust metadata rollback rejected (metadata_version {} < stored {})", policy.metadata_version, stored.metadata_version);
                                    exit(1);
                                }
                                policy_min = policy.min_release_sequence;
                                meta_version = policy.metadata_version;
                                ring.delegated = policy.keys.clone();
                            }
                            Err(e) => {
                                eprintln!("quand install: error[E006]: trust metadata verification failed: {}", e);
                                exit(1);
                            }
                        }
                    }
                    let env_min: u64 = std::env::var("QUAND_MIN_SEQUENCE")
                        .ok()
                        .and_then(|s| s.parse().ok())
                        .unwrap_or(0);
                    let min_seq =
                        trust::effective_min_sequence(policy_min, stored.highest_sequence, env_min);
                    match trust::verify(&mtext, &artifact, &ring, now, min_seq) {
                        Ok(rep) => {
                            println!(
                                "signature verified: key {} (release {} seq {})",
                                rep.key_id, rep.release_version, rep.release_sequence
                            );
                            verified = Some((rep.release_sequence, meta_version));
                        }
                        Err(e) => {
                            eprintln!(
                                "quand install: error[E006]: trust verification failed: {}",
                                e
                            );
                            exit(1);
                        }
                    }
                } else {
                    eprintln!("warning: installing unsigned local package (integrity checksums verified; authenticity NOT verified)");
                }
                let root = installer::default_root();
                match installer::install_from(src, &root) {
                    Ok(rep) => {
                        println!("installed SDK {} -> {}", rep.version, rep.dir.display());
                        println!("active version: {}", rep.version);
                        if let Some((seq, metav)) = verified {
                            if let Ok(mut st) = installer::load_trust_state(&root) {
                                st.highest_sequence = st.highest_sequence.max(seq);
                                st.metadata_version = st.metadata_version.max(metav);
                                let _ = installer::save_trust_state(&root, &st);
                            }
                        }
                    }
                    Err(e) => {
                        eprintln!("quand install: error[E004]: {}", e);
                        exit(1);
                    }
                }
            };
            if args.len() == 4 && args[2] == "--from-zip" {
                let root = installer::default_root();
                eprintln!("warning: installing unsigned local ZIP package (integrity checksums verified; authenticity NOT verified)");
                match installer::install_from_zip_file(Path::new(&args[3]), &root) {
                    Ok(rep) => {
                        println!("installed SDK {} -> {}", rep.version, rep.dir.display());
                        println!("active version: {}", rep.version);
                    }
                    Err(e) => {
                        eprintln!("quand install: error[E004]: {}", e);
                        exit(1);
                    }
                }
            } else if args.len() == 4 && args[2] == "--url" {
                official_url_install(&args[3]);
            } else if args.len() == 8
                && args[2] == "--from"
                && args[4] == "--manifest"
                && args[6] == "--trust-metadata"
            {
                do_sdk_install(
                    Path::new(&args[3]),
                    Some(Path::new(&args[5])),
                    Some(Path::new(&args[7])),
                );
            } else if args.len() == 6 && args[2] == "--from" && args[4] == "--manifest" {
                do_sdk_install(Path::new(&args[3]), Some(Path::new(&args[5])), None);
            } else if args.len() == 4 && args[2] == "--from" {
                do_sdk_install(Path::new(&args[3]), None, None);
            } else if args.len() == 5 && args[3] == "--manifest" {
                do_sdk_install(Path::new(&args[2]), Some(Path::new(&args[4])), None);
            } else if args.len() == 2 {
                match std::env::var("QUAND_RELEASE_BASE") {
                    Ok(base) if !base.trim().is_empty() => official_url_install(&base),
                    _ => sdk_no_channel(&args),
                }
            } else if args.len() == 3 {
                let p = Path::new(&args[2]);
                let looks_version = args[2] == "latest"
                    || args[2]
                        .chars()
                        .next()
                        .map(|c| c.is_ascii_digit())
                        .unwrap_or(false);
                if p.join("sdk-manifest.json").exists() {
                    do_sdk_install(p, None, None);
                } else if looks_version && !p.exists() {
                    sdk_no_channel(&args);
                } else {
                    match pkg::install(p, Path::new(".quand/packages")) {
                        Ok(m) => println!("{}", m),
                        Err(e) => {
                            eprintln!("quand install: error: {}", e);
                            exit(1);
                        }
                    }
                }
            } else {
                usage();
                exit(2);
            }
        }
        "list" => {
            let root = installer::default_root();
            let versions = installer::list_versions(&root);
            if versions.is_empty() {
                println!("no SDK versions installed");
                println!("install one with: quand install --from <sdk-dir>");
            } else {
                let active = installer::active_version(&root);
                for v in &versions {
                    if active.as_deref() == Some(v.as_str()) {
                        println!("{} (active)", v);
                    } else {
                        println!("{}", v);
                    }
                }
            }
        }
        "use" => {
            if args.len() != 3 {
                usage();
                exit(2);
            }
            let root = installer::default_root();
            match installer::use_version(&root, &args[2]) {
                Ok(()) => println!("active version: {}", args[2]),
                Err(e) => {
                    eprintln!("quand use: error: {}", e);
                    exit(1);
                }
            }
        }
        "rollback" => {
            if args.len() != 2 {
                usage();
                exit(2);
            }
            let root = installer::default_root();
            match installer::rollback(&root) {
                Ok(rep) => {
                    println!("rolled back: {} -> {}", rep.from, rep.to);
                    println!("active version: {}", rep.to);
                }
                Err(e) => {
                    eprintln!("quand rollback: error: {}", e);
                    exit(1);
                }
            }
        }
        "uninstall" => {
            if args.len() != 3 {
                usage();
                exit(2);
            }
            let root = installer::default_root();
            match installer::uninstall(&root, &args[2]) {
                Ok(()) => println!("uninstalled SDK {}", args[2]),
                Err(e) => {
                    eprintln!("quand uninstall: error: {}", e);
                    exit(1);
                }
            }
        }
        "update" => {
            let root = installer::default_root();
            if args.len() == 4 && args[2] == "--url" {
                official_url_install(&args[3]);
            } else if args.len() == 4 && args[2] == "--from" {
                eprintln!("warning: installing unsigned local package (integrity checksums verified; authenticity NOT verified)");
                match installer::install_from(Path::new(&args[3]), &root) {
                    Ok(rep) => {
                        println!("updated SDK -> {}", rep.version);
                        println!("active version: {}", rep.version);
                    }
                    Err(e) => {
                        eprintln!("quand update: error[E004]: {}", e);
                        exit(1);
                    }
                }
            } else if args.len() == 3 && args[2] == "--check" {
                match installer::active_version(&root) {
                    Some(v) => println!("active SDK version: {}", v),
                    None => println!("no active SDK version installed"),
                }
                println!("release channel: not configured (offline installs only: quand update --from <sdk-dir>)");
            } else if args.len() == 2 {
                match std::env::var("QUAND_RELEASE_BASE") {
                    Ok(base) if !base.trim().is_empty() => official_url_install(&base),
                    _ => {
                        eprintln!(
                            "quand update: error: no official release channel is configured yet"
                        );
                        eprintln!(
                            "update offline from a packaged SDK: quand update --from <sdk-dir>"
                        );
                        eprintln!(
                            "or set QUAND_RELEASE_BASE to the official release endpoint base URL"
                        );
                        exit(1);
                    }
                }
            } else {
                usage();
                exit(2);
            }
        }
        "doctor" => {
            if !run_doctor() {
                exit(1);
            }
        }
        "verify" => {
            if args.len() != 3 {
                usage();
                exit(2);
            }
            let dir = Path::new(&args[2]);
            // installed dir is <root>/<name>-<version>; lockfile is <root>/<name>.lock.
            let folder_name = dir
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            let pkg_name = folder_name
                .rsplit_once('-')
                .map(|(n, _)| n.to_string())
                .unwrap_or_else(|| folder_name.clone());
            let lock = dir
                .parent()
                .map(|p| p.join(format!("{}.lock", pkg_name)))
                .unwrap_or_else(|| Path::new(".quand/packages").join(format!("{}.lock", pkg_name)));
            match pkg::verify(dir, &lock) {
                Ok(m) => println!("{}", m),
                Err(e) => {
                    eprintln!("quand verify: error: {}", e);
                    exit(1);
                }
            }
        }
        "build" => {
            let mut profile = "dev".to_string();
            let mut out: Option<String> = None;
            let mut entry: Option<String> = None;
            let mut backend = "interpreter".to_string();
            let mut no_opt = false;
            let mut i = 2;
            while i < args.len() {
                match args[i].as_str() {
                    "--profile" if i + 1 < args.len() => {
                        profile = args[i + 1].clone();
                        i += 2;
                    }
                    "-o" if i + 1 < args.len() => {
                        out = Some(args[i + 1].clone());
                        i += 2;
                    }
                    "--backend" if i + 1 < args.len() => {
                        backend = args[i + 1].clone();
                        i += 2;
                    }
                    "--no-opt" => {
                        no_opt = true;
                        i += 1;
                    }
                    s if !s.starts_with('-') && entry.is_none() => {
                        entry = Some(s.to_string());
                        i += 1;
                    }
                    _ => {
                        usage();
                        exit(2);
                    }
                }
            }
            if profile != "dev" && profile != "release" {
                eprintln!(
                    "quand build: unknown profile '{}' (expected dev or release)",
                    profile
                );
                exit(2);
            }
            let entry = match entry {
                Some(e) => e,
                None => {
                    usage();
                    exit(2);
                }
            };
            match build::build(&entry, &profile, out.as_deref(), &backend, !no_opt) {
                Ok(m) => println!("{}", m),
                Err(e) => {
                    eprintln!("quand build: error[E004]: {}", e);
                    exit(1);
                }
            }
        }
        "clean" => {
            if args.len() != 3 {
                usage();
                exit(2);
            }
            match build::clean(&args[2]) {
                Ok(m) => println!("{}", m),
                Err(e) => {
                    eprintln!("quand clean: error: {}", e);
                    exit(1);
                }
            }
        }
        "sdk" => {
            if args.len() == 3 && args[2] == "info" {
                println!("quand {}", VERSION);
                println!("compiler: {}", build::COMPILER_VERSION);
                println!(
                    "platform: {}-{}",
                    std::env::consts::OS,
                    std::env::consts::ARCH
                );
                println!("canonical extension: .{}", ext::CANONICAL_EXTENSION);
                println!("legacy extension: .{}", ext::LEGACY_EXTENSION);
                println!("backends: interpreter, irinterp, native (Int/Bool/Unit subset)");
            } else if args.len() == 3 && args[2] == "version" {
                println!("quand {}", VERSION);
            } else if args.len() == 3 && args[2] == "doctor" {
                if !run_doctor() {
                    exit(1);
                }
            } else if args.len() == 3 && args[2] == "list" {
                let root = installer::default_root();
                let versions = installer::list_versions(&root);
                if versions.is_empty() {
                    println!("no SDK versions installed");
                } else {
                    let active = installer::active_version(&root);
                    for v in &versions {
                        if active.as_deref() == Some(v.as_str()) {
                            println!("{} (active)", v);
                        } else {
                            println!("{}", v);
                        }
                    }
                }
            } else if args.len() == 3 && args[2] == "path" {
                let root = installer::default_root();
                println!("root: {}", root.display());
                match installer::active_version(&root) {
                    Some(v) => println!("active: {}", root.join("versions").join(&v).display()),
                    None => println!("active: (none)"),
                }
            } else if args.len() == 4 && args[2] == "verify" {
                let dir = Path::new(&args[3]);
                match installer::verify_checksums(dir) {
                    Ok(()) => {
                        let manifest = std::fs::read_to_string(dir.join("sdk-manifest.json"))
                            .unwrap_or_default();
                        let ver = installer::manifest_cli_version(&manifest)
                            .unwrap_or_else(|| "?".into());
                        println!(
                            "SDK package verified: {} (cli_version {})",
                            dir.display(),
                            ver
                        );
                    }
                    Err(e) => {
                        eprintln!("quand sdk verify: error[E004]: {}", e);
                        exit(1);
                    }
                }
            } else {
                eprintln!("usage: quand sdk info|version|doctor|list|path|verify <sdk-dir>");
                exit(2);
            }
        }
        "trust" => {
            if args.len() == 3 && args[2] == "status" {
                let ring = trust::effective_keyring();
                println!(
                    "Root of Trust       : {}",
                    if ring.configured() {
                        "CONFIGURED"
                    } else {
                        "NOT CONFIGURED"
                    }
                );
                println!(
                    "Trusted Keys        : {}",
                    ring.keys.iter().filter(|k| !k.revoked).count()
                );
                println!("Revoked Keys        : {}", ring.revoked_count());
                println!("Signature Engine    : AVAILABLE (ed25519)");
                println!(
                    "Production roots    : {} embedded",
                    trust::PRODUCTION_ROOT_KEYS.len()
                );
                if std::env::var("QUAND_TRUST_ROOT_FILE").is_ok() {
                    println!("Developer trust file: loaded (QUAND_TRUST_ROOT_FILE)");
                }
            } else if (args.len() == 5 || (args.len() == 7 && args[5] == "--trust-metadata"))
                && args[2] == "verify"
            {
                let mtext = match std::fs::read_to_string(&args[3]) {
                    Ok(t) => t,
                    Err(e) => {
                        eprintln!("quand trust verify: error: cannot read manifest: {}", e);
                        exit(1);
                    }
                };
                let artifact = match std::fs::read(&args[4]) {
                    Ok(b) => b,
                    Err(e) => {
                        eprintln!("quand trust verify: error: cannot read artifact: {}", e);
                        exit(1);
                    }
                };
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs() as i64)
                    .unwrap_or(0);
                let mut ring = trust::effective_keyring();
                let mut policy_min = 0u64;
                if args.len() == 7 {
                    let ttext = match std::fs::read_to_string(&args[6]) {
                        Ok(t) => t,
                        Err(e) => {
                            eprintln!(
                                "quand trust verify: error: cannot read trust metadata: {}",
                                e
                            );
                            exit(1);
                        }
                    };
                    match trust::verify_trust_metadata(&ttext, &ring, now) {
                        Ok(policy) => {
                            policy_min = policy.min_release_sequence;
                            ring.delegated = policy.keys.clone();
                        }
                        Err(e) => {
                            eprintln!("quand trust verify: error[E006]: trust metadata: {}", e);
                            exit(1);
                        }
                    }
                }
                let env_min: u64 = std::env::var("QUAND_MIN_SEQUENCE")
                    .ok()
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(0);
                let min_seq = trust::effective_min_sequence(policy_min, 0, env_min);
                match trust::verify(&mtext, &artifact, &ring, now, min_seq) {
                    Ok(rep) => {
                        println!("INTEGRITY_VERIFIED      : yes");
                        println!("SIGNATURE_VERIFIED      : yes");
                        println!("TRUSTED_SIGNER_VERIFIED : yes");
                        println!("RELEASE_POLICY_VERIFIED : yes");
                        println!(
                            "release: {} seq {} key {}",
                            rep.release_version, rep.release_sequence, rep.key_id
                        );
                    }
                    Err(e) => {
                        eprintln!("quand trust verify: error[E006]: {}", e);
                        exit(1);
                    }
                }
            } else {
                eprintln!("usage: quand trust status | quand trust verify <manifest> <artifact>");
                exit(2);
            }
        }
        other => {
            eprintln!("quand: unknown command '{}'", other);
            usage();
            exit(2);
        }
    }
}
