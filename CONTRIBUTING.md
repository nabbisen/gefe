# Contributing to gefe

Thank you for your interest. gefe is at its start: the design is written down, and the first of its milestones is built. This page says what helps now, and how to send it.

## What helps now

- **A report of a defect**, with what you did, what you expected and what happened.
- **A question** about the design or the documentation. A page that left you unsure is a defect of the page.
- **A small correction**: a typing error, a broken link, a sentence that is wrong.

A larger change needs a word first. gefe is built from written designs: a change of substance goes through an RFC ([`rfcs/`](rfcs/README.md)), and the code of a milestone follows the RFC that was accepted for it. Please open an issue and describe what you have in mind before you write it. A pull request that changes the design without an RFC is declined, however good it is, and we would rather spare you the work.

## Before you send a change

The page [Development](docs/src/project/development.md) says how to build and test gefe, which tools that needs, and what each gate checks. In short:

- Run `python3 tools/gate.py prepush`. It has to pass on the commit that you send.
- A change of behaviour comes with a test. A comment directly above the test names the requirement that it shows, in the form that the page Development describes.
- A change that a user can notice gets a line in `CHANGELOG.md`, under "Unreleased".
- No new dependency. A dependency is admitted by a recorded decision, not by a pull request.
- No `unsafe` code, no build script and no procedural macro in gefe's crates.
- No change to a file that gefe carries from another project. [`crates/gefe-math/CARRIED.md`](crates/gefe-math/CARRIED.md) names those files. Please report a defect in one of them as an issue: a carried file changes together with its record.

Every pull request is built and tested by CI on Linux, macOS and Windows. CI can read the repository and nothing more. The first run of a new contributor waits until a maintainer has let it start.

A change is merged when it passed CI and a maintainer has reviewed it.

## License of contributions

gefe is licensed under the Apache License, Version 2.0. By sending a contribution you agree that it is under the same license, as section 5 of the license has it, and you state that you have the right to send it. Please do not send code that you did not write, or that is under another license, without saying so in the pull request.

## Security

Please do not report a vulnerability in a public issue. gefe has no private channel for such a report yet: the policy for reporting vulnerabilities is written before the first release. Until it exists, open an issue that says only that you have something to report privately, without any detail, and a maintainer answers there with a private way.

## Conduct

Be kind, be exact, and assume good faith. Criticize a design or a change, never a person. A maintainer may close a discussion that does not keep to this.
