![VIctory Suspect · Development](media/dev.svg)

[Home](../README.md)  ·  [Guides](README.md)  ·  [Releases](https://github.com/DKSus17/Suspect/releases)

# Validation priorities

These questions come from [recorded test gaps](../TEST_RESULTS.md). They have no scheduled release dates.

| Question | Useful evidence |
| --- | --- |
| How repeatable are the streaming results? | At least three passes per build with the same save, route, settings and stutter threshold. |
| How does frame generation behave above 2×? | GPU, driver, active multiplier, rendered FPS, displayed FPS and visible artifacts. The team has not tested 3× or higher. |
| Which Linux setups work reliably? | Distribution, driver, compatibility layer, launch settings and steps from installation to gameplay. |
| How do longer sessions behave? | Duration, memory use over time, audio, controller behavior and any reproducible stalls. |

[Report a finding](https://github.com/DKSus17/Suspect/issues/new?template=01-bug-report.yml) · [Suggest an improvement](https://github.com/DKSus17/Suspect/issues/new?template=02-feature-request.yml)
