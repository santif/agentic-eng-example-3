use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn exercise(base: &str, path: &str, case: &specctl::Case) -> Result<()> {
    let mut child = Command::new("curl")
        .args([
            "--disable",
            "--silent",
            "--show-error",
            "--max-time",
            "5",
            "--noproxy",
            "*",
            "--header",
            &format!("Content-Type: {}", case.media_type),
            "--header",
            "Accept: application/json",
            "--data-binary",
            "@-",
            "--write-out",
            "\n%{http_code}\n%{content_type}",
            "--url",
            &format!("{base}{path}"),
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    child
        .stdin
        .take()
        .unwrap()
        .write_all(case.body().as_bytes())?;
    let response = child.wait_with_output()?;
    if !response.status.success() {
        return Err(format!("curl: {}", response.status).into());
    }
    let raw = String::from_utf8(response.stdout)?;
    let (rest, media) = raw.rsplit_once('\n').ok_or("missing Content-Type")?;
    let (body, status) = rest.rsplit_once('\n').ok_or("missing HTTP status")?;
    case.compare(status.parse()?, media, &serde_json::from_str(body)?)
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let trace = specctl::check(Path::new("."))?;
    match args.as_slice() {
        [cmd] if cmd == "check" => {
            for op in &trace.operations {
                println!(
                    "[OK] {} → {} POST {} · {} examples",
                    op.requirement,
                    op.id,
                    op.path,
                    op.cases.len()
                );
            }
        }
        [cmd] if cmd == "trace" => println!("{}", serde_json::to_string_pretty(&trace)?),
        [cmd, base] if cmd == "probe" => {
            base.strip_prefix("http://127.0.0.1:")
                .ok_or("probe expects a loopback URL with an explicit port")?
                .parse::<u16>()?;
            for op in &trace.operations {
                for case in &op.cases {
                    exercise(base, &op.path, case)
                        .map_err(|e| format!("{} {}: {e}", op.id, case.id))?;
                    println!("[OK] {} {} HTTP {}", op.id, case.id, case.status);
                }
            }
        }
        _ => return Err("usage: specctl check | trace | probe http://127.0.0.1:PORT".into()),
    }
    Ok(())
}
