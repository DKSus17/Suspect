![VIctory Suspect · Community](docs/media/community.svg)

[Home](README.md)  ·  [Guides](docs/README.md)  ·  [Releases](https://github.com/DKSus17/Suspect/releases)

# Contributing to VIctory Suspect

## Reports and ideas

Search [existing issues](https://github.com/DKSus17/Suspect/issues) first. For help getting started, [join Fluxer](https://fluxer.gg/yH120KAu).

- [Report a bug](https://github.com/DKSus17/Suspect/issues/new?template=01-bug-report.yml) with the launcher and engine versions, operating system, expected behavior and steps to reproduce.
- [Suggest a feature](https://github.com/DKSus17/Suspect/issues/new?template=02-feature-request.yml) with a concrete example and the outcome you want.
- [Report a performance issue](https://github.com/DKSus17/Suspect/issues/new?template=03-performance.yml) if you see frame drops, stutters or a regression.
- [Share a benchmark](https://github.com/DKSus17/Suspect/issues/new?template=04-benchmark.yml) for a repeatable session. The [testing roadmap](docs/ROADMAP.md) lists open questions.
- For translation fixes, include the language, screen, current wording and proposed replacement.
- For sensitive reports, follow [Security reporting](SECURITY.md).

## Pull requests

See the [build guide](docs/BUILDING.md) to work on the [engine](engine), [launcher](launcher) and [shared components](shared). The Linux launcher is in [launcher-linux](launcher-linux). The [1.x sources](legacy/1.x) are kept for reference.

Keep each change focused. Explain what changed, how you tested it and what remains untested. For UI changes, include a screenshot with sample data. For code changes, say which checks you ran.

When reporting performance, record GPU, CPU, driver, resolution, scene, settings, frame cap and test duration. Separate rendered FPS from generated frames and specify the stutter threshold. Use the [test report](TEST_RESULTS.md) as a reference.

Exclude personal paths, credentials, signing keys, game files, saved games, memory dumps and proprietary NVIDIA binaries. Preserve applicable license notices.
