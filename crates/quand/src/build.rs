//! Build system (Phase 1): dependency graph from `import`, content-addressed
//! local cache, parallel parsing, deterministic bundle artifact.

use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::Instant;

const MAX_SOURCE_BYTES: usize = 1_048_576;
const MAX_MODULES: usize = 64;

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    let mut s = String::with_capacity(64);
    for b in h.finalize() {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

struct Discovered {
    path: PathBuf,
    src: String,
}

fn scan_imports(src: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in src.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("import ") {
            let name = rest.split_whitespace().next().unwrap_or("");
            if !name.is_empty() {
                out.push(name.to_string());
            }
        }
    }
    out
}

fn visit(
    path: &Path,
    dir: &Path,
    stack: &mut Vec<PathBuf>,
    seen: &mut HashSet<PathBuf>,
    order: &mut Vec<Discovered>,
) -> Result<(), String> {
    let canon = std::fs::canonicalize(path)
        .map_err(|_| format!("cannot read module file '{}'", path.display()))?;
    if stack.contains(&canon) {
        return Err(format!("circular import detected at '{}'", path.display()));
    }
    if seen.contains(&canon) {
        return Ok(());
    }
    crate::ext::warn_legacy(&canon);
    if order.len() >= MAX_MODULES {
        return Err(format!("too many modules (maximum {})", MAX_MODULES));
    }
    let src = std::fs::read_to_string(&canon)
        .map_err(|_| format!("cannot read module file '{}'", path.display()))?;
    if src.len() > MAX_SOURCE_BYTES {
        return Err(format!("source file too large: '{}'", path.display()));
    }
    stack.push(canon.clone());
    for dep in scan_imports(&src) {
        let dep_path = crate::ext::resolve_module(dir, &dep)?;
        let dep_canon = std::fs::canonicalize(&dep_path)
            .map_err(|_| format!("cannot load module '{}'", dep))?;
        if !dep_canon.starts_with(dir) {
            return Err(format!("module '{}' escapes the project directory", dep));
        }
        visit(&dep_canon, dir, stack, seen, order)?;
    }
    stack.pop();
    seen.insert(canon.clone());
    order.push(Discovered { path: canon, src });
    Ok(())
}

struct Manifest {
    profile: String,
    key: String,
    modules: BTreeMap<String, String>,
    bundle_file: String,
    bundle_hash: String,
}

fn read_manifest(path: &Path) -> Option<Manifest> {
    let text = std::fs::read_to_string(path).ok()?;
    let mut m = Manifest {
        profile: String::new(),
        key: String::new(),
        modules: BTreeMap::new(),
        bundle_file: String::new(),
        bundle_hash: String::new(),
    };
    for line in text.lines() {
        let mut it = line.splitn(3, ' ');
        match it.next() {
            Some("profile") => m.profile = it.next().unwrap_or("").to_string(),
            Some("key") => m.key = it.next().unwrap_or("").to_string(),
            Some("bundle") => {
                m.bundle_file = it.next().unwrap_or("").to_string();
                m.bundle_hash = it.next().unwrap_or("").to_string();
            }
            Some("module") => {
                if let (Some(rel), Some(hash)) = (it.next(), it.next()) {
                    m.modules.insert(rel.to_string(), hash.to_string());
                }
            }
            _ => {}
        }
    }
    Some(m)
}

pub const COMPILER_VERSION: &str = "quandc-phase2-1";

