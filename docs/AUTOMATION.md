![VIctory Suspect · Development](media/dev.svg)

[Home](../README.md)  ·  [Guides](README.md)  ·  [Releases](https://github.com/DKSus17/Suspect/releases)

# GitHub Actions

[Workflow runs](https://github.com/DKSus17/Suspect/actions) · [Windows build guide](BUILDING.md)

Checks use read-only repository permissions. Only the website deployment job can publish to GitHub Pages. Workflows do not publish releases, move tags or commit build outputs.

| Workflow | When it runs | What it checks |
| --- | --- | --- |
| [Windows CI](../.github/workflows/windows.yml) | Relevant changes on main, pull requests or manual runs | Builds the engine and launcher in separate Windows jobs. Verifies executable checksums and commit IDs, then runs the locked Rust workspace tests. |
| [Documentation](../.github/workflows/docs.yml) | Markdown, documentation or GitHub configuration changes and manual runs | Checks local links, headings, SVG files and spelling in current English guides and forms. |
| [External links](../.github/workflows/external-links.yml) | Tuesdays at 07:41 UTC or manually on main | Checks public endpoints in the current guides and issue forms. A missing page (404 or 410) fails the check. Redirects are recorded without following them. Rate limits, access restrictions and timeouts need review. |
| [Release integrity](../.github/workflows/releases.yml) | Release publication, Mondays at 06:27 UTC, verifier changes or manual runs | Checks stable version tags, required asset names and SHA-256 manifests. Downloads release assets for verification without running them. |

## Official website

The [Pages workflow](../.github/workflows/pages.yml) validates the [static site](../site) on pull requests. A push to `main` that changes the site or its workflow triggers a deployment to [the official website](https://dksus17.github.io/Suspect/). Only the contents of `site/` are published. Downloads stay on GitHub Releases.

To preview the site locally, run `python -m http.server 8000 --bind 127.0.0.1 --directory site` from the repository root and open `http://127.0.0.1:8000/`. No build step is required.

For a new version, review the release notes, download size, screenshots, compatibility and measurements in `site/`. Keep the main download pointed at the latest stable launcher and the previous releases linked to their versioned files.

## Maintenance

- [Dependabot](../.github/dependabot.yml) checks GitHub Actions weekly and groups proposed updates into pull requests for review.
- Normal pushes to `main` remain available. Rules prevent force pushes and deletion of `main`, and prevent changes to existing version tags matching `v*`.
- Windows CI runs the loader tests in series. After five minutes of silence during testing, the affected group gets one retry if it has no recorded failure. A second stall or an unexpected failure blocks packaging. The 75-minute job limit still applies.

## Prepare a test candidate

1. Open **Actions → Windows CI → Run workflow** and select **main**.
2. Select **Prepare a test candidate after all blocking checks pass** and run the workflow.
3. When all blocking checks pass, open the run summary and download the artifact named `candidate-no-menu-` followed by the commit ID.

The candidate includes the launcher without the optional menu, a locally installable engine ZIP, a source snapshot, license and notice files, and `SHA256SUMS.txt`. The engine packager checks its runtime DLLs against pinned hashes. The workflow currently takes those DLLs from the verified v1.0.1 archive. Review both pins when dependencies change.

**Use Versions → Add local ZIP** to try the candidate. The launcher’s automatic download still points to the published engine configured in its source. Test builds omit the optional menu because its build needs separate inputs. Before distributing a build, review the complete dependency notices, release metadata and hardware results.

## Read the results

- Component artifacts expire after seven days. Pull requests run checks without uploading binaries.
- A documentation-only change does not rebuild either component. A new push cancels superseded checks on the same ref.
- Hosted tests do not establish gameplay performance or NVIDIA hardware support. Check the [gameplay test report](../TEST_RESULTS.md) for measurements.
- An unexpected failure blocks candidate packaging. Inspect the first failed step before retrying. Do not treat a skipped hardware test as a pass.
- A checksum mismatch requires manual review of the affected asset and manifest. Verification does not replace either file.

Open the linked workflow for the exact run and commit.

## Known engine warning

The engine still runs every workspace test. The English `ray_tracing` description lacks the sentence “Both refit moving objects every other frame.” Windows CI emits a warning and records it in the job summary only when this exact mismatch is the sole failure in `settings::menu::tests::the_catalogs_have_every_text_of_the_menu`.

A different message, another failed test, a build error or an unrecognized failure log blocks packaging. A clean run needs no exception. Once the catalog and settings agree, remove the temporary warning policy. A candidate is a test build, not a published release. Anyone with read access to a public repository can download its retained artifacts while signed in to GitHub.

---

[← All guides](README.md) &nbsp; · &nbsp; [Validation priorities →](ROADMAP.md)
