use std::env;
use std::error::Error;
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;
use std::process::Stdio;

const TOKEN_VAR: &str = "AOC_SESSION_TOKEN";

fn main() -> Result<(), Box<dyn Error>> {
    let session_token = get_session_token().map_err(|error| {
        format!(
            "Failed to get session token: {error}. Set {TOKEN_VAR} or pass \
             the token as an argument",
        )
    })?;

    for day in read_days()? {
        let url = format!("https://adventofcode.com/2026/day/{day}/input");
        let output_path = manifest_dir().join(format!("res/day-{day:02}.txt"));

        if output_path.exists() {
            eprintln!("skipping day {day} (already exists)");

            continue;
        }

        eprintln!("fetching day {day}");

        let output = Command::new("curl")
            .arg(url)
            .arg("--cookie")
            .arg(format!("session={session_token}"))
            .stdout(Stdio::piped())
            .spawn()?
            .wait_with_output()?;

        if !output.status.success() {
            let msg = if let Some(code) = output.status.code() {
                format!("`curl` process exited with status code {code}")
            } else {
                "`curl` process terminated by signal".to_owned()
            };

            return Err(msg.into());
        }

        let text = String::from_utf8(output.stdout)
            .expect("`curl` output should be UTF-8");

        // Trim any trailing whitespace
        fs::write(output_path, text.trim())?;
    }

    Ok(())
}

fn manifest_dir() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn get_session_token() -> Result<String, Box<dyn Error>> {
    if let Some(arg) = env::args().nth(1) {
        return Ok(arg);
    }

    Ok(env::var(TOKEN_VAR)?)
}

fn read_days() -> io::Result<impl Iterator<Item = usize>> {
    let bin_dir = manifest_dir().join("src/bin");

    fs::read_dir(bin_dir).map(|results| {
        results.flat_map(|result| {
            result
                .ok()?
                .file_name()
                .to_str()?
                .strip_prefix("day-")?
                .strip_suffix(".rs")?
                .parse()
                .ok()
        })
    })
}