pub fn build(
    entry: &str,
    profile: &str,
    out: Option<&str>,
    backend: &str,
    opt: bool,
) -> Result<String, String> {
    if backend != "interpreter" && backend != "native" {
        return Err(format!(
            "unknown backend '{}' (expected interpreter or native)",
            backend
        ));
    }
    crate::ext::validate_entry(Path::new(entry))?;
    let started = Instant::now();
    let entry_path = Path::new(entry);
    let base = entry_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
        .to_path_buf();
    let base_canon = std::fs::canonicalize(&base)
        .map_err(|_| format!("cannot resolve project directory for '{}'", entry))?;
    let entry_canon = std::fs::canonicalize(entry_path)
        .map_err(|_| format!("cannot read entry file '{}'", entry))?;

    // Dependency graph (post-order: dependencies first, entry last).
    let mut order: Vec<Discovered> = Vec::new();
    let mut seen = HashSet::new();
    let mut stack = Vec::new();
    visit(&entry_canon, &base_canon, &mut stack, &mut seen, &mut order)?;

    // Content hashes per module (relative path -> sha256).
    let mut hashes: BTreeMap<String, String> = BTreeMap::new();
    for d in &order {
        let rel = d
            .path
            .strip_prefix(&base_canon)
            .map_err(|_| "module outside project directory".to_string())?
            .to_string_lossy()
            .replace('\\', "/");
        hashes.insert(rel, sha256_hex(d.src.as_bytes()));
    }
    let target = format!("{}-{}", std::env::consts::ARCH, std::env::consts::OS);
    let mut key_input = format!(
        "profile:{}\nbackend:{}\ncompiler:{}\ntarget:{}\nopt:{}\n",
        profile, backend, COMPILER_VERSION, target, opt
    );
    for (rel, h) in &hashes {
        key_input.push_str(&format!("{} {}\n", rel, h));
    }
    let key = sha256_hex(key_input.as_bytes());

    let out_path: PathBuf = match out {
        Some(o) => PathBuf::from(o),
        None => {
            if backend == "native" {
                entry_path.with_extension(if cfg!(windows) { "exe" } else { "" })
            } else {
                entry_path.with_extension("qbuild")
            }
        }
    };
    let cache_dir = base_canon.join(".quand-cache");
    let manifest_path = cache_dir.join("manifest.txt");
    let had_manifest = manifest_path.exists();
    if let Some(m) = read_manifest(&manifest_path) {
        if m.key == key && m.profile == profile && m.modules == hashes {
            let cached_bundle = cache_dir.join(&m.bundle_file);
            if let Ok(bytes) = std::fs::read(&cached_bundle) {
                if sha256_hex(&bytes) == m.bundle_hash {
                    std::fs::write(&out_path, &bytes)
                        .map_err(|e| format!("cannot write output: {}", e))?;
                    return Ok(format!(
                        "build: cache hit ({} modules, profile {}, verified in {}ms)\n{}",
                        order.len(),
                        profile,
                        started.elapsed().as_millis(),
                        out_path.display()
                    ));
                }
            }
        }
    }

    // Parse all modules in parallel (scoped threads; order preserved).
    let entry_str = entry.to_string();
    let parsed: Vec<Result<crate::ast::Program, String>> = std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for d in &order {
            let path_str = d.path.to_string_lossy().to_string();
            let src_ref = &d.src;
            handles.push(scope.spawn(move || {
                let toks = crate::lexer::lex(&path_str, src_ref).map_err(|e| e.to_string())?;
                crate::parser::parse(&path_str, &toks).map_err(|e| e.to_string())
            }));
        }
        handles
            .into_iter()
            .map(|h| h.join().map_err(|_| "parser thread panicked".to_string())?)
            .collect()
    });
    let mut merged = crate::ast::Program {
        funcs: Vec::new(),
        structs: Vec::new(),
        enums: Vec::new(),
        imports: Vec::new(),
    };
    let mut module_names: Vec<String> = Vec::new();
    for (d, p) in order.iter().zip(parsed) {
        let rel = d
            .path
            .strip_prefix(&base_canon)
            .map(|r| r.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
        module_names.push(rel);
        let prog = p?;
        merged.funcs.extend(prog.funcs);
        merged.structs.extend(prog.structs);
        merged.enums.extend(prog.enums);
    }
    crate::checker::check(&entry_str, &merged).map_err(|e| e.to_string())?;

    std::fs::create_dir_all(&cache_dir).map_err(|e| format!("cannot create cache dir: {}", e))?;
    let artifact: Vec<u8>;
    let bundle_file: String;
    if backend == "native" {
        artifact = build_native_executable(&merged, &cache_dir, opt)?;
        bundle_file = format!("bundle-{}.exe", &key[..16]);
    } else {
        let mut bundle = format!(
            "# quand build artifact v1\n# profile: {}\n# modules: {}\n",
            profile,
            module_names.join(", ")
        );
        bundle.push_str(&crate::fmt::format_program(&merged));
        artifact = bundle.into_bytes();
        bundle_file = format!("bundle-{}.qbuild", &key[..16]);
    }
    let bundle_hash = sha256_hex(&artifact);
    std::fs::write(cache_dir.join(&bundle_file), &artifact)
        .map_err(|e| format!("cannot write cache bundle: {}", e))?;
    let mut manifest = format!(
        "profile {}\nkey {}\nbundle {} {}\n",
        profile, key, bundle_file, bundle_hash
    );
    for (rel, h) in &hashes {
        manifest.push_str(&format!("module {} {}\n", rel, h));
    }
    std::fs::write(&manifest_path, manifest)
        .map_err(|e| format!("cannot write cache manifest: {}", e))?;
    std::fs::write(&out_path, &artifact).map_err(|e| format!("cannot write output: {}", e))?;

    let kind = if had_manifest { "incremental" } else { "cold" };
    Ok(format!(
        "build: compiled {} modules ({}) in {}ms\n{}",
        order.len(),
        kind,
        started.elapsed().as_millis(),
        out_path.display()
    ))
}

