//! The tasks of this repository. Each CI step runs one of them.

use crate::{SELF_CHECK, Step, Task};

/// The specs of the `verus` task: files, or directories of `.rs` specs.
pub const VERUS_SPECS: &[&str] = &["verification"];

mod smoke;

/// The tasks, in the order of `cargo xtask list`.
pub const TASKS: &[Task] = &[
    Task {
        name: "fmt",
        about: "Check the format of each crate.",
        steps: &[Step::Cargo(&["fmt", "--all", "--check"])],
    },
    Task {
        name: "clippy",
        about: "Lint each target, then with the `fleet` feature, warnings denied (pedantic and nursery).",
        steps: &[
            Step::Cargo(&[
                "clippy",
                "--locked",
                "--all-targets",
                "--",
                "-D",
                "warnings",
            ]),
            Step::Cargo(&[
                "clippy",
                "--locked",
                "--all-targets",
                "--features",
                "fleet",
                "--",
                "-D",
                "warnings",
            ]),
        ],
    },
    Task {
        name: "self-check",
        about: "Lint and test the xtask crate: the task table and the CI guards.",
        steps: SELF_CHECK,
    },
    Task {
        name: "doc",
        about: "Build the API docs with warnings denied.",
        steps: &[Step::CmdEnv(
            "warnings",
            &[("RUSTDOCFLAGS", "-D")],
            &[
                "cargo",
                "doc",
                "--locked",
                "--no-deps",
                "--features",
                "fleet,autumn-web/sqlite",
            ],
        )],
    },
    Task {
        name: "test",
        about: "Run the tests, then the README and API doc examples.",
        steps: &[
            Step::Cargo(&["test", "--locked", "--all-targets", "--features", "fleet"]),
            Step::Cargo(&["test", "--locked", "--doc", "--features", "fleet"]),
        ],
    },
    Task {
        name: "smoke-sessions",
        about: "Build the visits example and check that sessions survive a restart and a kill -9 (real server). Unix only; needs curl.",
        steps: &[Step::Run("smoke-sessions", smoke::run)],
    },
    Task {
        name: "msrv",
        about: "Check the library, then with `fleet`, on the MSRV toolchain (1.97).",
        steps: &[
            Step::Toolchain("1.97", &["check", "--locked", "--lib"]),
            Step::Toolchain(
                "1.97",
                &[
                    "check",
                    "--locked",
                    "--lib",
                    "--features",
                    "fleet,autumn-web/sqlite",
                ],
            ),
        ],
    },
    Task {
        name: "coverage",
        about: "Run the tests with coverage (`fleet` feature). Fail under 85% of the lines.",
        steps: &[Step::Cargo(&[
            "llvm-cov",
            "--locked",
            "--all-targets",
            "--features",
            "fleet",
            "--fail-under-lines",
            "85",
            "--summary-only",
        ])],
    },
    Task {
        name: "package",
        about: "Check that the crate packages and builds (cargo publish --dry-run).",
        steps: &[Step::Cargo(&["publish", "--locked", "--dry-run"])],
    },
    Task {
        name: "verus",
        about: "Build Verus at the pinned commit and verify each spec in verification/.",
        steps: &[Step::Run("verus", crate::verus::run)],
    },
];

/// The tasks of `cargo xtask ci`, in the order of the CI jobs.
pub const CI: &[&str] = &[
    "fmt",
    "clippy",
    "self-check",
    "doc",
    "test",
    "smoke-sessions",
    "msrv",
    "coverage",
    "package",
    "verus",
];

/// The tasks that only run locally. CI does not run them.
pub const LOCAL: &[&str] = &[];
