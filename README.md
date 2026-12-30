# gefe

[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

**Algorithm and programming on genotype and fenotype (phenotype).**

## Overview

gefe is an evolutionary computation framework for Rust. One workspace is planned to cover Genetic Algorithms (GA), Genetic Programming (GP) and Symbolic Regression, across several genetic representations and evolutionary strategies.

The name joins **ge**notype and **fe**notype: what evolution varies, and what gets evaluated.

> **Status: the first of thirteen milestones is built, and the second is in work.** There is no released code yet: the first release follows the second milestone. Requirements, architecture, safety design and the implementation plan were settled before implementation started. See the [roadmap](ROADMAP.md).

## Why / When

gefe is being designed for work where the result of a search has to be trusted, not only obtained:

- **Optimization without gradients.** A genetic algorithm whose every run can be repeated from its seed.
- **Formulas or small programs found from data.** GP and symbolic regression that return readable candidates, with accuracy weighed against complexity.
- **Results that people review before use.** Each run records its seed, limits, stop reason and validation results.

## Quick Start

Not available yet. The first release brings a one-command quick start and a short Rust example, and this section will be filled in then.

## Design Notes

The design commits to these principles:

- **Reproducible.** Randomness always comes from an explicit seed, and the seed is part of every result.
- **Bounded.** Evolved candidates are treated as untrusted. Their size and evaluation are limited, and a failing candidate does not bring down a run.
- **Fail closed.** When a guardrail, a validation gate or a configuration check fails, gefe stops and reports. It does not continue in a weaker mode.
- **Experiments and governed execution are separate.** The governed path has no switch that relaxes its guardrails.
- **A small core.** The engine knows nothing about files, networks or user interfaces. CLI, visualization and integrations sit on top of it and exchange versioned artifacts.
- **Few dependencies.**

## More Detail

Full documentation is in [`docs/src`](docs/src/SUMMARY.md), as an [mdBook](https://rust-lang.github.io/mdBook/).

- [Project charter](docs/src/project/charter.md): mission, scope, priorities, and how decisions are made
- [Requirements](docs/src/project/requirements.md): the approved baseline, with [open decisions](docs/src/project/open-decisions.md) and the [risk register](docs/src/project/risk-register.md)
- [Initial investigation](docs/src/project/investigation.md) and [source materials review](docs/src/project/source-materials.md): the starting material and its critical assessment
- [Architecture](docs/src/design/architecture.md), with the [architecture decision records](docs/src/adr/README.md) behind it and the [glossary](docs/src/reference/glossary.md)
- [Implementation plan](docs/src/project/implementation-plan.md): milestones and their acceptance criteria, with the [roadmap](ROADMAP.md) and the [RFCs](rfcs/README.md)
- [Changelog](CHANGELOG.md)
- [Contributing](CONTRIBUTING.md): what helps now, and how to send it

## License

[Apache-2.0](LICENSE). See also [NOTICE](NOTICE).