fn dos_path(p: &Path) -> String {
    let s = p.to_string_lossy().to_string();
    s.strip_prefix(r"\\?\").map(|x| x.to_string()).unwrap_or(s)
}

fn build_native_executable(
    merged: &crate::ast::Program,
    cache_dir: &Path,
    opt: bool,
) -> Result<Vec<u8>, String> {
    let mut module = crate::lower::lower_program(merged)?;
    crate::ir::verify(&module)?;
    if opt {
        crate::ir::optimize(&mut module);
        crate::ir::verify(&module)?;
    }
    let obj = crate::cranelift_backend::compile_to_object(&module)?;
    let obj_path = cache_dir.join("native_prog.o");
    std::fs::write(&obj_path, &obj).map_err(|e| format!("cannot write object: {}", e))?;
    // runtime C object via gcc (MinGW/system compiler); BLOCKED if unavailable.
    let rt_c = cache_dir.join("native_rt.c");
    std::fs::write(&rt_c, include_str!("../runtime/native_rt.c"))
        .map_err(|e| format!("cannot write runtime source: {}", e))?;
    let rt_o = cache_dir.join("native_rt.o");
    let gcc_ok = std::process::Command::new("gcc")
        .args(["-c", &dos_path(&rt_c), "-o", &dos_path(&rt_o)])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !gcc_ok {
        return Err(format!(
            "BLOCKED: gcc not available to link native executable; object file kept at {}",
            obj_path.display()
        ));
    }
    let exe_tmp = cache_dir.join("native_prog_linked.exe");
    let link_ok = std::process::Command::new("gcc")
        .args([
            &dos_path(&obj_path),
            &dos_path(&rt_o),
            "-o",
            &dos_path(&exe_tmp),
        ])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !link_ok {
        return Err(format!(
            "BLOCKED: linking failed (gcc); object file kept at {}",
            obj_path.display()
        ));
    }
    std::fs::read(&exe_tmp).map_err(|e| format!("cannot read linked executable: {}", e))
}

pub fn clean(target: &str) -> Result<String, String> {
    let p = Path::new(target);
    let dir = if p.is_dir() {
        p.to_path_buf()
    } else {
        p.parent().unwrap_or_else(|| Path::new(".")).to_path_buf()
    };
    let base = std::fs::canonicalize(&dir).unwrap_or(dir);
    let cache = base.join(".quand-cache");
    if cache.exists() {
        std::fs::remove_dir_all(&cache).map_err(|e| format!("cannot remove cache: {}", e))?;
        Ok(format!("clean: removed {}", cache.display()))
    } else {
        Ok(format!("clean: nothing to clean ({})", cache.display()))
    }
}
