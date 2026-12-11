//! End-to-end check: a real `app().run()` keeps its sessions in horton.
//!
//! A session survives a clean restart and a `kill -9` (`sync = true`: a
//! reply means that the write is on disk). Unix only. Needs `curl`.

use std::path::{Path, PathBuf};
use std::time::Duration;

use smop::prelude::*;

/// The port of the example app.
const PORT: u16 = 3917;

/// A running `visits` example.
struct App {
    child: sh::ChildProcess,
}

impl App {
    /// Starts the example and waits for a 2xx health reply. Autumn binds the
    /// port before the startup hooks run, and answers 503 until they finish.
    fn start(root: &Path) -> Result<Self> {
        let child = sh::cmd(root.join("target/debug/examples/visits"))
            .env("AUTUMN_SERVER__PORT", PORT.to_string())
            .dir(root)
            .stdout_append(log(root))
            .stderr_to_stdout()
            .spawn()?;
        let healthy = || {
            sh::cmd("curl")
                .args(["-sf", "-o", "/dev/null"])
                .arg(format!("localhost:{PORT}/actuator/health"))
                .quiet()
                .success()
                .unwrap_or(false)
        };
        if sh::wait_until(Duration::from_secs(30), healthy).is_err() {
            print_log(root);
            bail!("the app did not start");
        }
        Ok(Self { child })
    }

    /// Sends a signal (`INT` or `KILL`) and waits for the process.
    fn signal(self, signal: &str) -> Result<()> {
        sh::cmd("kill")
            .arg(format!("-{signal}"))
            .arg(self.child.id().to_string())
            .run()?;
        // The exit code after a signal is not part of the check.
        let _ = self.child.wait();
        Ok(())
    }
}

fn log(root: &Path) -> PathBuf {
    root.join("target/smoke.log")
}

fn print_log(root: &Path) {
    if let Ok(text) = fs::read_string(log(root)) {
        eprintln!("{text}");
    }
}

/// Asks `/me` with the cookie jar and wants `want` visits.
fn check(root: &Path, jar: &Path, want: u32) -> Result<()> {
    let got = sh::cmd("curl")
        .arg("-s")
        .arg("-c")
        .arg(jar)
        .arg("-b")
        .arg(jar)
        .arg(format!("localhost:{PORT}/me"))
        .quiet()
        .output()?;
    if got.trim() != want.to_string() {
        print_log(root);
        bail!("/me gave '{}', want '{want}'", got.trim());
    }
    Ok(())
}

/// Builds the `visits` example, then restarts it and kills it while one
/// client counts its visits.
pub fn run(root: &Path) -> Result<()> {
    sh::cargo()
        .args(["build", "--locked", "--example", "visits"])
        .dir(root)
        .echo()
        .run()?;
    let work = fs::temp_dir()?;
    let jar = work.path().join("cookies");
    fs::remove_if_exists(root.join("target/visits.horton"))?;
    fs::remove_if_exists(log(root))?;

    let app = App::start(root)?;
    check(root, &jar, 1)?;
    check(root, &jar, 2)?;
    let health = sh::cmd("curl")
        .arg("-s")
        .arg(format!("localhost:{PORT}/actuator/health"))
        .quiet()
        .output()?;
    ensure!(
        health.contains(r#""horton":{"status":"UP""#),
        "the health report has no horton UP: {health}"
    );
    app.signal("INT")?;

    let app = App::start(root)?;
    check(root, &jar, 3)?;
    app.signal("INT")?;
    ensure!(
        fs::read_string(log(root))?.contains("shutdown: all phases completed cleanly"),
        "the app did not shut down cleanly"
    );

    let app = App::start(root)?;
    check(root, &jar, 4)?;
    app.signal("KILL")?;
    let app = App::start(root)?;
    check(root, &jar, 5)?;
    app.signal("INT")?;
    println!("sessions survive a restart and a kill -9");
    Ok(())
}
