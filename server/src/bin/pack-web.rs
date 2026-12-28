use std::{
    error::Error,
    fs,
    io::{self, Write},
    path::Path,
    process::{Command, Stdio},
};

fn main() -> Result<(), Box<dyn Error>> {
    let extensions = build_extensions()?;
    let status = Command::new("nsh")
        .args(["package", "web", "--target", "web", "--out", "dist"])
        .status()?;
    if !status.success() {
        return Err(format!("nsh package exited with {status}").into());
    }

    let root = Path::new("dist/NetCare AI");
    let extension_dir = root.join("extensions");
    fs::create_dir_all(&extension_dir)?;
    for (name, executable) in &extensions {
        let path = extension_dir.join(format!("{name}.wasm"));
        fs::copy(executable, &path)?;
        let mut gzip = flate2::write::GzEncoder::new(
            fs::File::create(path.with_extension("wasm.gz"))?,
            flate2::Compression::best(),
        );
        io::copy(&mut fs::File::open(&path)?, &mut gzip)?;
        gzip.finish()?;
    }
    let index = root.join("index.html");
    let html = fs::read_to_string(&index)?;
    let loading = r#"<div class="spinner" aria-label="Loading"></div>"#;
    if !html.contains(loading) {
        return Err("NSH loading element was not found in index.html".into());
    }
    let startup = html
        .lines()
        .find_map(|line| {
            line.strip_prefix(r#"<script type="module" src="nsh-start."#)
                .and_then(|line| line.strip_suffix(r#""></script>"#))
        })
        .ok_or("NSH startup module was not found in index.html")?;
    let html = html.replacen(
        loading,
        r#"<strong>NetCare AI</strong><span>Loading workspace&hellip;</span><div class="spinner" aria-hidden="true"></div>"#,
        1,
    ).replacen(
        "</head>",
        &format!(concat!(
            "<link rel=\"modulepreload\" href=\"nsh-start.{}\">\n",
            "<link rel=\"preload\" as=\"fetch\" crossorigin href=\"extensions/shell.wasm\">\n",
            "<link rel=\"preload\" as=\"fetch\" crossorigin href=\"extensions/messages.wasm\">\n",
            "</head>",
        ), startup),
        1,
    );
    fs::write(&index, html)?;
    // The NSH gzip copy still contains the original HTML.
    remove_if_present(&index.with_extension("html.gz"))?;

    let mut saved = 0;
    precompress(root, &mut saved)?;
    println!("Packaged {} standalone Wasm extensions", extensions.len());
    println!("Brotli quality 11 saved {saved} bytes vs. uncompressed assets");
    Ok(())
}

fn build_extensions() -> Result<Vec<(String, String)>, Box<dyn Error>> {
    let output = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
        .args([
            "build",
            "--locked",
            "-p",
            "netcare-ext-*",
            "--bins",
            "--profile",
            "web-extension",
            "--target",
            "wasm32-unknown-unknown",
            "--message-format=json-render-diagnostics",
        ])
        .stderr(Stdio::inherit())
        .output()?;
    let mut extensions = Vec::new();
    for line in str::from_utf8(&output.stdout)?.lines() {
        let message: serde_json::Value = serde_json::from_str(line)?;
        if let Some(diagnostic) = message["message"]["rendered"].as_str() {
            eprint!("{diagnostic}");
        }
        if message["reason"] != "compiler-artifact" {
            continue;
        }
        if let (Some(name), Some(executable)) = (
            message["target"]["name"].as_str(),
            message["executable"].as_str(),
        ) {
            if executable.ends_with(".wasm") {
                extensions.push((name.to_owned(), executable.to_owned()));
            }
        }
    }
    if !output.status.success()
        || !["shell", "messages"]
            .iter()
            .all(|id| extensions.iter().any(|(name, _)| name == id))
    {
        return Err("Could not build the shell and start-page Wasm extensions".into());
    }
    Ok(extensions)
}

fn precompress(directory: &Path, saved: &mut usize) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        let kind = entry.file_type()?;
        if kind.is_dir() {
            precompress(&path, saved)?;
            continue;
        }
        let extension = path.extension().and_then(|value| value.to_str());
        if !kind.is_file()
            || !matches!(
                extension,
                Some(
                    "wasm"
                        | "js"
                        | "mjs"
                        | "css"
                        | "html"
                        | "json"
                        | "webmanifest"
                        | "svg"
                        | "txt"
                        | "map"
                        | "bin"
                )
            )
        {
            continue;
        }
        let bytes = fs::read(&path)?;
        let mut sidecar = path.as_os_str().to_owned();
        sidecar.push(".br");
        let sidecar = Path::new(&sidecar);
        let mut compressed = Vec::new();
        let params = brotli::enc::BrotliEncoderParams {
            quality: 11,
            lgwin: 24,
            size_hint: bytes.len(),
            ..Default::default()
        };
        brotli::BrotliCompress(&mut bytes.as_slice(), &mut compressed, &params)?;
        if compressed.len() < bytes.len() {
            let mut temp = tempfile::NamedTempFile::new_in(directory)?;
            temp.write_all(&compressed)?;
            temp.as_file()
                .set_permissions(entry.metadata()?.permissions())?;
            temp.persist(sidecar)?;
            *saved += bytes.len() - compressed.len();
        } else {
            remove_if_present(sidecar)?;
        }
    }
    Ok(())
}

fn remove_if_present(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}
