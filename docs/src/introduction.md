# Introduction

gefe is an evolutionary computation framework for Rust: Genetic Algorithms (GA), Genetic Programming (GP) and Symbolic Regression, across several genetic representations and evolutionary strategies.

The name joins **ge**notype and **fe**notype (phenotype): what evolution varies, and what gets evaluated.

> **Status: design phase.** There is no released code yet. This book currently holds the project's foundations and its design. The guide and the reference are added as the implementation arrives.

## How this book is organized

| Part | For | Contents |
|---|---|---|
| Guide | New users | Features, basic use, tutorials, guidelines, FAQ |
| Reference | Intermediate users | API references and functional specifications |
| Design | Maintainers and contributors | The architecture, and the decisions behind it with their reasons |
| Project | Maintainers and contributors | Goals, requirements, risks, open decisions, development and testing procedures |

## Where plans and decisions live

- [Roadmap](https://github.com/nabbisen/gefe/blob/main/ROADMAP.md): stages, milestones and their state, releases
- [Implementation plan](project/implementation-plan.md): what each milestone delivers, and how it is accepted
- [Requirements](project/requirements.md): what gefe has to be and do. The baseline, approved by the owner
- [Open decisions](project/open-decisions.md): what the owner has decided, and what is still open, in order of priority
- [Residual risks](project/residual-risks.md): the risks that the owner is asked to accept, and when each is looked at again
- [Architecture](design/architecture.md): how gefe is built, and what was checked before deciding
- [Safety design](design/safety.md): limits, gates, records and review, with the [threat model](design/threat-model.md), the [testing strategy](design/testing.md) and the [review](design/security-review.md) behind them
- [RFCs](https://github.com/nabbisen/gefe/blob/main/rfcs/README.md): proposals for changes of substance, and their state
- [Architecture decision records](adr/README.md): decisions and their reasons
- [Changelog](https://github.com/nabbisen/gefe/blob/main/CHANGELOG.md): release history
