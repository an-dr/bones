# Developer guide

This guide is for people and agents who change **bones** itself. To build something on **bones**, read the [user guide](../user-guide/index.md) instead.

## Reading order for a newcomer

1. [What **bones** is for](../index.md), then the [use cases](use-cases/index.md): who relies on what.
2. [Structure](architecture/structure.md): the parts, what each is responsible for, and [where a new ability goes](architecture/structure.md#where-a-new-ability-goes): most often into a module.
3. [Concepts](architecture/concepts.md): the rules every part keeps.
4. [Runtime](architecture/runtime.md): startup, a frame, and shutdown, step by step, and what happens when a step fails.
5. [Native modules](design/modules.md), the contract nearly all code of the engine is written against, and the [design page](design/index.md) of the part you will change.
6. [Contributing](contributing/index.md): set up the build, make the change, and pass the checks.

After the first four you can explain the system without having opened its code.

## Sections

| Section                                     | Answers                                                               |
| ------------------------------------------- | --------------------------------------------------------------------- |
| [Use cases](use-cases/index.md)             | What must keep working, and for whom                                  |
| [Architecture](architecture/index.md)       | What the parts are, the rules between them, and how they act together |
| [Architecture decisions](architecture/adr/) | Why a lasting choice was made; read one before overturning it         |
| [Design](design/index.md)                   | How one part behaves, what it offers, how it fails, and its limits    |
| [Contributing](contributing/index.md)       | How to build, test, document, and release                             |
| [Roadmap](roadmap.md)                       | What is planned, in order, and what is out of scope                   |
| [Technical debt](techdebt.md)               | Known problems in what exists                                         |

AI agents get the same knowledge as a skill, [bones-dev](../../agent-plugins/bones-dev/skills/bones-dev/SKILL.md), and [tests/agent/](../../tests/agent/README.md) measures how well agents build on each release.
