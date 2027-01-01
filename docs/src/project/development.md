# Development

*Written with the first unit of the first milestone, by [RFC 001](https://github.com/nabbisen/gefe/blob/main/rfcs/done/001-kernel.md). Status: **in force**. This page is for someone who changes gefe: how to build and test it, what each gate checks, and which tools are needed. It describes the repository as it is.*

Every check of gefe is a script in the repository. CI calls the same script as a developer, so a result means the same in both places. A workflow of CI contains no check of its own ([ADR-0033](../adr/0033-ci-and-gates.md)).

## What is needed

Nothing here is installed with the rights of an administrator. Everything goes into the folders of the user.

| Tool | For | Installed with |
|---|---|---|
| Rust, through `rustup` | Everything | The installer of `rustup`, for the user |
| Python, 3.11 or later | Every script under `tools/` and `docs/tools/`. They use the standard library only | The system, or any installation of the user |
| `git` | The gates read the commit, the lock file and the history | The system |
| `cargo-deny` | The gate `deny` | `cargo install` |
| `mdbook` | The gate `docs` | `cargo install` |
| `cargo-mutants` | The gate `mutants` | `cargo install` |

The versions stand in one file, `tools/versions`, and nowhere else. The gates read it, the workflows read it through `gate.py versions`, and this page shows the file itself:

```text
{{#include ../../../tools/versions}}
```

The minimum Rust version is the `rust-version` of the workspace in `Cargo.toml`. `python3 tools/gate.py versions` prints it as `msrv`, beside the values of the file. It also prints `latest`: the name under which `rustup` installs the newest stable compiler, for the notice of that name.

The toolchains and tools, each at the version of that file:

```sh
# The compiler of the gates, with the linter, the formatter and the target without the standard library.
rustup toolchain install "$(python3 tools/gate.py versions rust)" --profile minimal --component clippy,rustfmt --target thumbv7em-none-eabihf

# The minimum Rust version, for the gate `msrv`.
rustup toolchain install "$(python3 tools/gate.py versions msrv)" --profile minimal

# The newest stable compiler, for the notice `latest`.
rustup toolchain install "$(python3 tools/gate.py versions latest)" --profile minimal

# The nightly toolchain of the interpreter, for the gate `miri`.
rustup toolchain install "$(python3 tools/gate.py versions nightly)" --profile minimal --component miri,rust-src

# The tools that are run and not linked.
cargo install --locked cargo-deny --version "$(python3 tools/gate.py versions cargo-deny)"
cargo install --locked mdbook --version "$(python3 tools/gate.py versions mdbook)"
cargo install --locked cargo-mutants --version "$(python3 tools/gate.py versions cargo-mutants)"
```

A gate does not fetch a toolchain. Where the toolchain or a tool of `tools/versions` is missing, or another version answers, the gate says so before it runs anything, and ends with a status that is not 0.

## Building and testing

The usual commands of Cargo work, and are the quick way while writing:

```sh
cargo build
cargo test
```

What counts is the gates. They run the same commands with the compiler of `tools/versions`, with the lock file as it is, and without the settings of the shell that calls them.

```sh
python3 tools/gate.py lint
python3 tools/gate.py test
```

## The gates

Each gate is a subcommand of `tools/gate.py`.

| Gate | What it checks | Runs |
|---|---|---|
| `fmt` | The formatting of the workspace | With every push; before a push |
| `lint` | The lints of the workspace and the lists of `clippy.toml`. Every warning is an error: of the compiler, of the linter, and of Cargo about a manifest | With every push, on each platform; before a push, for the changed packages |
| `test` | Every test, in a debug and in a release build | With every push, on each platform; before a push, for the changed packages |
| `test --fresh` | The same, with a fresh seed for each property test. It fails where the test that exists only in this pass did not run | With every push to the main branch, on each platform |
| `nostd` | The four crates of the core layer build for `thumbv7em-none-eabihf`, a target without the standard library | With every push; before a push, when one of them changed |
| `msrv` | The build and the tests with the minimum Rust version | With every push, on each platform |
| `rules` | The self-tests of the scripts, and then the checks of `tools/checks/` | With every push, on each platform; before a push |
| `deny` | Advisories, licenses, sources and bans, with `cargo-deny` and `deny.toml` | With every push; before a push, when a manifest or the lock file changed |
| `docs` | The tests of the tools of the documentation; the generated pages are up to date; the checks of the documentation; the book builds; the API documentation builds without a warning | With every push; before a push |
| `stress` | Each stress run by itself, as a process of its own, with its time and its peak of memory against the stress allowance. A run counts only where it wrote its line, for the ceiling that was asked for and with three generations completed | With every push to the main branch, on each platform |
| `miri` | The tests of the four crates of the core layer and of `gefe`, and the pinned runs, under the interpreter, for a big-endian and for a 32-bit target, each test in a process of its own. The examples of the documentation of the four crates run there too, and not those of `gefe`, which are whole searches and run on the three platforms without the interpreter. With `--target=TARGET`, that target alone. It fails where a pinned run is ignored there, where fewer pinned runs passed than there are pinned files, and with `--ci` where a time passes its mark (below) | With every push to the main branch |
| `latest` | The tests with the newest stable compiler that is installed. A notice, and no gate | With every push to the main branch |
| `mutants` | Mutation testing of the four crates of the core layer and of `gefe`. It passes only where no mutant was missed and none ran out of time, and where the configuration of the tool leaves out as many mutants as it states | At the end of a milestone |
| `bench` | The benchmark programs | When measurements are taken |
| `prepush` | The gate before a push, below | Before a push |

"With every push" and "with every push to the main branch" are the two workflows of CI, below.

A gate that runs a named set fails when a member of the set is missing. A gate that ran nothing does not pass.

### What runs in CI

Two workflows under `.github/workflows/` run the gates on the service of the repository's host. A workflow installs the toolchains and the tools at the versions of `tools/versions` and calls `tools/gate.py`. It checks nothing itself, so a gate that passes there is the gate that a developer runs.

| Workflow | Starts | Jobs |
|---|---|---|
| `push.yml` | With every push to any branch and every pull request; by hand | On each of the three platforms `lint`, `test`, `msrv` and `rules`, each as a job of its own. Once, on Linux: `fmt`, `nostd`, `deny`, `docs` |
| `long.yml` | With every push to the main branch; by hand | On each of the three platforms `test --fresh` and `stress`, each as a job of its own. On Linux: `miri` in a job for each of its two targets, and `latest` once |

**What starts a job is what can change its result** ([ADR-0046](../adr/0046-what-starts-a-gate.md)). `push.yml` holds the gates that are short enough for every push to every branch. `long.yml` holds the long gates, which take from many minutes to hours: they run for every new state of the main branch, and not for every commit of a branch under work. For a branch that is not the main branch, `long.yml` is started by hand, on the page Actions of the repository, where the branch is chosen. Such a start runs the newest commit of that branch with the `long.yml` of that branch, so a branch that was cut before `long.yml` existed needs the main branch in it first. To run a commit once more, use "Re-run" on the page of its run. A pull request from a copy of the repository under another account runs `push.yml`, and its long gates run when it has reached the main branch. Nothing starts by the calendar: a week is no property of a gate. A long gate does not block a push, because nobody waits for it before the next one. It blocks a release: the candidate of a release is a commit whose run of `long.yml` passed.

**A run of `long.yml` that failed does not always say that its commit brought the fault.** `test --fresh` draws new cases in every run, `latest` can meet a new compiler, and a stress run can miss its allowance on a slow machine. Each can fail on a commit that changed nothing it reads. Where new cases found it, the fault is real all the same, and was there before: it is recorded as a defect, and its case becomes a regression test.

**The jobs of `miri`, one for each target, are the long ones, and their time depends on the machine that the service gives each.** The two targets were one job until 2026-12-23. That job took 79, 108 and 139 minutes in three runs of 2026-12-20 on the same tests, and 50 and 94 minutes in two runs of 2026-12-23, again on the same tests; what made the machines slower is not known. A job is ended after 180 minutes and one test after 60. No limit is raised to make room: the tests are kept short. The review request of a unit that adds tests names three times for each of the two jobs in its run of `long.yml`: that of the job, that of its longest test, and that of the yardstick which RFC 001 names under "CI", a test whose time says how slow the machine of that job was. The lines `ok` of the step "The gate" give the time of each test. A job of more than 90 minutes or a test of more than 30 is made shorter before the next unit adds tests. RFC 001 says there how a time is also read at the pace of the slowest machine that was seen.

**Two marks fail a job.** A run of `miri` for one target has a mark of 90 minutes, and one test a mark of 30. They are two numbers in `tools/gate.py`. The last line of the gate names, for each target, the time of its run and of its longest test, on every machine and whether the gate passed or failed. The run for a target starts where its first test program is built, and takes in the builds, the tests and the examples of the documentation; the checkout and the installation of the toolchain in a job are not in it. Both times are those of the clock on the wall, as the machine took them. With `--ci`, as a job of `long.yml` calls the gate, it fails where the run or one test takes longer than its mark, and a time at its mark passes. Without `--ci` nothing is compared: the guard holds a developer's machine still while it is hot, and other work runs beside it, so the times there include those holds. The reading of a time at the pace of the slowest machine stays with the review.

**No commit message holds one of the service's words for skipping a run**, such as `[skip ci]`, `[ci skip]`, `[no ci]`, `[skip actions]`, `[actions skip]`, or a line `skip-checks: true`. The service starts no workflow for a push whose last commit has one: neither `push.yml` nor `long.yml` runs then, and a run that did not start fails nothing.

A push of several commits starts one run, on the last of them. No run is ended for a newer one, and `long.yml` has no filter by the files that changed: a filter that is wrong leaves a run out, and a run that did not start fails nothing.

The platforms are the runners `ubuntu-26.04`, `macos-26` and `windows-2025`; [Platforms](../reference/platforms.md) says what differs between them.

A run is read on the page Actions of the repository, under the name of its workflow and the commit. A job is one gate on one platform. A job of a platform says both in its name, as `lint on macos-26` does; a job that runs once carries the name of its gate, and runs on Linux. A job of the interpreter says its target, as `miri for s390x-unknown-linux-gnu` does. The last line of a job's step "The gate" is the last line of that gate, as above, and is what a review request quotes. A job that failed fails the run, with one exception: `latest` is a notice, so its failure shows at the job and the run passes.

The token of a run only reads the repository, and no workflow uses a secret. A pull request starts the same jobs, and the workflow gives it nothing more: for one from a copy of the repository under another account, that is what the service says of the event `pull_request`, and no such run has been made yet.

No job takes anything over from an earlier run: there is no cache. Cargo takes a built file for fresh by the times of the files, so a cache of built files could make a job report the build of another commit. A job builds from nothing, and what it reports is its commit.

A workflow holds no job that cannot pass. `deny` runs in `push.yml` alone, because a second run on the same commit would say nothing new. For a look at the advisories without a push, `push.yml` is started by hand. A run of the advisories by the calendar comes with the first release, for the releases that are supported ([ADR-0046](../adr/0046-what-starts-a-gate.md)).

### What holds for every gate

- **The compiler and the tools are those of `tools/versions`.** `msrv`, `miri` and `latest` name their own toolchains.
- **The lock file decides.** Every call of `cargo` that reads the lock file is made with `--locked`: every call of a gate or a check that builds, tests, lints or resolves. `cargo fmt` reads no lock file and writes none.
- **The caller's environment does not reach a gate.** A gate passes a fixed list of variables on to what it runs: the paths that the system and the toolchain need. The list, with the reason for each entry and for each platform, is the table `PASSED_ON` in `tools/gate.py`. Flags for the compiler, a wrapper for it, another folder for the build, or a setting of a test library do not arrive. The gate's own calls of git get the same list, so no variable of a shell makes git read another repository.
- **A configuration file of Cargo that is no file of the repository is read first.** Cargo reads `.cargo/config.toml` in the repository, in every folder above it, and in its own folder of the user, and nothing switches that off. Such a file can run the tests with another program, replace a dependency, or change a profile. So a gate reads each such file before it runs anything, the one in the repository too where git does not track it. Where the file sets something outside the three lists below, the gate runs nothing, names the file and the setting, and ends with a status that is not 0. Take the setting out of the file while a gate runs.
  - What changes only how Cargo reaches the network: the tables `http`, `registries` and `registry`.
  - Single settings that change no result: `build.jobs`, `net.retry` and `net.git-fetch-with-cli`.
  - What a gate sets itself by a variable, which goes before a file, so that the file's value does not arrive: in `build`, the keys `rustflags`, `rustdocflags`, `rustc-wrapper`, `rustc-workspace-wrapper`, `target-dir` and `build-dir`; `net.offline`; and in `term`, the keys `quiet`, `verbose`, `color`, `progress`, `hyperlinks` and `unicode`. A gate reads what Cargo and the tests print, so it decides how that is printed.

  The lists are `OUTSIDE_TABLES`, `OUTSIDE_KEYS` and `OUTSIDE_SET_HERE` in `tools/gate.py`. A file that passes is still named, and the last line of the gate says how many there were. The gate `mutants` builds in a copy under the folder for temporary files, and reads the files above that folder too.
- **The formatter and the linter read the settings of the repository, and no other.** rustfmt looks for a file of settings beside each source, in every folder above it, and in the folders of the user. The gate `fmt` names `rustfmt.toml` at the root to it, and rustfmt then reads no other file. That file sets nothing: gefe is formatted in the default style. Clippy reads a file `.clippy.toml` before `clippy.toml`. The gate `lint` runs nothing where the repository holds a `.clippy.toml` at its root, whether git tracks it or not.
- **What a caller may ask for is an option.** `--offline`: nothing is fetched, no crate and no list of advisories. `--ci`: for a machine that runs nothing else. A gate then has no guard and names no number of jobs: Cargo takes every core, or the number that a configuration file of that machine names. Without it a gate uses half the cores. The gate `miri` starts its own processes, one for each test: as many at a time as the machine has cores with `--ci`, and half of them without.
- **A gate says what it checked.** Its first line names the compiler. Its last line names the gate, the result, the commit, the compiler and the platform, and says where the tree held changes that were not committed:

```text
gate lint: PASSED | commit 0123456789ab | rustc VERSION (COMMIT DATE) | Linux x86_64
```

That line is the evidence that a review request quotes.

### The peak of memory

`stress` measures one process: the built program itself, and not Cargo. On Linux a reading is never below the peak of the script that started the program, which is some megabytes: the system counts the memory that a new process shares with its parent until it starts its own program.

## The gate before a push

```sh
python3 tools/gate.py prepush
```

It checks what is committed:

- It refuses a tree that holds anything other than the commit, so that what passed is what is pushed. The gate compares every file of the commit with the file in the tree itself, byte for byte, and with its mode where the system has one. It does not ask git for a status: a mark on a file (`git update-index --assume-unchanged` or `--skip-worktree`), a program that watches the files for git, and other settings of a machine can keep a change out of a status. A file that git has not seen yet counts, under its name as it is: `Lib.rs` beside a committed `lib.rs` is a new file, also in a copy that carries the setting of a system on which the two names are one. A file that the index holds in another state than the commit counts as well. A folder of the commit that is a link to another place is refused. A file that a list of ignored files names does not count: the list of the commit, and a list that a machine keeps for itself. A `.gitignore` that the commit does not hold is refused wherever git reads it, whatever line of whatever list names it. Where a tool writes one into a folder of its own, as `python3 -m venv .venv` does, name that folder in the list that the copy keeps for itself: git then reads nothing in the folder, and the gate passes it. That list is the file that `git rev-parse --git-path info/exclude` names, which is `.git/info/exclude` in a plain clone. A gate does not pass on `XDG_CONFIG_HOME`, so a list of ignored files that git finds only through that variable does not count for a gate.
- After its gates ran, the gate compares once more and reads the commit once more. Do not edit, and do not commit, while it runs: a tree or a commit that changed meanwhile fails it.
- The last line of every gate is made by the same comparison. A tree that could not be compared counts as changed.
- A file that `.gitignore` names does not count, and a build reads it all the same. That list therefore names folders that tools write and nothing else, each by its whole path from the root and with no pattern: `/target/`, and not `target/` or `*.pdb`. A rule of another form also meets a file or a folder inside a package, and Cargo would build a source file there that the gate does not see. A self-test holds the form of every rule. What a tool writes elsewhere is removed, or named in the list that a copy keeps for itself. One kind of ignored file is shut out: a gate reads nothing from a `__pycache__` folder, and neither does a Python that it starts.
- The changed packages are those that differ between the main branch of the remote, as it was last fetched, and the commit. The packages that depend on them count as changed.
- A change outside every package counts as a change to all of them: a manifest of the workspace, the lock file, a configuration file, anything under `tools/`.
- A document changes no package: a file under `docs/` or `rfcs/`, and a Markdown file, the license or the notice at the top of the repository.
- `fmt`, `rules` and `docs` always run. `lint` and `test` run for the changed packages, `nostd` when a crate of the core layer changed, and `deny` when a manifest or the lock file changed.

The hook of git runs it before each push. It is switched on once in a copy of the repository:

```sh
git config core.hooksPath tools/hooks
```

The hook also refuses a push of another commit than the one that is checked out, because the gates check what is checked out. It calls Python by the first of the names `python3`, `python` and `py -3` that really runs, and pushes nothing where none does.

## Heavy runs

A stress run, the benchmarks, mutation testing and the tests under the interpreter keep a machine busy for long. On a developer's machine they go through a guard, `tools/heavy.py`. The gates `stress`, `bench` and `mutants` use it by themselves, and refuse to be started through it, with `--ci` or without: a pause from outside is one that they cannot see. The gate `miri` runs many processes at a time, on half the cores, and is started through the guard as a whole: `python3 tools/heavy.py -- python3 tools/gate.py miri`. The guard runs a command

- at the lowest priority;
- on at most half the cores: Cargo and the test harness are told so, and on Linux the run is bound to half of the processors, which holds for every command;
- one at a time, in one copy of the repository;
- after a look at the load and at the temperature;
- pausing above 85 °C, until below 70 °C;
- and reports the duration and the peak temperature at the end.

A run that measures time is not paused, because the pause would be in its result. It is ended and declared void when the temperature passed the threshold, and repeated after cooling. After three void attempts the gate fails.

Mutation testing is paused like any other run, and its tool counts the time of a pause: a mutant that was in work then can be named as out of time although a test catches it. No test of the crates reads a clock or waits for a time, so a pause makes no test pass and none fail. So the gate `mutants` has the mutants that the tool names as out of time in a paused run judged again, in a run of their own that selects them by their exact names, at most three times. What that run says stands: caught, missed, or out of time in a run that the guard did not pause. A mutant that was built before and is not built there fails the gate, because no test judged it. The last line of the gate says how many mutants were judged again.

- "out of time in a run that the guard did not pause": the mutant runs without end, or for longer than the limit. It is examined.
- "not judged": the guard paused each of the three runs. Nothing is known of the mutant, and the gate is run again when the machine is cooler.
- The record of the first run is in `target/mutants.out`. Each run that judges again has its own, `target/mutants-again/1` to `3`, and a new call of the gate removes them. One call of the gate at a time in one copy of the repository: a call holds `target/mutants.lock` from its start to its end, and a second call is refused at once, before it removes anything.
- The tool selects a mutant that deletes a field from a struct expression whatever names it is given, so a run that judges again judges those too. Its exclusions by name do not reach such a mutant either.
- The gate fails where the tool finds no mutant, and where the workspace lacks one of the four crates or `gefe`.
- **The tool builds in `target/mutants-build`, and nowhere else.** It builds its copy of the tree, with a mutant in it, and in the folder of the other gates Cargo would take such a build for the build of the working copy. The gate empties that folder before each run of the tool, so each run builds from nothing.
- **The gate counts what `.cargo/mutants.toml` leaves out.** A mutant that no test is asked to catch is named there by a pattern, with its reason. The file states how many mutants its patterns leave out, in one line of the form `# Mutants left out: 69`. Before the run the gate takes the tool's list with the file and without it, and fails where the two differ by another number: it prints the names that are left out then. Whoever adds or removes a pattern changes the number in the same commit. The last line of the gate says the number. **No source that the tool mutates holds the word `mutants`:** with the attribute `mutants::skip` the tool leaves a function out where the count does not see it, so the gate fails at the word, also in a comment. A mutant for which no test is asked goes into the file, with its reason.

The stress runs and the benchmarks are started plainly, not through the guard:

```sh
python3 tools/gate.py stress
python3 tools/gate.py bench
```

`stress` builds the program `stress` of `joint-tests` in a release build and runs it once for each of the five ceilings, each run as a process of its own, and prints the time and the peak of memory of each. A single ceiling is run by hand with `cargo run --release -p joint-tests --bin stress -- NAME`. `bench` builds every program of `benches` and runs each, and each prints a table and a line of JSON for each workload. No other heavy work should run while a measurement is taken.

The temperature is read from the sensors that Linux shows under `/sys/class`. Where a system gives no reading of the temperature or of the load, the guard says so and applies its other rules. Any other long command can be run through it:

```sh
python3 tools/heavy.py -- COMMAND ARGUMENT
python3 tools/heavy.py --timing -- COMMAND ARGUMENT
```

## The checks of `rules`

| Check | What it holds |
|---|---|
| The dependency rules | Every edge between two packages of the workspace is one that [ADR-0002](../adr/0002-workspace-layout.md) allows: normal, build and development dependencies alike. A crate from outside is one that was admitted, for the use that was admitted |
| The manifests | Exact versions and paths between gefe's crates; no default features of a dependency; no build script; no procedural macro; no Cargo feature; every package inherits the lints of the workspace and is not published |
| The built tree | Each crate of the core layer, and `gefe`, is built, outside tests, with packages of the workspace only. The reference of the math functions, `libm`, is built without any feature: a tree in which another crate asks for one is refused |
| The lock file | It is committed, it agrees with the manifests, and reading the workspace does not change it |
| The workflows | Actions of the host, pinned to a commit; a token that only reads; a runner named by its version; no version of a toolchain or tool; no step that checks something without `tools/gate.py`; no step that may fail without failing the run. The check holds lists of what a workflow may hold, and refuses everything else: see below |
| The pinned files | A commit that adds, changes or removes a file under `joint-tests/pinned/` adds a line to the changelog that names the file, with its folder where it has one. A file that moves is named under both names. A line that the changelog held before is no line that was added. A merge is one change against its first parent. What a machine has set for colours, renames, signatures or a program that compares changes nothing of what the check finds. It reads the history as it is stored, refuses a copy in which a file gives a commit other parents, and does not ask the summary of the history that git keeps in a file |
| The configuration of the property tests | Its copies in the packages are the same text, the module and its tests alike. The names through which a test could go around the module are refused in every other source: the macro `proptest!`, also under another name, a runner or a configuration of a test's own, `new_tree`, `check_strategy_sanity`, and the library's default range of sizes, `SizeRange::default`. The words `TestRunner` and `new_tree` are refused only in a source that names the library: gefe may have a runner and a new tree of its own. The module itself takes no value from a default. A package holds no file of failures of the test library, by the names that the library gives one. The check reads text, line by line: a guard against a mistake, and no proof |

**The checks are tested themselves.** A check that never fails proves nothing. Each check has fixtures that it has to refuse, at least one for each of its rules, and fixtures that it has to accept. `gate.py rules` runs these self-tests first. A new crate is added to the tables of `tools/checks/dependency_rules.py` in the change that creates it.

**The lists of lints are tested too.** A self-test makes a workspace in a temporary folder, with the lints of the manifest and `clippy.toml` as they are, and one line for each rule that breaks it. Each line has to be reported under the name of its rule and as an error, and a twin without those lines has to be reported nowhere. An entry that is taken out of a list fails that test, and so does a lint whose level is lowered: the test holds each level against a table of its own.

### What a workflow may hold

The check of the workflows does not look for what is forbidden. It holds lists of what is allowed, in `tools/checks/workflows.py`, and a key, a setting or a word that no list names is refused, also where it would be harmless. The service has many ways to run code or to hide a failure, and a list of them would never be complete.

Each list holds what the two workflows use. A group of self-tests reads the two files as the check reads them, each by itself, and compares: an entry of a list that neither file uses fails it. A second group holds the two files to the table above, which the check cannot know: what starts each workflow; which gate runs on which platform, once there and as a job of its own, so that a gate which fails keeps no other from running, and the interpreter once for each of its targets; that the name of a job says its gate, its platform where the gate runs on each, and its target where it is a job of the interpreter; that only the notice may fail; that every job has a time limit; that the job of the interpreter outlasts the hour that its gate allows one test, and the mark of a run; and that the job of the stress runs outlasts what its gate allows its runs. A workflow that needs more changes the list and the table in the same change.

- **Keys.** Of a workflow: `name`, `on`, `permissions`, `defaults`, `jobs`. Of a job: `name`, `runs-on`, `strategy`, `timeout-minutes`, `continue-on-error`, `steps`. Of a strategy: `fail-fast`, `matrix`. Of a step: either `uses` with `with`, or `run` with `name`. There is no `env`, no `if`, no `container`, and no shell or folder of a step. There is no `needs`: the service skips a job whose need failed, and a skipped job is not a failed one. A job says nothing of the token or of the shell; the workflow says both once.
- **Events.** A push, a pull request, a start by hand without inputs: each as a key of `on`, with nothing below it, so the workflow starts for every branch. One filter is allowed, and it is how `long.yml` starts: below `push`, `branches` with `main` alone. Every other filter is refused, because a filter can leave every branch out, and a workflow that never starts fails nothing. The name of the main branch stands in the table `MAIN_ALONE` of the check. A schedule is no event of the list: no workflow starts by the calendar.
- **Runners.** A runner is one of the table `RUNNERS` of the check, where it is named by its version. A name enters the table with the change that first uses it, after it was looked up in the service's list of runners: a name that the service does not know starts nothing and fails nothing.
- **The shell.** The workflow holds `defaults:` with `run:` and `shell: bash`. Every step then runs in the same shell on the three platforms, and ends at its first command that fails.
- **Actions.** One: `actions/checkout`, with `persist-credentials: false` and, where the whole history is needed, `fetch-depth: 0`. It is pinned to the 40 digits of a commit, and the commit is one that the table `COMMITS` of the check names for that action, beside the version that it is; the workflow says that version in a comment on the same line. A commit enters the table with the change that first uses it, after it was looked up in the repository of the action: the digits alone do not show whose commit it is.
- **No cache.** The action that keeps one is not in the list.
- **Expressions.** `${{ matrix.NAME }}`, and nothing else.
- **A matrix** is lists of plain values, without `include` and `exclude`, in a strategy with `fail-fast: false`: every job runs to its end. The check reads a line once for every value that the service will paste into it.
- **A line of a step** is one command, without anything of the shell:
  - `python3 tools/gate.py GATE --ci`, for a gate of the table above except `prepush`, `mutants` and `bench`, which are for a developer's machine; `test` also takes `--fresh`, and `miri` is called with `--target=TARGET`, for one of its two targets;
  - `rustup toolchain install "$(python3 tools/gate.py versions NAME)"`, with `--profile minimal`, `--no-self-update`, `--component` for `clippy`, `rustfmt`, `miri` and `rust-src`, and `--target` for `thumbv7em-none-eabihf`;
  - `cargo install --locked NAME --version "$(python3 tools/gate.py versions NAME)"`, for `cargo-deny` or `mdbook`, with the same name twice and nothing else.

  The version in quotes is a word of its own, with a blank before and after it.
- **Only the notice may fail.** A job with `continue-on-error: true` calls `latest`, and no other gate.
- **Truth values and numbers** stand without quotes, and a time limit is from 1 to 999 minutes. In quotes such a value is a text. What the service makes of a text in the place of a truth value was not tried: the check refuses it.
- **The text** is ASCII, without a control character, and no line ends in a blank. A quoted text begins and ends on its line and holds no quote of its own kind, no backslash where the quotes are double, and no `#` after a blank. A value without quotes begins with a letter, a digit, `$` or `~`, holds no colon before a blank, and does not end in a colon: a name of a step with a colon in it stands in quotes. An item of a list in brackets is a plain word. An item of a list is a dash and exactly one blank. A block of lines after `|` belongs to `run`, and no line of it stands to the left of its first. Two jobs, or two lists of a matrix, do not differ only in the case of their names.

A file of the folder is `NAME.yml`. The service would also run a `NAME.yaml`, so the check refuses that ending. It refuses a link too, for a workflow and for the folder: it would read what the link names, and the workflows of gefe are files of the repository itself.

A workflow that needs something else adds it to the list in the same change, with a fixture that the check accepts and one that it refuses. Such a change is reviewed before it reaches the main branch.

## Lints

The lints stand in one table, in the manifest of the workspace, and every package inherits it. `clippy.toml` holds the forbidden methods and macros, each with its reason. The rules behind them are those of [ADR-0029](../adr/0029-code-policies.md).

- A lint is silenced only by `#[expect]` with its reason, on the smallest item that needs it. The compiler then says when the expectation is no longer needed. Never `#[allow]`.
- Inside a test function, and inside a module that is compiled for tests only, code may unwrap, expect, panic and index. Every other rule holds there as well: a test calls no math function of the platform and prints nothing.
- A helper of an integration test that stands outside a test function, and an example, are held to the rules like any code.

One behaviour of the linter is worth knowing. It takes a file for test code also by its path: in a package that is built from its own folder, a file under `tests/` is allowed what a test function is. In a workspace a member is built from the root, and its files under `tests/` are held to the rules. gefe is a workspace, and its gates run from the root.

## Tests

- Tests live beside the code and apart from it: `src/foo.rs` with `src/foo/tests.rs`.
- A test names what it shows, in a comment directly above it: `// trace: ENG-09 INV-05`, and `# trace: TH-32` above a self-test of a script. The generator of the documentation reads these lines, fills the [traceability matrix](traceability.md) and the page of [traced tests](traced-tests.md), and fails on a line that is wrong. After a change to a traced test, run `python3 docs/tools/generate.py .` and commit what it wrote: `gate.py docs` fails where the pages are not up to date.
- `gefe-engine` and `gefe-ga` may not depend on each other, also not for tests. What needs both lives in the package `joint-tests`.

### Property tests

A property test is an ordinary test that calls `check` of the module `property_config`, and states its seed and its number of cases:

```rust
use proptest::prelude::prop_assert;

use crate::property_config::check;

#[test]
fn the_root_of_a_square_is_the_number() {
    check(0x5eed_0001, 10_000, &(0_u32..=1000), |n| {
        let n = f64::from(n);
        prop_assert!(gefe_math::sqrt(n * n).to_bits() == n.to_bits());
        Ok(())
    });
}
```

- **The seed is fixed, and a test states it.** A commit gives the same result on every run and on every platform. `gate.py test --fresh` builds with the flag `gefe_fresh_seeds`: each call then draws a new seed from the system.
- **A failure prints the case and the seed**, in both passes. The case is the smallest one that the library found. Make it a regression test. No file of earlier failures is written or read.
- **The macro `proptest!` is not used.** It replaces values of a configuration by variables of the environment, such as `PROPTEST_CASES`, and without a configuration it takes a new seed at every run and writes a file of failures next to the sources. The check of `rules` refuses it, and a runner or a configuration that a test builds for itself. The check reads the sources as text and knows the names of these ways around: it catches a mistake, and a review still reads the tests.
- **A strategy states the size of a collection.** Where none is stated, the library takes a default range, which it reads from the environment, whatever the configuration of the module says. The check refuses the name of that range. A strategy that takes it without naming it, such as `any::<Vec<u8>>()`, is found by a review.
- **A package that gets its first property test** copies `src/property_config.rs` and `src/property_config/tests.rs` from a package that has them, as they are. The check compares the copies.
- **A test that counts what a generator makes** states the least number of each kind that it expects. That number is five standard deviations of a count of that size below the mean, rounded down to tens. Where the ranges of the generator give the chance of a kind, the mean is that chance times the cases. Otherwise it is the mean of the counts of eight seeds: `least_count`, beside `count` in the module of each crate that counts, measures it and gives the number, which is then written into the test. One count is one draw: taken from a single seed, a least number can lie three standard deviations below what the generator makes, and the pass with fresh seeds then fails now and then without a fault. A kind whose least number would be below 10 is made more often by its generator, or counted over more cases. A count that a property test makes of its own cases has the seed of that test alone: its least number keeps a wider distance, and a comment beside it says from what count it was set. A test that holds nothing but such least numbers is marked `#[cfg_attr(miri, ignore)]`, with the reason in a comment above it: under the interpreter a count is of 32 cases and is compared with nothing, and such tests were two fifths of the time of the tests there.
- **Under the interpreter**, a test runs at most 32 cases. A test that needs more to show anything is marked `#[cfg_attr(miri, ignore)]`, and the gate names each test that is marked so. Each test runs in a process of its own there. The interpreter gives a process of a 32-bit target 4 GiB of addresses and gives none back, so a test has them for itself. One that needs more fails the gate, and is made smaller. So does a test that has not ended after an hour, counted in the time in which the gate ran: a pause of the guard counts for a second at most. The gate builds the crate `chacha20` as its plain code, by a flag: it is the generator from which a property test draws its cases, and with the instructions of one kind of processor a large test of the 32-bit target runs out of addresses. So a test that is repeated by hand needs the same flag, or it is another build with another result. The gate prints the command beside each test that failed; it has this form:

  ```sh
  RUSTFLAGS='--cfg chacha20_backend="soft"' cargo +"$(python3 tools/gate.py versions nightly)" miri test --locked \
      --target i686-unknown-linux-gnu -p gefe-core --lib -- --exact 'MODULE::tests::NAME'
  ```

## Dependencies of development

The four crates of the core layer and `gefe` have no dependency at run time from outside the workspace. A crate that tests use is admitted by a record ([ADR-0018](../adr/0018-dependencies-and-features.md), [ADR-0030](../adr/0030-supply-chain.md)), taken without its default features, and entered here by the unit that adds it: its exact version, the features that are switched on with the reason for each, and the tree of packages that it brings.

| Crate | Version | Features | Packages that it brings | Used by |
|---|---|---|---|---|
| `libm` | Exactly 0.2.16 | None. Its default feature `arch` is off: with it the crate would use a routine of the processor where one exists, and the tests would compare gefe's code with the machine and not with the reference | None | `gefe-math`: the reference that `sqrt` and `ln` are compared with, bit for bit. Its version is that of the carried code (`crates/gefe-math/CARRIED.md`) |
| `proptest` | 1.12.0, held by the lock file | `std`: the runner of the tests, and seeding from the system for the fresh pass. Off: `fork` and `timeout`, which run a test in a second process; `bit-set` | 15: `bitflags`, `chacha20`, `cfg-if`, `cpufeatures`, `rand_core`, `core_detect`, `num-traits`, `autocfg` (at build time), `rand`, `getrandom`, `libc`, `rand_xorshift`, `regex-syntax`, `unarray`; and `r-efi`, for one target that gefe does not build for | `gefe-math`, `gefe-core`, `gefe-engine`, `gefe-ga`: the property tests |
| `chacha20` | Exactly 0.10.2 | `rng`: the generator types, of which the tests use the one with 8 rounds. Off: `cipher`, `xchacha`, `legacy`, `zeroize` | None that `proptest` does not bring already: `cfg-if`, `cpufeatures`, `rand_core` | `gefe-core`: the reference that the block function, the streams and the derived keys are compared with, word for word ([ADR-0042](../adr/0042-reference-of-the-generator.md)) |

All three build with the minimum Rust version: `libm` asks for 1.63, `chacha20` for 1.85, `proptest` for 1.88. No package of the three trees has a procedural macro. `libm`, `num-traits`, `libc` and `getrandom` have a build script, which runs when the tests are built, and never for a crate of gefe that is built for use. The licenses are MIT, or MIT and Apache-2.0 at the user's choice.
