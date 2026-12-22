![VIctory Suspect · Development](media/dev.svg)

[Home](../README.md)  ·  [Guides](README.md)  ·  [Releases](https://github.com/DKSus17/Suspect/releases)

# GitHub Actions

## 2.0.0 on Windows

Windows CI tests both programs. Its optional test package is unsigned and for testing only.
The signed 2.0.0 build is published on GitHub with a separate engine ZIP, launcher, source, licences, guides, checksums and signed update list. Refresh the Official website workflow after publication to rebuild the download list. The legacy dual-host publishing workflow is excluded for this tag.

## Historical 1.x automation

[Workflow runs](https://github.com/DKSus17/Suspect/actions) · [Windows build guide](BUILDING.md)

Builds and checks use read-only permissions. The release job can publish versioned downloads after verification. The Pages job deploys the website separately.

| Workflow | When it runs | What it checks |
| --- | --- | --- |
| [Windows CI](../.github/workflows/windows.yml) | Relevant changes on main, pull requests or manual runs | Builds the engine and launcher in separate Windows jobs. Verifies executable checksums and commit IDs, then runs the locked Rust workspace tests. |
| [Documentation](../.github/workflows/docs.yml) | Markdown, documentation or GitHub configuration changes and manual runs | Checks local links, headings, SVG files and spelling in current English guides and forms. |
| [External links](../.github/workflows/external-links.yml) | Tuesdays at 07:41 UTC or manually on main | Checks public endpoints in the current guides and issue forms. A missing page (404 or 410) fails the check. Redirects are recorded without following them. Rate limits, access restrictions and timeouts need review. |
| [Release integrity](../.github/workflows/releases.yml) | Release publication, Mondays at 06:27 UTC, verifier changes or manual runs | Checks stable version tags, required asset names and SHA-256 manifests. Downloads release assets for verification without running them. |

## Publish a version to both hosts

The [release workflow](../.github/workflows/publish.yml) starts on GitHub when a version tag is pushed. A normal push to main only runs checks. A manual run builds a rehearsal with publication disabled. The [Windows release build](../.github/workflows/build-release.yml) can also run on its own.

1. Prepare the version in the public Suspect checkout. The example below uses Python 3.11 or newer. It updates seven version files, including both Cargo lockfiles. Review the diff, commit the version and changes, and push them to the GitHub main branch.
2. Optionally add English and Spanish notes in `docs/v1.2.0-beta.1/release/notes.md` and `notas.md` and custom `README.txt` and `LEEME.txt` in the same folder before that commit. Without them the workflow creates bilingual installation notes and guides. It does not invent performance results.
3. For a rehearsal, open **Actions → Publish to GitHub and VIctory Bogdy → Run workflow** on main. Leave the Windows option selected. A successful build produces a seven-day test artifact. The publish job stays skipped.
4. To publish, tag the exact commit on main. Push one tag at a time to the GitHub remote. Tags are immutable. Wait for the run summary before announcing a release.

```sh
python -B scripts/prepare-version.py 1.2.0-beta.1
git diff -- engine launcher
# Review and commit the version files and intended changes, then push main.
git push origin main
git tag v1.2.0-beta.1
git push origin v1.2.0-beta.1
```

Use a new tag such as `v1.2.0` for a stable release. Suffixes `-alpha`, `-beta` or `-rc` with an optional numeric component such as `-beta.1` mark previews on both hosts. Previews leave the stable download in place. The tag must match the engine, launcher, Tauri and npm versions. The tagged commit must be in the history of GitHub main.

### What the workflow publishes

- The Windows runner uses the repository's standard `suspect` profile. A local PGO profile and gameplay measurements are not available on the hosted runner.
- The build checks the pinned v1.1.0 runtime archive and Bogdy Menu 1.0.0 source, excludes retired shaders and checks the packaged replacements. Update the pins in the release tooling before changing runtime or menu versions.
- The launcher embeds the exact engine URL, size and SHA-256 values. A temporary commit inside the runner contains the generated `engine-release.json`. The source ZIP includes that file for rebuilding the launcher. The public tag stays on the original source revision.
- Windows tests, including the normally tolerated catalog mismatch, must pass. Release tooling, documentation, published checksums, website tests and public download checks also gate publication. Hardware-only tests still require a compatible PC.
- The release includes the launcher, engine ZIP with Bogdy Menu, both source archives, licenses, README, LEEME and SHA256SUMS. The workflow synchronizes the release commit and tag without force, verifies both drafts and checks the public VIctory Bogdy downloads before publishing on GitHub.

### Recovery and access

Use **Re-run failed jobs** after a temporary network failure. This reuses the same verified artifact while it is available. The publisher checks the commit marker and hashes before reusing a draft or an existing upload. It refuses to overwrite a manual release, conflicting tag, different file or divergent history. If the second host goes offline after the first one publishes, the first release can be visible until the retry succeeds. For a code change, use a new version and tag.

The publishing job alone can write releases. The GitHub environment `suspect-release` accepts version tags matching `v*.*.*`. It holds `BOGDY_RELEASE_TOKEN` for the restricted `suspect-releases` account with write access to this public mirror. Keep the token out of files and logs. To rotate it, update the environment secret with a replacement scoped to public repositories and repository writes, then revoke the old token in Gitea.

### Check the v1.2.0 bundle

Compare the output of the release tooling with the artifacts you intend to distribute. A successful build alone does not establish that the launcher, engine, story menu and optional FSR provider match. Verify the archive checksums, include the corresponding source and notices, and review the [installation instructions](INSTALLATION.md). Keep NVIDIA DLSS libraries and game files out of the distributable archive.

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
