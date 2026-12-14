# Release packaging

xtask writes the macOS app bundle and the Linux x64 Debian package directly, exports the macOS ZIP and DMG, and builds nine localized Windows x64 MSI installers from `build-assets/wix/gupi.wxs` with WiX Toolset 7. The root `Cargo.toml` owns the product version and bundle metadata. The bundle identifier remains `top.sushao.gupi`. Pi is an external runtime and is not included in these packages.

## Build locally

Use the Rust version in `rust-toolchain.toml`. macOS packaging needs full Xcode, including Metal tools. Windows packaging needs the MSVC toolchain and acceptance of the WiX Toolset EULA (see [Windows MSI](#windows-msi)); xtask downloads its pinned WiX itself. Linux packaging needs the native build packages listed in [the setup action](../.github/actions/setup/action.yml), including `dpkg-dev` and `binutils`.

For distributable macOS and Linux packages, use a native rustup toolchain outside the Nix development shell. xtask rejects binaries whose Mach-O dependencies/load commands or ELF interpreter/RPATH contain `/nix/store/`. Keep the native build output separate when you also use Nix for development:

```sh
# macOS, after exiting the Nix shell:
CARGO_TARGET_DIR=target/native MACOSX_DEPLOYMENT_TARGET=12.0 \
  cargo run -p xtask --locked -- bundle

# Linux, with native Ubuntu libraries and rustup:
CARGO_TARGET_DIR=target/native cargo run -p xtask --locked -- bundle

# Windows, in an MSVC development environment, after reading the WiX EULA terms:
cargo run -p xtask --locked -- bundle --wix-accept-eula wix7
```

Ensure `cargo` in the active PATH comes from rustup. A native Cargo target directory alone does not remove Nix compiler/linker environment variables.

`bundle` always selects Gupi; it takes no application-name argument. It builds with `--release --locked` and an explicit Rust target. `--target` supports these targets on a matching operating system:

| Host | Target | Downloadable output |
| --- | --- | --- |
| macOS | `aarch64-apple-darwin` | `Gupi_<version>_aarch64_macos_development.{dmg,zip}` |
| macOS | `x86_64-apple-darwin` | `Gupi_<version>_x86_64_macos_development.{dmg,zip}` |
| Windows | `x86_64-pc-windows-msvc` | `Gupi_<version>_x64_<culture>.msi` |
| Linux | `x86_64-unknown-linux-gnu` | `Gupi_<version>_amd64.deb` |

`rustup target add <triple>` installs the Rust standard library when needed. Cross-OS packaging is unsupported; the release workflow uses native runners for every target.

Packages are exported to `dist/<triple>/`. Build outputs are under `<target-root>/<triple>/release/`; bundle staging is `<target-root>/xtask-bundle/<triple>/release/`. The macOS app remains at `<target-root>/xtask-bundle/<triple>/release/bundle/macos/Gupi.app` for local launch. `<target-root>` is `target/` by default; `CARGO_TARGET_DIR` overrides it, and relative values resolve from the project root. Rebuilding replaces only that target's staging and exported packages.

Windows `--install` opens the English MSI, falling back to another MSI if English is unavailable. Other hosts reject this option. xtask writes Debian control metadata and per-file checksums alongside the application, desktop entry, icons and notices. Linux dependencies come from `dpkg-shlibdeps`, plus the Vulkan/EGL/Wayland libraries loaded dynamically by GPUI. Build Linux release packages on Ubuntu 22.04 to preserve that native library baseline.

## Bundle resources

Windows MSVC builds enable `target-feature=+crt-static` in `.cargo/config.toml`. The main application and update helper statically link the CRT, so direct MSI and WinGet installations do not need a separate VC++ Redistributable installation. MSI packages contain neither the Visual Studio CRT DLLs nor a WebView2 installer. Native dependencies built from source must use the same CRT linkage; prebuilt DLLs must be checked separately.

Build from the workspace so Cargo reads this configuration. `RUSTFLAGS` and `CARGO_ENCODED_RUSTFLAGS` override Cargo's configured flags; if supplying either, preserve `-C target-feature=+crt-static` for Windows MSVC builds. Runtime security fixes require updating the build tools, rebuilding and releasing Gupi. Microsoft runtime components retain their applicable license terms; see [Redistributing Visual C++ files](https://learn.microsoft.com/en-us/cpp/windows/redistributing-visual-cpp-files).

For Windows dependency validation, inspect all packaged EXE/DLL imports (including delay imports) and ensure none require the redistributable CRT DLLs. Use separate fresh Windows Sandbox instances for direct MSI and WinGet local-manifest installation. Record the absence of system CRT DLLs before and after installation, ensure WinGet preparation does not install a global runtime, and check that the Gupi installation contains no CRT DLLs. Verify application startup and the helper's UTF-8 JSON `ready` handshake. EOF before the `install` commitment cancels safely and does not validate the full upgrade flow.

Do not replace already published installers with rebuilt bytes under the same version. Older releases without a bundled runtime still need Microsoft's [x64 VC++ Redistributable](https://aka.ms/vc14/vc_redist.x64.exe) or a corrected release.

xtask derives iconsets and ICO files from `build-assets/icon/app-icon.png` in temporary directories and encodes the macOS `Gupi.icns` from the same image. The app bundle contains `Info.plist`, the executable, that icon, the third-party notices and the macOS `.lproj` localizations. Later packaging stages add Sparkle, the Liquid Glass icon and the signature. It compiles the seven macOS icon themes when the installed Xcode supports them, with the existing ordinary-icon fallback. Localization resources map the nine declared application locales to macOS `.lproj` directories and WiX cultures; Windows exports one MSI per culture.

The minimum macOS bundle version defaults to 12.0 and follows `MACOSX_DEPLOYMENT_TARGET` when configured. The workflow sets it to 12.0 for both architectures. The Liquid Glass icon compilation target is separate from the application's minimum OS version.

## Windows MSI

[`build-assets/wix/gupi.wxs`](../build-assets/wix/gupi.wxs) is Gupi's installer source. It retains attribution to the tauri-bundler 2.10.6 template. Each culture uses its own `build-assets/locales/wix/<culture>.wxl` file and a separate `wix build` invocation. WiX's UI extension supplies the dialogs. Gupi stages the third-party notices and, when update support is configured, WinSparkle and the update helper beside `gupi.exe`.

Keep the UpgradeCode, five identity component GUIDs, four registry value names, upgrade sequence, per-machine scope, ARP flags and launch checkbox consistent with the installed product. The WiX source records these values and uses `IgnoreLanguage="yes"` so upgrading can replace an installation in a different language.

xtask verifies the SHA-256 of the WiX 7.0.1 command-line installer and extracts it with `msiexec /a` into `<target-root>/wix/`. WiX runs on the .NET Framework included with Windows. Read the [WiX Open Source Maintenance Fee EULA](https://docs.firegiant.com/wix/osmf/) before opting in. The maintainers have accepted it for the Windows CI and release builds. For a local build, `--wix-accept-eula wix7` or `GUPI_WIX_ACCEPT_EULA=wix7` supplies the acceptance to each WiX invocation.

`release compare-msi <baseline> <candidate>` compares the eight identity tables. It normalizes generated IDs and package-version fields and reports expected payload and WiX UI differences. Either argument can be an MSI or a directory of tables exported with `msiinfo`. Before collecting a release, the workflow downloads the nine installers from the latest stable release, checks each against that release's `SHA256SUMS`, and compares every culture. `release collect` also requires Gupi's UpgradeCode for every candidate.

To validate a branch on Windows without a release, run the existing CI workflow with `validate_windows_msi=true` on that branch. The job uses `windows-2025` and the same MSI identity comparison as the release workflow. Download the nine compared installers from the `windows-msi-validation` artifact. The package version comes from that branch's workspace manifest.

```sh
gh workflow run ci.yml --ref <branch> -f validate_windows_msi=true
```

## macOS signature modes

The default `development` mode applies an ad-hoc signature after icon injection, then verifies the bundle and exports ZIP and DMG files whose names end in `_development`. The DMG contains the finalized `Gupi.app` and an `Applications` symlink; open it and drag Gupi into Applications. The development DMG itself is unsigned. It has no Developer ID or notarization ticket and remains subject to Gatekeeper restrictions.

The `developer-id` mode requires an installed **Developer ID Application** identity and an existing `notarytool` keychain profile. Set up the profile in Keychain using Apple's documented `xcrun notarytool store-credentials` workflow. Then build:

```sh
CARGO_TARGET_DIR=target/native MACOSX_DEPLOYMENT_TARGET=12.0 \
  cargo run -p xtask --locked -- bundle \
  --macos-signing developer-id \
  --signing-identity 'Developer ID Application: Your Name (TEAMID)' \
  --notary-profile gupi-notary
```

`--keychain /path/to/keychain-db` selects a keychain containing both the identity and profile. The keychain must also be in the user search list so `codesign` can resolve intermediate certificates; an explicit `--keychain` path alone does not configure that search list. `--entitlements /path/to/entitlements.plist` optionally adds the entitlements required by a particular distribution configuration; relative paths resolve from the project root.

Formal signing happens after all bundle mutations. xtask signs nested Mach-O files and code bundles from the inside out using hardened runtime and a secure timestamp. It verifies the result, submits a ZIP to Apple, waits for `Accepted`, then staples and validates the ticket and runs Gatekeeper assessment. It exports a ZIP and creates a compressed, read-only HFS+ DMG from the stapled app. The DMG receives its own Developer ID signature, notarization submission, stapled ticket and Gatekeeper assessment. Release ZIP and DMG names omit the `_development` suffix. Release package upload requires all packaging and notarization steps to succeed.

The v0.1.0 macOS arm64 and Intel packages passed Developer ID signing, Apple notarization, stapling, and Gatekeeper assessment. The arm64 DMG was also used for an isolated installation and startup check. Windows installers and Linux packages are currently unsigned.

### Diagnose a notarization failure

After uploading the app ZIP or DMG, xtask logs the submission ID and records it in a hidden file beside the signed app or DMG, such as `.Gupi.app.notary-submission-id`. Each submission gets up to three 10-minute status waits. When a status query ends without a final result, including on a timeout or transient network error, xtask waits 15 seconds and tries the same ID again. `Invalid`, `Rejected` and known permanent errors such as invalid credentials or an unknown submission fail immediately.

If signing fails after upload, check the recorded ID and the `notarytool log` command printed in the job log. Apple may still be processing a submission when the wait budget runs out. Use a keychain profile for the same Apple team to inspect the status and retrieve the log once processing finishes:

```sh
xcrun notarytool info "$SUBMISSION_ID" --keychain-profile "$NOTARY_PROFILE"
xcrun notarytool log "$SUBMISSION_ID" --keychain-profile "$NOTARY_PROFILE"
```

GitHub Actions cleans up its temporary keychain and starts failed-job reruns on a fresh runner. The job log preserves the ID for diagnosis. The in-job retry uses the original signature and upload, while a fresh signing job starts from the staged app.

## GitHub Actions

[CI](../.github/workflows/ci.yml) builds, tests, formats, and runs Clippy on macOS arm64, Windows x64, and Linux x64 using native dependencies. Actions are pinned to full commit SHAs.

Apple silicon builds select Xcode 27.2 on `xcode-27`. Intel releases use Xcode 26.6 on `macos-26-intel`. Windows jobs use `windows-2025`. The Linux checks and release orchestration use `ubuntu-26.04`, and the Debian package uses `ubuntu-22.04` to preserve its ABI baseline.

[Release packages](../.github/workflows/release.yml) runs on an existing `v<version>` tag push or a manual dispatch with an existing tag. It verifies that the tag matches the root package version and builds all four target variants from the same commit in `target/native`. Release versions use three numeric components (`MAJOR.MINOR.PATCH`), within MSI limits (255, 255, 65535); prerelease/build suffixes are not supported by this release contract. It does not run on ordinary main-branch pushes.

Manual dispatch defaults to `macos_signing=development` and `create_draft=true`. Set `create_draft=false` to retain packages and generated distribution manifests only as workflow artifacts. Tag builds use the repository variable `MACOS_SIGNING_MODE`, which defaults to `development`.

To enable `developer-id` builds, configure these repository values:

| Kind | Name | Content |
| --- | --- | --- |
| Variable | `MACOS_SIGNING_MODE` | `developer-id` for signed tag builds |
| Variable | `MACOS_SIGNING_IDENTITY` | Full Developer ID Application identity |
| Secret | `MACOS_CERTIFICATE_BASE64` | Base64-encoded exported signing certificate/private key (`.p12`) |
| Secret | `MACOS_CERTIFICATE_PASSWORD` | Password for that `.p12` |
| Secret | `MACOS_NOTARY_API_KEY_BASE64` | Base64-encoded App Store Connect **team** API key (`.p8`) |
| Secret | `MACOS_NOTARY_KEY_ID` | Team API key ID |
| Secret | `MACOS_NOTARY_ISSUER_ID` | Team API key issuer UUID |

Jobs that compile never receive a secret, a write token or an unlocked keychain. Jobs that hold credentials use prebuilt tools for signing or publishing.

| Job | Credential | Runs |
| --- | --- | --- |
| `tools` | none | `cargo build -p xtask` (per runner) and `cargo build -p gupi-appcast`, each alone in its job |
| `build` | none | `xtask bundle`; for `developer-id`, `bundle --phase stage` leaves an unsigned app |
| `sign-macos` | Developer ID keychain, notary key | prebuilt `xtask bundle --phase sign` |
| `collect` | read-only `GITHUB_TOKEN` (published MSIs) | prebuilt `xtask release compare-msi` and `xtask release collect` |
| `feeds` | update private key, no `GITHUB_TOKEN` scopes | prebuilt `gupi-appcast` |
| `publish` | `contents: write` | `gh release create` with the collected files |

Each `sign-macos` job imports credentials into a temporary keychain with a generated password, adds it to the job's user search list, and stores a validated notarization profile there. It imports the Developer ID private key as non-extractable, removes the temporary key files, and deletes the keychain in its cleanup step. Signing credentials are available only to these jobs. Each job runs on a fresh GitHub-hosted VM, so processes started while compiling cannot reach a later credential. Signing jobs download their tools by the artifact IDs emitted by the corresponding tool-build jobs.

The Rust commands own the package and signature formats. `release prepare` verifies the tag and version. `bundle` builds and signs packages. `release compare-msi` checks each MSI's upgrade identity against the latest published release. `release collect` checks the combined asset set, hashes the files, reads MSI identity directly, and writes the distribution manifests and draft inputs. `gupi-appcast` signs the update feeds. GitHub Actions coordinates the runners, uploads and the draft. The only release shell script imports temporary macOS signing credentials.

Workspace tests run in normal CI. Tag builds do not repeat the complete test suite, mount DMGs again, or install/uninstall MSI packages on every release. First-public-release validation and changes to installer behavior should include a targeted native install, launch and upgrade check; an English MSI install/uninstall without launch or an old-version upgrade would provide only limited evidence.

After all builds pass, the workflow requires the complete set of **14 packages** (two macOS architectures × ZIP/DMG, nine Windows MSI languages, one Linux deb), generates `SHA256SUMS` and `Gupi_<version>_distribution.tar.gz`, and creates a **draft** release with `gh release create --draft --verify-tag`. The archive contains the same reviewable Cask and WinGet manifests as `distribution/`, with normalized file metadata. Only the publish job has `contents: write`. It uploads exactly the assets listed by collection and fails if one is missing. It requires an existing tag, leaves an existing release for manual review, and never changes a release to published.

Before publishing a draft, verify installation/launch on the intended platforms. [Third-party notices](../THIRD_PARTY_NOTICES.md) records the Pi icon sources, attribution, adaptations, and upstream MIT license and is included as a resource in every platform package. See [the icon provenance](../build-assets/icon/README.md) for asset details. Draft notes identify development DMGs/ZIPs and unsigned installers. Creating tags and publishing a reviewed draft are separate maintainer actions.

For v0.1.0, native checks covered the macOS arm64 package and the Simplified Chinese MSI on Windows 11 x64: initial setup, main window and settings, preference persistence, quit/relaunch, and Pi detection. Windows validation also covered first-install UAC and manual update checking while no public release existed. Both macOS architectures passed artifact verification; all 11 update feeds passed Ed25519 verification against the actual packages. Windows old-to-new native updating, physical Intel Mac runtime behavior, Linux desktop runtime behavior, and package-manager installation/upgrade/uninstall remain outside this validation. First installation and update discovery do not establish that the native upgrade handoff works.

References: [GitHub runner labels](https://docs.github.com/en/actions/reference/runners/github-hosted-runners), [GitHub certificate import](https://docs.github.com/en/actions/how-tos/deploy/deploy-to-third-party-platforms/sign-xcode-applications), [Tauri macOS signing](https://v2.tauri.app/distribute/sign/macos/), [Apple notarization workflow](https://developer.apple.com/documentation/security/customizing-the-notarization-workflow), and [GitHub CLI release creation](https://cli.github.com/manual/gh_release_create).

## Review the release scope

Use the version's documentation and code cleanup issue before preparing the version bump. Compare the changes since the previous release with the local plans in `build/Work/v<version>/`. Update the affected [development topics](dev/README.md) from the shipped behavior, record the actual [verification limits](dev/engineering/verification.md), and keep deferred work in the [roadmap](roadmap.md). Include any necessary product README changes in both languages. Check for stale references, especially links to ignored prototypes. Keep publishing, merging and cleanup within the scope the user authorized.

Keep useful dated research and measurements in [history](history/README.md) with their source revisions. Retain [local review material](../AGENTS.md#文档与技能) through release. After publishing, report the paths, sizes, reasons and exclusions for any proposed cleanup. Remove only what the user approved.

## Create a versioned release

1. Update `[workspace.package].version` in the root `Cargo.toml` and refresh `Cargo.lock`, run CI, and merge the release changes. This version determines the application's About version, installer version and update comparison. The root app and the conversation, conversation-ui, resources, settings and updates crates inherit this version; independently versioned support crates and the Rust compiler in `rust-toolchain.toml` do not need to change with each application release. The workflow file and scripts must be present at the tagged commit.
2. Create and push the matching tag from that commit; for example, when `Cargo.toml` declares `0.1.0`:

   ```sh
   git tag -a v0.1.0 -m "Gupi 0.1.0"
   git push origin v0.1.0
   ```

3. Follow **Release packages** in Actions. Tag creation triggers all builds, package checks, distribution-manifest generation and a draft Release automatically. No automatic version increment or tag creation is performed.
4. Download the packages and verify intended-platform launch. After release-workflow changes, complete the [formal draft checks](#verify-the-first-formal-draft-after-a-workflow-change).
5. Before publishing as Latest, use the maintainer's locally authenticated `gh` with the `workflow` scope to sync the WinGet fork. With upstream as the comparison head, `ahead_by=0` means upstream has no commits missing from the fork. The submission token is deliberately limited to `public_repo`, so the workflow cannot sync a fork or create a version branch when that write would introduce upstream workflow-file changes.

   ```sh
   gh api -X POST repos/suxiaoshao/winget-pkgs/merge-upstream -f branch=master
   gh api repos/suxiaoshao/winget-pkgs/compare/master...microsoft:master --jq .ahead_by
   ```

6. Review the release notes and publish the draft when ready, selecting **Set as the latest release** for the stable version users should receive. Publication starts [WinGet preparation](#winget-prepare-and-submit-later-versions), and Latest controls eligibility for submission. The draft is created with `--latest=false`; the application reads GitHub's `/releases/latest` endpoint, so merely pushing a tag or leaving a draft does not announce an update. Tag automation intentionally stops at the draft.
7. Update download links and installation instructions in both READMEs, verify the public package and appcast URLs, and record any outstanding validation or distribution work in the issue. Keep release-status tracking out of the product documentation.

To retry a failed tag build, rerun failed jobs in Actions or dispatch the existing tag:

```sh
gh workflow run release.yml --ref main -f tag=v0.1.0 \
  -f macos_signing=development -f create_draft=false
```

For a formal run, use `macos_signing=developer-id` after configuring the values above. A dispatch still checks out the tag's exact commit. Prefer rerunning the same workflow run when only one platform failed. The workflow refuses to replace an existing draft or published release; inspect the failure and existing assets before retrying release creation. Rebuilding an MSI can change its product code and hash, so always use manifests from the same successful run as the published assets.

## Verify an old-to-new application update

Start with the previous public release installed through its signed macOS package or Windows MSI. Use that published binary as the update client; a freshly built development app or direct installation of the new package does not validate the upgrade path.

Before publication, check the new packages and their matching appcast signatures and perform targeted startup checks. The production client discovers updates through GitHub's public `/releases/latest` endpoint, so complete the real update check after publishing the new release as Latest. Drafts and tags alone are not discoverable. Keep the existing update signing key and never replace published assets to make a test pass.

- With automatic checks enabled, launch the old app and allow its initial ten-second delay plus network time. Confirm the new version is offered; also verify manual checking.
- Before installing, exercise cancel and skip. Cancel must leave the old app usable. A skipped version must remain suppressed for background notices after relaunch, while manual checking still finds it.
- Choose the in-app download/install action. On macOS, verify Sparkle replaces the app and relaunches it. On Windows, verify the helper/MSI handoff, any UAC prompt, and automatic relaunch; check that the old installation is upgraded and the handoff's temporary directory is cleaned up.
- In the relaunched app, verify the new About version, retained preferences, conversations and drafts, and that another update check reports the current version.

Record the actual old/new versions, platform, package identity and results. A successful build, verified signature, first installation, or update notification alone is not a completed automatic upgrade. Homebrew/WinGet upgrades are separate channel checks; Linux currently uses manual package installation rather than this native update path.

## Verify the first formal draft after a workflow change

The first formal tag after a release-workflow change must use Developer ID signing and the established update key. Before publishing, run the checks below against the draft and the previous published formal release. Publish only after every check passes and any differences match the changes approved for the release.

### Asset inventory and checksums

Set `OLD` to the previous published formal tag, `NEW` to the new formal tag, and `RUN_ID` to the successful release workflow run. Use Bash and an authenticated `gh` session in a fresh verification directory.

```bash
REPO=suxiaoshao/gupi
(
  set -euo pipefail
  gh release view "$NEW" --repo "$REPO" --json isDraft --jq .isDraft | grep -qx true
  gh run download "$RUN_ID" --repo "$REPO" --name release-meta --dir metadata
  for tag in "$OLD" "$NEW"; do
    gh release view "$tag" --repo "$REPO" --json assets --jq '.assets[].name' |
      LC_ALL=C sort > "$tag-assets.txt"
    jq -Rr --arg version "${tag#v}" 'split($version) | join("VERSION")' \
      "$tag-assets.txt" | LC_ALL=C sort > "$tag-normalized.txt"
    gh release download "$tag" --repo "$REPO" --dir "$tag"
    (cd "$tag" && shasum -a 256 -c SHA256SUMS)
  done
  LC_ALL=C sort metadata/release-draft/assets.txt > expected-assets.txt
  diff -u expected-assets.txt "$NEW-assets.txt"
  diff -u "$OLD-normalized.txt" "$NEW-normalized.txt"
)
```

A formal draft contains 14 packages, `SHA256SUMS`, the distribution archive and 11 appcasts. Compare the draft with the asset list from the same workflow run and the previous version's asset names after substituting the version.

### macOS signatures and bundle layout

Check both signing jobs for an upload ID and an accepted result for each app and DMG. If a status wait retried, verify that it kept the same submission ID.

Extract each architecture's ZIP for both versions into separate directories. Set `OLD_APP` and `APP` to the corresponding extracted `Gupi.app` paths and `DMG` to the new draft's matching disk image. Run these checks on macOS for arm64 and Intel. Compare the signing authority and team with the previous release, confirm the app has the hardened runtime flag and a secure timestamp, and require Gatekeeper to accept both the app and disk image as notarized Developer ID artifacts.

```bash
(
  set -euo pipefail
  codesign -dvvv --entitlements - "$OLD_APP"
  codesign -dvvv --entitlements - "$APP"
  codesign --verify --deep --strict --verbose=2 "$APP"
  codesign -dvvv "$DMG"
  codesign --verify --strict --verbose=2 "$DMG"
  spctl --assess --type execute -vvv "$APP"
  spctl --assess --type open --context context:primary-signature -vvv "$DMG"
  xcrun stapler validate "$APP"
  xcrun stapler validate "$DMG"

  bundle_tree() (
    cd "$1" || exit 1
    find . -name _CodeSignature -prune -o -exec stat -f '%Sp %N%SY' {} + | LC_ALL=C sort
  )
  bundle_tree "$OLD_APP" > old-app-tree.txt
  bundle_tree "$APP" > draft-app-tree.txt
  diff -u old-app-tree.txt draft-app-tree.txt
  for key in SUPublicEDKey SUFeedURL LSMinimumSystemVersion; do
    plutil -extract "$key" raw -o - "$OLD_APP/Contents/Info.plist" > old-app-value.txt
    plutil -extract "$key" raw -o - "$APP/Contents/Info.plist" > draft-app-value.txt
    diff -u --label "previous $key" --label "draft $key" old-app-value.txt draft-app-value.txt
  done
)
```

### Independent appcast verification

Use OpenSSL 3 or later and the established base64 public key in `GUPI_UPDATE_PUBLIC_KEY`. Verify each feed against the exact draft package it advertises. Check that its enclosure URL identifies that package at the new tag in the release repository.

```bash
(
  set -euo pipefail
  {
    printf '302a300506032b6570032100' | xxd -r -p
    printf '%s' "$GUPI_UPDATE_PUBLIC_KEY" | openssl base64 -d -A
  } > update-public.der

  verify_appcast() {
    feed=$1
    package=$2
    printf 'Verifying %s against %s\n' "$feed" "$package"
    grep -Fq "enclosure url=\"https://github.com/$REPO/releases/download/$NEW/$package\"" "$NEW/$feed" ||
      return 1
    sed -n 's/.*sparkle:edSignature="\([^"]*\)".*/\1/p' "$NEW/$feed" |
      tr -d '\n' | openssl base64 -d -A > update-signature.bin
    openssl pkeyutl -verify -pubin -keyform DER -inkey update-public.der -rawin \
      -in "$NEW/$package" -sigfile update-signature.bin
  }
  for arch in aarch64 x86_64; do
    verify_appcast "appcast-macos-$arch.xml" "Gupi_${NEW#v}_${arch}_macos.zip"
  done
  for locale in en-US zh-CN zh-TW ja-JP ko-KR de-DE fr-FR es-ES pt-BR; do
    verify_appcast "appcast-windows-$locale.xml" "Gupi_${NEW#v}_x64_$locale.msi"
  done
)
```

### Debian and MSI package identity

On Linux, compare the Debian control fields and installed paths, modes and ownership. Confirm the package name, architecture and supported dependency baseline. Review any deliberately changed package entries and the version or size differences.

```bash
(
  set -euo pipefail
  for tag in "$OLD" "$NEW"; do
    deb="$tag/Gupi_${tag#v}_amd64.deb"
    dpkg-deb -I "$deb"
    dpkg-deb -c "$deb" | awk '{print $1, $2, $6, $7, $8}' | LC_ALL=C sort > "$tag-deb-paths.txt"
  done
  diff -u "$OLD-deb-paths.txt" "$NEW-deb-paths.txt"
)
```

Compare each locale's MSI with the previous installer using `release compare-msi` (see [Windows MSI](#windows-msi)) and review the listed payload changes. Check that the new `ProductCode` and `UpgradeCode` match the corresponding entry in the new WinGet installer manifest. A new build can generate a different `ProductCode`.

```bash
(
  set -euo pipefail
  for locale in en-US zh-CN zh-TW ja-JP ko-KR de-DE fr-FR es-ES pt-BR; do
    cargo run -p xtask --locked -- release compare-msi \
      "$OLD/Gupi_${OLD#v}_x64_$locale.msi" "$NEW/Gupi_${NEW#v}_x64_$locale.msi"
  done
  for tag in "$OLD" "$NEW"; do
    mkdir -p "$tag-manifests"
    tar -xf "$tag/Gupi_${tag#v}_distribution.tar.gz" -C "$tag-manifests"
    grep -E '(InstallerLocale|ProductCode|UpgradeCode):' \
      "$tag-manifests/winget/manifests/s/suxiaoshao/Gupi/${tag#v}/suxiaoshao.Gupi.installer.yaml"
  done
)
```

If any check fails or any difference is unexplained, leave the release unpublished. Confirm it is still a draft, then delete the draft and its remote tag with `gh release delete "$NEW" --repo "$REPO" --cleanup-tag`. Remove the local tag if present. Fix and merge the change, then tag the corrected commit and repeat the full draft verification.

## Release commands

Run from the repository root with the matching version. `prepare` requires the tag to exist and point to HEAD. It emits job outputs when `GITHUB_OUTPUT` is set. `collect` expects the four platform artifacts in one flat `dist/` directory. It replaces generated `distribution/` and `release-draft/` output.

```sh
cargo run -p xtask --locked -- release prepare --tag v0.1.0
cargo run -p xtask --locked -- release collect --tag v0.1.0
# With update signing configured (see below), build before providing the key:
cargo build -p gupi-appcast --locked
GUPI_UPDATE_KEY_FILE=/absolute/private/path/gupi-update.key \
  target/debug/gupi-appcast --dist dist --version 0.1.0 --repository suxiaoshao/gupi
# Also create a draft on GitHub (requires authenticated gh):
assets=()
while IFS= read -r name; do assets+=("dist/$name"); done < release-draft/assets.txt
gh release create v0.1.0 --draft --verify-tag --latest=false --title 'Gupi v0.1.0' \
  --repo suxiaoshao/gupi --notes-file release-draft/notes.md "${assets[@]}"
```

Both xtask commands accept `--macos-signing developer-id` for formal packages. `collect` writes `dist/SHA256SUMS`, distribution manifests and `release-draft/{notes.md,assets.txt}`. GitHub publishing and access to the update private key are handled by the dedicated publish and feed jobs. The release repository comes from `package.repository` in the root manifest. `release prepare` checks that it matches the GitHub Actions repository and passes it to the appcast signer. Bundle arguments may also be supplied through `GUPI_TARGET`, `GUPI_MACOS_SIGNING`, `GUPI_MACOS_SIGNING_IDENTITY`, `GUPI_MACOS_NOTARY_PROFILE` and `GUPI_MACOS_KEYCHAIN`, as used by the workflow. `bundle --phase stage|sign` splits a `developer-id` build into a credential-free build and a signing run for CI; local builds use the default `--phase all`.

## Application update signing

Gupi uses Sparkle 2.10.1 on macOS (macOS 12 Monterey or later) and WinSparkle 0.9.4 on Windows. The build downloads the official SDK archive into `target/updater/`, verifies its pinned SHA256, and bundles its framework or DLL and license. Windows also includes `gupi-update-helper.exe` for waiting until Gupi exits, running MSI, and relaunching the application. xtask prepares the SDKs. The separate `gupi-appcast` binary signs the feeds.

Generate one long-lived Ed25519 seed **outside the repository**, with a private backup:

```sh
cargo run -p xtask --locked -- updater keygen /absolute/private/path/gupi-update.key
```

The file contains a base64-encoded 32-byte private seed compatible with Sparkle's current exported key format. The command prints only the public key and refuses to overwrite a key. On Unix the new private file has mode `0600`. Keep the private file and its backup out of Git, release assets, and build logs.

Configure these GitHub repository values before building the first update-capable release:

| Setting | Value |
| --- | --- |
| Variable `GUPI_UPDATE_PUBLIC_KEY` | The printed base64 public key |
| Secret `GUPI_UPDATE_PRIVATE_KEY` | The contents of the private seed file |

For local packaging, export `GUPI_UPDATE_PUBLIC_KEY` and run `gupi-appcast` with `GUPI_UPDATE_KEY_FILE=/absolute/private/path/gupi-update.key` after `release collect`. The signer derives the public key from the seed and rejects a mismatch, and signs only packages that match `SHA256SUMS`. Build and collection jobs receive only the public key; the private key is limited to the `feeds` job, which runs the prebuilt signer.

With this configuration, the `feeds` job signs the exact bytes of the two formal macOS ZIPs and nine localized Windows MSIs, and uploads `appcast-macos-{aarch64,x86_64}.xml` and `appcast-windows-<locale>.xml` with the draft. These are standard Sparkle appcasts with Ed25519 `sparkle:edSignature` attributes, served over HTTPS. Both macOS appcasts declare a minimum system version of 12.0. Development macOS archives are not advertised as an update channel. All ordinary DMG/ZIP/MSI/deb artifacts remain available as before. The Homebrew Cask declares `auto_updates true` only when update signing is configured.

The app opens the **specific version's** appcast after the user chooses installation. Publishing that version must include its appcasts and matching packages. Do not replace either asset under an existing version. A GitHub draft or a tag alone is not an update. Do not rotate the public key casually: already-installed clients trust the old key, so key rotation requires the native engine's supported migration procedure.

Builds without a public key keep check-for-updates and manual downloads. Development macOS bundles also use this path, even when a public key is configured: only `developer-id` bundles with a public key embed Sparkle. Windows also requires a recognized MSI installation for in-app updates. Ed25519 signing authenticates update packages and does not replace macOS Developer ID/notarization or Windows Authenticode signing. Validate an actual old-to-new update on each intended platform when changing the updater or installer integration, rather than adding repeated install/uninstall checks to every tag.

## Homebrew and WinGet

The collection job produces `Gupi_<version>_distribution.tar.gz` as a permanent release asset and a **distribution-manifests** Actions artifact. Both contain reviewable files generated from the actual packages, not placeholder URLs or hashes. Package artifacts expire after 14 days and manifest artifacts after 30 days; channel updates use the release asset so retries do not depend on Actions retention. Collection itself does not submit to external repositories; WinGet submission is a separate, opt-in workflow that runs after publication. The v0.1.0 archive was backfilled from its successful build's manifests, with Homebrew formatting corrected; its installers and update feeds were not replaced.

- Homebrew: `homebrew/Casks/g/gupi.rb`, with architecture-specific DMG URLs and SHA256. Generated only in `developer-id` mode; development runs omit the Cask so unsigned/unnotarized downloads are not presented as a supported Homebrew installation.
- WinGet: `winget/manifests/s/suxiaoshao/Gupi/<version>/`, containing version, default English locale and installer manifests. All nine MSI languages are listed. The cross-platform Rust MSI reader extracts ProductCode, UpgradeCode and publisher directly from each installer, checking its version, architecture, scope and language against bundle settings and its UpgradeCode against Gupi's. Hashes are calculated from those same files; there is no separate metadata artifact or Windows inspection script. Machine-wide MSI installation declares `ElevationRequirement: elevationRequired`. The community package ID is `suxiaoshao.Gupi`.

These manifests reference the corresponding GitHub Release download URLs, which become available after publication. Only publish package-manager changes for a stable, public Release. Never replace assets under a published version; use a new version for changed binaries. Pi remains a separate prerequisite; neither channel silently installs it or deletes Pi data on uninstall.

### Homebrew: maintainer tap

The public [suxiaoshao/homebrew-tap](https://github.com/suxiaoshao/homebrew-tap) repository owns the distributed Cask. Gupi's Rust xtask remains its generator; correct generation issues here. The Cask uses architecture-specific signed DMGs, declares `depends_on :macos`, and has no `zap` stanza, preserving preferences and Pi data on uninstall.

```sh
brew tap suxiaoshao/tap
brew audit --cask --online suxiaoshao/tap/gupi
brew install --cask suxiaoshao/tap/gupi
brew upgrade --cask --greedy suxiaoshao/tap/gupi
brew uninstall --cask suxiaoshao/tap/gupi
```

The tap's **Update Gupi** workflow checks the latest public stable release every six hours. Its manual trigger also accepts an existing stable tag. It rejects draft/prerelease versions and downgrades, downloads the matching permanent manifest archive, runs Homebrew style and online audit, and opens a versioned PR. Repeated runs reuse an existing proposal; a failed PR creation can be retried against the existing unchanged branch. Review and merge the PR to make the version available. Central `homebrew/cask` submission is separate.

The workflow uses only the tap repository's `GITHUB_TOKEN`, with `contents: write` and `pull-requests: write`; Gupi does not hold a cross-repository token. GitHub's **Allow GitHub Actions to create and approve pull requests** setting must be enabled in the tap. The workflow does not approve or merge PRs. GitHub may require maintainer approval for additional PR workflows created by `GITHUB_TOKEN`; style and audit already run in the update job before it creates the PR. Scheduled workflows can be delayed or disabled by GitHub's public-repository inactivity policy; use the manual trigger when needed.

Validate installation, launch, uninstall and data retention when introducing a channel or changing installer behavior. Record the actual architectures and upgrade paths tested. `auto_updates true` advertises the app's own updater; `--greedy` explicitly includes this Cask in Homebrew upgrades. Homebrew upgrade checks and the application's native update handoff are separate validations.

### WinGet: manual submission and local validation

Use this procedure for local installation checks and whenever the automatic submission below is disabled or cannot be used.

Start from the permanent manifest archive of a public, stable Release. Compare its hashes and MSI identity with the published installers. Check the community directory and open PRs for the same identifier/version before creating a version branch in a fork. The generator includes `ElevationRequirement: elevationRequired` in the installer manifest and `PrivacyUrl` in the default `en-US` locale manifest. `PrivacyUrl` points to the [English privacy policy](https://github.com/suxiaoshao/gupi/blob/main/PRIVACY.md) on `main`, so the same policy URL works across release tags. Use the schema version declared by the generated manifests (currently 1.28.0).

Read the current [authoring](https://github.com/microsoft/winget-pkgs/blob/master/doc/Authoring.md) and [validation](https://github.com/microsoft/winget-pkgs/blob/master/doc/Validation.md) requirements. Validate the directory and install it on the Windows machine used for verification. Local installation requires enabling `LocalManifestFiles` with administrator approval; restore its previous state after testing. Keep installer hash, certificate and malware checks enabled, including when adapting community test helpers:

```powershell
winget validate --manifest .\winget\manifests\s\suxiaoshao\Gupi\0.1.0
# In an elevated terminal on the Windows test machine:
winget settings --enable LocalManifestFiles
winget install --manifest .\winget\manifests\s\suxiaoshao\Gupi\0.1.0 --locale zh-CN
winget list --name Gupi --exact
# Before public indexing, use the installed MSI ProductCode from its ARP record:
winget uninstall --product-code '<installed ProductCode>' --exact
# If LocalManifestFiles was previously disabled:
winget settings --disable LocalManifestFiles
```

Check MSI metadata for all nine languages; prioritize Simplified Chinese and English for interactive installation, launch, About/version, preference persistence and uninstall checks. Verify that uninstall removes the program and Start menu entry while retaining configuration and Pi data. Test a channel upgrade only when a real previous release exists. These checks do not validate the application's native download, MSI handoff or restart after an update.

Open a new PR against [microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs) for the existing package ID `suxiaoshao.Gupi`. Add only the three generated YAML files under `manifests/s/suxiaoshao/Gupi/<version>/` and keep older version directories intact. Submit from a version-specific fork branch or use the [WinGet manifest creator's submit command](https://github.com/microsoft/winget-create/blob/main/doc/submit.md). Reuse the same PR for corrections and address automated validation and moderator feedback.

After merge, refresh the public source with `winget source update --name winget`. Use `winget show --id suxiaoshao.Gupi --exact --source winget` to verify that the new version is indexed, then verify installation or upgrade by that ID on the test machine. GitHub merge and public index refresh may happen at different times.

### WinGet: prepare and submit later versions

[Prepare WinGet update](../.github/workflows/winget.yml) runs when a stable release is published. For a manual run, select a stable tag that includes the workflow, for example `gh workflow run winget.yml --ref v0.1.15`. Add `-f submit=true` to request submission after enabling automation.

| Job | Credential | Runs |
| --- | --- | --- |
| `prepare` | read-only `GITHUB_TOKEN` | `xtask winget` at the tag |
| `submit` | `WINGET_SUBMIT_TOKEN` in the `winget` environment with repository-token permissions set to `{}` | `gh`, `jq`, `tar` and coreutils from the runner |

`xtask winget --tag <tag> --output <new directory>` only reads GitHub. It requires a published, non-prerelease, immutable release and verifies its manifest archive against GitHub's release attestation. The workflow uploads the three extracted manifests as `winget-<version>` for review. The run summary records why it skips submission when the release is not GitHub's Latest, the package still needs an initial manual submission, the community already has this or a newer version, or a matching open or closed PR touches this version's manifest path.

`submit` runs on a tag when `prepare` reports an eligible version, the repository variable `WINGET_AUTOMATION_ENABLED` is `true`, and the run is a release event or a manual run with `submit=true`. The job obtains the authenticated login from GitHub, requires `suxiaoshao`, and verifies that the derived repository `suxiaoshao/winget-pkgs` is a fork of `microsoft/winget-pkgs`. It independently downloads the permanent release archive, verifies the attestation and proposes its three files unchanged in one commit on `suxiaoshao:suxiaoshao.Gupi-<version>`. It checks for the merged manifest path and an open PR from that fork branch before attempting to sync the fork and commit. A rerun can reset a branch left by an interrupted run. Submission failures leave the published release intact. Community validation and moderator feedback happen on the PR.

The maintainer configures these GitHub settings before enabling submission.

| Where | Setting |
| --- | --- |
| Gupi **Settings → General → Releases** | Enable release immutability. `prepare` refuses a mutable release. |
| Gupi **Settings → Environments → `winget`** | Deployment branches and tags: selected, tag pattern `v*` only. |
| `winget` environment secret `WINGET_SUBMIT_TOKEN` | Expiring classic personal access token for `suxiaoshao` with only `public_repo`. |
| Repository variable `WINGET_AUTOMATION_ENABLED` | Submission is off by default. Leave it unset while checking the preparation run, then set it to `true` to enable submission. |

Before enabling submission, dispatch a preparation run on a stable immutable release tag and use the [manual validation steps](#winget-manual-submission-and-local-validation) to check the resulting artifact on Windows. If GitHub rejects the version branch write after upstream has advanced, sync the fork with the maintainer's local `gh` as described in the [release steps](#create-a-versioned-release), then dispatch submission from the same tag.

The tag-only environment controls which runs can access the secret, and the submit script sends its writes to the verified fork and the upstream WinGet PR. A leaked `public_repo` token carries the maintainer's permissions on public repositories, subject to their rules. Reuse outside this workflow could therefore affect other public repositories the maintainer can write to, including Gupi and the Homebrew tap. Revoke the token if it leaks and review activity in those repositories. Windows packages are currently unsigned; Authenticode signing and community acceptance are not implied by manifest validation.

References: [Homebrew Cask Cookbook](https://docs.brew.sh/Cask-Cookbook), [custom taps](https://docs.brew.sh/How-to-Create-and-Maintain-a-Tap), [WinGet manifest format](https://learn.microsoft.com/en-us/windows/package-manager/package/manifest), and [WinGet authoring and validation](https://github.com/microsoft/winget-pkgs/blob/master/doc/Authoring.md).
