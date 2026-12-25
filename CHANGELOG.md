# Changelog

---

## [Unreleased]

### Added

- **🐳 Docker disk-space view:** New Docker tab (native builds) that detects Docker installations and attributes disk usage: images with shared/exclusive layer sizes, container writable layers and JSON logs, named volumes, and BuildKit cache. Collection works three ways, tried in order: the daemon API over the local socket (`/system/df`; full attribution on any storage layout), direct parsing of `/var/lib/docker` (overlay2, system and rootless, honoring the daemon's configured `data-root`), and a partial disk parse for containerd-store roots (containers, logs, volumes, build cache). Detects the storage-driver layout (overlay2, btrfs, zfs, vfs, aufs, devicemapper, windowsfilter, containerd image store), flags reclaimable unreferenced layers and oversized container logs, and refines sizes from the current scan snapshot when it covers the data root. Docker Desktop VM disks (`Docker.raw` on macOS, `*.vhdx` on Windows/WSL2) are detected and shown with allocated-vs-apparent sizes. Docker-managed paths are badged in the explorer. The Images/Containers/Volumes tables use the same `egui-table-kit` framework as the main explorer, with a compact op toolbar above the table and per-resource deletion as real `TableOperation`s supporting multi-select batches (context menu + toolbar, daemon API, confirmation modal with optional force, daemon errors surfaced verbatim). Tables show layer counts, creation times, and container reference counts (highlighting prune candidates). Detection tracing is available via `EDIRSTAT_DOCKER_DEBUG=1`.
- **📦 Snapshot extensions & headless Docker collection:** `.edst` snapshots now have a generic extension container (typed, versioned payloads appended after the V3 payload; old readers ignore them). Scans — GUI and headless CLI alike — automatically collect the Docker inventory into the snapshot (first consumer: extension `DKR0`), so inventories can be captured as root on a server and reviewed later anywhere, including the web viewer. Opt out with `--no-docker`.
- **🧹 Cleanup tab:** New Cleanup visualization (native builds) that runs a rulepack over the finished scan and flags well-known reclaimable directories — Rust `target/` directories, `node_modules`, Python virtual environments, and language package caches (tier 1 "Regenerable": per-row actions reuse the primary table's ♻/🗑 trash-and-permanent-delete icon buttons, colored and rendered exactly like its TableOperations, wired through the existing confirmation-modal pipeline with no bulk actions) — plus tool-owned locations like the pacman/apt/dnf caches and the systemd journal (tier 2 "System tool": strictly display-only, showing the owning tool's cleanup command with a copy button and zero in-app deletion capability). Findings are ranked by size weighted by staleness, the location column is a click-to-jump link that reveals the directory in the explorer tree (select + expand ancestors + scroll), re-analysis runs automatically whenever the snapshot changes, and a completed scan with 100 MiB or more of reclaimable space raises a one-shot notification.
- **🇧🇷 Brazilian Portuguese (`pt-BR`):** New dedicated Brazilian Portuguese translation (19 languages total). System locale detection now routes `pt-BR` and a bare `pt` (macOS's tag for Brazilian Portuguese) to `pt-BR`, while `pt-PT` and other regional variants (`pt-AO`, `pt-MZ`, …) keep the European Portuguese translation; previously every Portuguese locale fell back to `pt-PT`.
- **📄 CSV lists:** `edirstat /path --to files.csv` scans without a window and writes every file and folder with its sizes and dates, for scripts, spreadsheets and databases. Written while the finished scan is walked, it needs little memory of its own. Contributed by [@Ranft65](https://github.com/Ranft65) (#29). Built with the optional `export-parquet` feature, `--to files.parquet` writes the same list as Parquet, for DuckDB, pandas and other data tools.
- **🎯 Scan This Folder:** Right-clicking a folder in the explorer or the treemap can scan it on its own, without the scan dialog. Suggested by [@AlexanderSchuetz97](https://github.com/AlexanderSchuetz97) (#10).
- **💻 Intel Mac download:** Intel (x86_64) Macs get their own Developer ID-signed and notarized disk image on itch.io (the `osx-x86_64` download), beside the Apple Silicon one.
- **🇺🇦 Ukrainian (`uk-UA`):** New Ukrainian translation (20 languages total), with full CLDR plural forms (`one`/`few`/`many`/`other`). Ukrainian system locales (`uk`, `uk-UA`) are detected automatically; previously they fell back to English.
- **🔒 `unsafe` build feature:** eDirStat's own unsafe code (one Windows call, which measures the space Docker Desktop's sparse disk images take, and one Linux call, which gives each scanning thread its own table of file descriptors) is behind the `unsafe` Cargo feature, on by default. Built without it (`--no-default-features --features online`), the crate forbids unsafe code: Docker Desktop's disk images show their full size instead, and Linux scans are a little slower with many CPUs.

### Changed

- **💽 Size on disk:** Sizes are now the space files take on disk, not their lengths, so sparse files such as virtual disks, compressed files, and files that are only in the cloud no longer count for far more than they use, and small files count the whole blocks they take. **Sizes** in the View menu switches between the two at any time without another scan, and a file's details show both. Snapshots keep both sizes, and CSV and Parquet lists have a column for each; snapshots saved by earlier versions show logical sizes. Scans are as fast as before, with no more memory. NTFS MFT scans still count files that are only in the cloud whole. Thanks to [@abel406](https://github.com/abel406) for the report (#32).
- **⚡ Faster NTFS MFT scans:** The Master File Table scanner (raw volumes on Windows; NTFS drives and exported `$MFT` files on Linux) now runs on [`ntfs-ng`](https://crates.io/crates/ntfs-ng): `$MFT` is read in parallel through all of its extents into a compact disk-usage table, extension records folded in, and every directory link is checked by sequence number. On volumes of 1.3 and 1.9 million records, full scans are 3.5× and 2.9× faster, with a quarter less CPU and 41% and 17% less memory. `rayon`, `parking_lot`, `bytemuck`, and `crc-fast` are no longer dependencies.
- **⚡ Faster scans everywhere else:** Regular scans (ext4, btrfs, xfs, APFS, and every other filesystem, with no special permissions) are 2.7–3.8× faster and use a sixth of the memory: 4.5 million entries on btrfs in 0.40 s instead of 1.56 s, with 0.9 GB instead of 5.5 GB at the peak. Scanning threads now send each folder's whole listing, already in its place in the tree, and folders are read depth-first, so the thread that assembles the tree no longer holds the others back; adding threads now speeds a scan up instead of slowing it down past eight. On Linux each scanning thread also has its own table of file descriptors, so opening and closing folders no longer waits on the other threads: 5–10% faster with every CPU.
- **📦 Release packages built with seaworthy:** The per-CPU builds are now shared libraries (one per CPU target, the same eight cargo-multivers built) beside a small `edirstat` launcher, which loads the best one for the machine in-process: nothing is extracted to a temporary file or memfd at startup any more. Linux packages are now named `xangelix-edirstat` (installing under `/opt/xangelix/edirstat`, with `/usr/bin/edirstat`) and replace the earlier `edirstat` and `edirstat-bin` packages on install; the binaries run on glibc 2.34 and newer. The Apple Silicon disk image is Developer ID-signed and notarized by the same pipeline.
- **🪟 Windows installer is now an MSI:** The Windows installer (the itch.io `windows-setup` download) is now a standard MSI package instead of the Inno Setup `.exe`. It installs to `C:\Program Files\xangelix\eDirStat`, upgrades in place from one release to the next, uninstalls cleanly from Settings → Apps, and can be deployed with Intune or Group Policy. It does not replace an install made with the earlier Inno Setup installer (`C:\Program Files\eDirStat`): uninstall that one first (Settings → Apps → eDirStat → Uninstall), then install the MSI. Settings are kept: they live in `%APPDATA%\eDirStat`, which neither installer touches. The portable zip is unchanged.
- **📦 egui v0.38:** Upgraded the UI stack to egui v0.38, with `egui_plot` v0.39, `egui-table-kit` v0.13, and `egui-async` v0.9. Icons and emoji keep egui's monochrome fonts (no longer on by default since egui v0.37), so they still take the interface's colors and look the same on every platform.
- **🎨 New look:** The logo's colors on slate, Inter for the text, one set of line icons ([Phosphor](https://phosphoricons.com)), and an explorer table with right-aligned numbers, separators, and share bars with their figure beside them. The header shows where the scanned folder is, and leads back out of a folder the treemap is zoomed into; the filter is one field with its options inside; the visualizers' tabs are on the left; and the details lead with the size and its share of the scan. The window no longer redraws without pause while something is selected.
- **🗺️ Treemap with names:** Folders and files are labeled in the treemap, every file extension has its own color, the 30 largest the clearest, in an order that keeps those close in size apart for color-blind readers too, and folders of many small files show as one hatched block with their file count. Blocks are flat by default; the gradients are still in the View menu. Files too small to tell apart share a block that says how many they are. A **Classic** button above the treemap brings back the old one, with its own colors and style.
- **🎨 Treemap colors by age or folder:** Besides file types, the treemap's colors can show when files last changed, or which of the largest folders they are in, with how much space each takes in the list beside it.
- **💬 Tidier treemap tooltip:** Pointing at a block shows its name, size and share of the scan first, then its path folder by folder, in a card that is always equally wide. A long name keeps its beginning and its end, and a deep path leaves out folders in the middle. The path used to run across the window on one line.
- **📅 Dates to the minute:** Dates no longer show seconds by default. The format with seconds is still in the View menu, and a format saved earlier is kept.
- **☀️ Light theme, reworked:** White content between gray bars, darker secondary text, dark toolbar icons, outlines on every button, checkbox and text field, and softer treemap colors. Warnings that were yellow on white can be read.
- **🔤 System fonts for other scripts:** File names in scripts that Inter lacks are drawn with the operating system's fonts on Windows, macOS and Linux. The web version keeps its embedded Noto fonts.
- **🏁 Start screen:** Before the first scan the explorer shows the logo with buttons to scan or to load a snapshot, and what needs a scan is disabled until there is one.
- **🔍 The filter finds files in closed folders:** It opens the folders on the way to its matches. Clearing it closes them again, except around what is selected. Large scans scroll more smoothly too, as rows are laid out only when something changes.
- **🌐 More of it translated:** The Cleanup tab, the plots, and the messages about snapshots, deleting and linking are translated in every language, and the rest of the Docker tab in Arabic, Bengali, Chinese, Hindi, Japanese and Korean.
- **🖱️ Shorter right-click menu:** A row's menu has only what can be done with it, with the icons in front; it used to repeat the whole File menu.

### Fixed

- **🧭 Path over the tabs:** The treemap's path was drawn over the visualizers' tabs in small windows, in the classic layout, and in languages with long names. It shortens now, or takes a row of its own.
- **☑️ Invisible checkboxes:** Empty checkboxes and radio buttons have an outline in every theme, in menus too.
- **🔢 Cut-off numbers:** The treemap leaves out a size or a count that doesn't fit, instead of showing its first digits.
- **🔍 Empty filter results:** A filter that matches nothing says so.
- **➕ Selected size:** The status bar counts what is selected inside a selected folder only once.
- **💬 Reasons for grayed-out tools:** Pointing at a tool that needs a selection says so, in every language; it showed an internal name such as "operation-one".
- **🔎 Column menus:** Opening "Filter Text" in a column's menu no longer opens every folder before anything is typed, its buttons can be read when on, and it is translated in every language.
- **🌐 Missing letters in the web version:** Some letters used only in plurals and in the tables' column menus were missing from its fonts in Chinese, Japanese, Korean and Bengali.
- **🎨 Toolbar colors:** The tools have their own colors in every language, not only in English.
- **🖱️ Clicks on a name:** In the default layout, clicking a name in the explorer selects its row; only the space around it did.
- **🔠 Filter options:** Match Case and Regular Expression work in the default layout: its filter ignored both buttons and always matched case.
- **🌲 Names under sizes:** Far down the tree in the classic layout, a file's size covered its name.
- **📁 Closing the scanned folder:** The top folder in the explorer can be closed and opened like any other. It opened again at once.
- **📐 Files out of line:** Files in the explorer line up with the folders beside them, in both layouts; they were a few pixels to the right.
- **↔️ Details that widened:** Selecting a file no longer widens the details panel at the table's expense. Its buttons go on to the next line, in languages with long names too.
- **⏲️ Scan times:** A scan's time ends with the scan, not when the window next looks, which made small scans seem slower.
- **🪟 A map that jumped:** Opening folders, or clicking a file in the treemap, no longer makes the explorer taller and the map under the pointer smaller. The explorer kept room for ten rows, whatever its height.
- **🗑️ Counts after deleting a folder:** The folders above it, the lists of extensions and ages, and the plots no longer count the files that were in it, and the duplicate finder no longer lists them. Refreshing a folder updates the list of extensions too.
- **👥 Duplicates found:** The line that says how many groups there are, and how much space they take, follows what is deleted or linked.
- **🔤 Cut-off column titles:** Columns are wide enough for their titles in every language, with the sort arrow and the menu's button beside them.
- **✨ Smaller things:** The list beside the treemap no longer goes blank for a moment when its colors change their meaning, and the question before deleting several files no longer calls them duplicates when they aren't.
- **💾 Snapshots saved after deleting:** A snapshot saved after something was deleted, or a folder refreshed, could not be opened again.
- **💾 Where `--to` saves:** A name that ends in `.edst.zst` is kept, instead of getting the ending twice, and given an existing folder, the snapshot goes into it, named after what was scanned.
- **🖱️ Covered treemap menu:** Right-clicking a block in the treemap no longer leaves its tooltip on top of the menu.
- **🧮 Totals over 4 GiB in the web viewer:** The scanned total in the web version wrapped around every 4 GiB, so a 17.5 GiB snapshot showed 1.5 GiB. It is counted in 64 bits now.
- **⏱️ Scan time of 0.000 s:** The window could take a scan it had just started for a finished one, and then showed no time for it and looked for cleanups in an empty scan.
- **🔗 Hard links in MFT scans:** Every name of a hard-linked file is listed, including several names in one folder, which collapsed into one.
- **📏 File sizes in MFT scans:** Files whose data lives in an MFT extension record (large, heavily fragmented files) show their size instead of 0 B, and sizes come from the file's data rather than the copy NTFS keeps, and lets go stale, in its name record.
- **💽 4 KiB MFT records:** Volumes formatted with 4 KiB file records (common on 4Kn disks) are scanned; every record used to be rejected, and the scan found nothing.
- **🧭 Reused MFT records:** A file whose folder was deleted, and whose folder's record was reused, is no longer placed in the new folder: parent links must match the folder's sequence number.
- **🧷 Links in MFT scans:** Symbolic links and junctions are marked as links, as they are in regular scans.
- **💾 NTFS drives without root on Linux:** Drives mounted with the kernel's `ntfs3` driver are scanned in full without root. eDirStat read the drive's `$MFT` file, which `ntfs3` serves as it was when the drive was mounted, so anything written since was missing (on a drive filled since it was mounted, everything). It now reads the device when it may and walks the folders otherwise; drives mounted with `ntfs-3g`, which keeps `$MFT` current, are still read through it.
- **📂 NTFS folders on Linux:** Scanning a folder of a mounted NTFS drive through its MFT (as root, or through the drive's `$MFT` file) scans that folder; the whole drive was scanned instead, whichever folder was given.
- **📐 Link sizes in MFT scans:** A symbolic link or junction counts its own size, as in regular scans, not its target's: a link to a large file counted that file a second time.

- **🔀 Overlay mounts no longer double-counted:** Full-filesystem scans on Linux now skip `overlay` filesystem mountpoints (e.g. running containers' `merged/` views), whose bytes are already counted under their layer `diff/` directories.

---

## [v2.2.0] - 2026-09-06

**eDirStat 2.2.0 brings interactive treemap zoom with breadcrumb navigation, ten new languages (now 18 total) with automatic system locale detection, native file manager revealing, visual badges for cloud placeholders and special files, full Mac App Store / Apple App Sandbox packaging, a privacy policy with in-app legal notices, and hardened filesystem deletion and deduplication.**

> **✨ Highlights**
>
> - 🔍 **Treemap zoom & breadcrumbs** — Double-click any folder to zoom into its subtree and navigate back via interactive breadcrumbs
> - 🌍 **Now in 18 languages** — Available in 18 languages (English, Arabic, Bengali, Chinese (Simplified), Chinese (Traditional), Dutch, French, German, Hindi, Italian, Japanese, Korean, Polish, Portuguese, Russian, Spanish, Turkish, and Vietnamese) with automatic system language detection
> - 🗁 **Native file manager reveal** — Reveal and highlight selected files directly in macOS Finder, Windows File Explorer, and Linux file managers
> - ☁️ **Cloud & special file badges** — Visual indicators and tooltips for dataless cloud placeholders (iCloud, OneDrive), symlinks, and Unix special devices
> - 🍏 **Mac App Store ready** — Full Apple App Sandbox compliance, `.pkg` packaging with notarization & validation, and in-app permission dialogs
> - 📜 **Privacy policy & in-app disclosures** — Embedded offline open source license viewer and privacy policy covering no-network builds
> - 🗑️ **Hardened deletion pipeline** — Safely delete broken symlinks and directory symlinks without risking target directory contents
> - ⌨️ **Refreshed keyboard shortcuts** — Streamlined shortcuts with official glyphs (`⌥`, `⌫`, `⏎`, `⇧`, `⌘`) backed by dedicated font subsets

**🔧 Under the hood:** automated font subsetting pipeline for Google Noto fonts (`scripts/fetch_fonts.sh`, `scripts/subset_fonts.py`) · bit-packed dataless/special flags into v3 columnar snapshots with zero format overhead · centralized pre-commit and CI/CD dispatcher (`./scripts/check.sh all`) · deterministic `cargo-about` license generation with `max-depth = 1` · deduplicator hardened against dataless, special, and altered files · subvolume traversal fixes on Linux and macOS.

### Added

#### Treemap & Visualization

- **🔍 Treemap Subtree Zoom:** Added interactive subtree zooming to the treemap visualization. Double-clicking a directory or selecting the Zoom Treemap operation zooms into that folder's contents.
- **🧭 Interactive Breadcrumb Trail:** Added a breadcrumb trail bar above the treemap showing the hierarchical path from root to the focused subtree, with clickable path segments to navigate back to any ancestor.
- **⏶ Up One Level Navigation:** Added an "Up One Level" table operation and `Alt+Up` keyboard shortcut to step up one directory tier in the treemap and explorer.

#### Localization & Internationalization

- **🌍 Ten New Languages (18 Total):** Expanded language support from 8 to 18 languages worldwide (English, Arabic, Bengali, Chinese (Simplified), Chinese (Traditional), Dutch, French, German, Hindi, Italian, Japanese, Korean, Polish, Portuguese, Russian, Spanish, Turkish, and Vietnamese), adding ten new localizations:
  - Arabic (`ar-SA`) — with full CLDR plural-category coverage (zero/one/two/few/many/other).
  - Bengali (`bn-BD`).
  - Chinese (Simplified) (`zh-CN`).
  - Chinese (Traditional) (`zh-HK`).
  - Hindi (`hi-IN`).
  - Japanese (`ja-JP`).
  - Korean (`ko-KR`).
  - Russian (`ru-RU`).
  - Turkish (`tr-TR`) — contributed by [@hollmmes](https://github.com/hollmmes) (#17).
  - Vietnamese (`vi-VN`).
- **🌐 Automatic System Locale Detection:** Automatically detects the operating system language on first launch via `sys-locale`, defaulting to the user's preferred language.
- **🇨🇳 Chinese Script & Regional Fallbacks:** Added intelligent BCP-47 fallback routing for Chinese locales, routing `zh-Hans`, `zh-CN`, and `zh-SG` to Simplified Chinese, and `zh-Hant`, `zh-TW`, and `zh-MO` to Traditional Chinese.
- **💾 Locale Selection Persistence:** User-selected language overrides are now persisted across application restarts in `UserPreferences`.
- **🔤 Automated Font Subsetting Pipeline:** Integrated Google Noto CJK (SC, TC, JP, KR), Bengali, Devanagari, Arabic, and Symbols fonts into an automated download and subsetting pipeline (`scripts/fetch_fonts.sh`, `scripts/subset_fonts.py`), shrinking font assets by >90% while guaranteeing 100% glyph coverage.

#### File Classification & Badges

- **☁️ Cloud Placeholder Badges:** Added a `☁` badge and localized tooltip for dataless cloud files evicted to remote storage, detecting APFS `UF_DATALESS` on macOS (iCloud Drive, OneDrive, Dropbox) and `FILE_ATTRIBUTE_RECALL_ON_OPEN` / `FILE_ATTRIBUTE_OFFLINE` on Windows.
- **🔗 Symlink Badges:** Added a `🔗` badge and tooltip for symbolic links pointing to external file or directory targets.
- **⚙️ Unix Special File Badges:** Added a `⚙` badge and detailed permission string indicators (`'p'`, `'s'`, `'b'`, `'c'`) for FIFOs / named pipes, UNIX domain sockets, block devices, and character devices.
- **🔒 Permission-Denied Badges:** Added a `🔒` badge for restricted or inaccessible directory entries.
- **💾 Snapshot Control Byte Bit-Packing:** Extended the columnar v3 snapshot format to store `FLAG_DATALESS` (bit 5) and `FLAG_SPECIAL` (bit 6) in the control byte with zero storage overhead and full backward compatibility.

#### Native System Integration & Open Operations

- **🗁 Reveal in Native File Manager:** Added `reveal_in_file_manager` to highlight and select files directly in macOS Finder (`/usr/bin/open -R`), Windows File Explorer (`explorer.exe /select`), and Linux file managers via FreeDesktop `FileManager1` D-Bus, Dolphin `--select`, and Nautilus `--select`.
- **📂 Native File Opening:** Replaced basic open calls with a unified cross-platform `open_file` helper.
- **💻 Open Terminal at File Location:** Updated the "Open Terminal Here" operation to resolve the enclosing parent directory when a file is selected instead of doing nothing.

#### macOS App Store & Sandbox Support

- **🍏 App Sandbox Architecture:** Added full support for macOS App Sandbox security constraints, detecting sandbox containers at runtime and compile-time (`is_macos_sandbox()`).
- **📦 Comprehensive macOS Packaging Script:** Added `scripts/package_macos.sh` supporting Developer ID (itch.io direct distribution) and Mac App Store (`--appstore`) channels with codesigning, hardened runtime, provisioning profile embedding, `.pkg` generation, and pre-flight validation.
- **🔒 Sandbox File Access & Drag-and-Drop:** Native Cocoa `NSOpenPanel` folder dialogs automatically trigger when selecting drives or Quick Access shortcuts under the sandbox, and dragging-and-dropping directories onto the window automatically grants security-scoped scan permissions.
- **🛡️ Sandbox Terminal Lockdown:** Automatically omitted terminal operations from context menus and disabled terminal execution in sandboxed distributions to satisfy App Store Review guidelines.
- **🌐 Bundle Localization Metadata:** Declared `CFBundleDevelopmentRegion` and supported languages in `CFBundleLocalizations` in `Info.plist`.

#### Legal & Transparency

- **📜 Privacy Policy:** Added `PRIVACY.md` specifying zero data collection, zero telemetry, and 100% local processing for distributions compiled with `--no-default-features` (including the Mac App Store edition).
- **ℹ️ In-App Legal Notices Access:** Added direct in-app links in the About modal (`F1`) to open the latest online Privacy Policy and view offline embedded third-party open source licenses (`cargo about`).

#### Keyboard Shortcuts & UI

- **⌨️ Standardized Keyboard Shortcuts:** Modernized the application shortcut catalog (`F1` About, `⌘O` New Scan, `⌘R` / `F5` Rescan, `⌘S` Save Snapshot, `⌘F` Filter, `⌘W` Close, `⌘Q` Quit, `F9` Toggle Left Panel, `F11` Toggle Right Panel, `⇧⌘C` Collapse All, `Del` Trash, `⇧Del` Delete, `Alt+Up` Up Level, `Enter` Zoom).
- **🔣 Official Modifier Glyphs:** Embedded `NotoSansSymbols2` fallback font to render official platform symbols (`⌥`, `⌫`, `⏎`, `⇧`, `⌘`) without missing-glyph tofu boxes.
- **🔌 Top Panel UI Prefix Closure:** Added `top_panel_prefix` closure hook enabling host applications to inject custom UI elements into the top navigation bar.

#### Developer Tooling & Verification

- **🧪 Unified Quality Dispatcher:** Created `scripts/check.sh` unifying `cargo fmt`, `typos`, `cargo shear`, `cargo clippy`, `cargo nextest`, `cargo test --doc`, font subset diff checks, and third-party license verification into a single dispatcher shared between pre-commit hooks and CI/CD.
- **🚀 macOS itch.io Release Pipeline:** Added automated CI/CD workflow to notarize, package, and publish macOS release builds to itch.io.
- **✅ Packaging Pre-Flight Validation:** Added automated signature and structure validation for built `.app` bundles and `.pkg` installers.

### Changed

#### Traversal Engine & Filesystem Handling

- **🗃️ Subvolume & Mount Traversal:** Traversal engine now properly crosses and traverses btrfs subvolumes and APFS volume groups when `same_filesystem` is disabled (`false`).
- **🛡️ Root Skip Protection:** Improved root path skipping logic to prevent skipping legitimate nested mount points and root directories on macOS and Linux.

#### Build Configuration & Dependencies

- **📦 No-Default-Features Gating:** Supported building with `--no-default-features` to cleanly strip HTTP client libraries (`reqwest`) and online update checking for sandbox and air-gapped distributions.
- **📦 Dependency Updates:** Upgraded workspace dependencies across core and GUI crates.

### Fixed

#### Filesystem Deletion & Operations

- **🗑️ Broken Symlink Deletion:** Fixed an issue where broken symlinks (pointing to deleted targets) could not be deleted from the UI and were skipped during deletion because `path.exists()` followed symlinks and returned `false`.
- **📁 Directory Symlink Safety:** Switched deletion checks to `path.symlink_metadata()`, ensuring directory symlinks are safely unlinked via `remove_file` without attempting `remove_dir_all` or putting target directory contents at risk.
- **🛡️ Deletion Error Visibility:** Resolved an issue where I/O errors (e.g. permission denied) during existence checks were masked as successful deletions.

#### Deduplicator Engine

- **🧮 Special & Cloud File Deduplication Filtering:** Deduplication Phase 1 grouping now strictly ignores dataless/cloud placeholders, Unix special files (FIFOs, sockets, device nodes), and permission-denied files to avoid attempting invalid read operations.
- **🛡️ Hash Calculation TOCTOU Defense:** Verified `metadata.is_file()` across all range-based and full-hash calculation functions to defend against files changing type post-scan.

#### Licensing & Verification

- **📋 Deterministic License Generation:** Fixed non-deterministic `cargo-about` license output between local filesystems and Docker CI runners by configuring `max-depth = 1` in `about.toml`.
- **🧪 Shortcut Glyphs Test Runner Fonts:** Initialized egui font definitions in test contexts, resolving headless runner test panics on macOS CI.

### 💖 Contributors & Thanks

- **[@hollmmes](https://github.com/hollmmes)** — for contributing Turkish (`tr-TR`) localization support (#17).

---

## [v2.1.0] - 2026-08-17

**eDirStat 2.1.0 is our biggest quality-of-life release yet — eight languages, four themes, a browser-based snapshot viewer, NTFS MFT scanning on Linux, and a faster v3 snapshot format, all backed by 100+ new tests.**

> **✨ Highlights**
>
> - 🌍 **Speak your language** — Full GUI localization in 8 languages with a built-in selector
> - 🎨 **Your theme, your way** — System (auto), Dark, Light, and High Contrast themes
> - 🌐 **Snapshots in the browser** — Explore saved `.edst` scans online, no install required
> - 🐧 **MFT scanning on Linux** — NTFS Master File Table parsing joins Windows, extension records included
> - 💾 **v3 snapshots** — Compact columnar encoding: smaller files, faster loads (v2 files still open)
> - ⏹️ **Total scan control** — Cancel any scan mid-flight, or restrict it to a single filesystem
> - 🖥️ **New Scan dialog** — Pick from detected drives and mount points, no typing required
> - 🏁 **Termination race fixed** — A rare work-stealing early-exit bug is gone, with stress tests to prove it

**🔧 Under the hood:** the project is now three crates (`edirstat-core`, `edirstat`, `edirstat-gui`) for cleaner crates.io publishing · view preferences persist between sessions · `Del` / `Shift+Del` trash & delete shortcuts · configurable timestamp formats · UI stack upgraded to egui v0.36 · 100+ new tests now guard the arena, snapshot format, scan engine, and every statistics chart.

### Added

#### GUI Enhancements & Features

- **🌍 Full GUI Localization:** Migrated the entire interface to Fluent translations and added a language selector to the View menu, shipping with translations for Spanish, German (community-reviewed), Dutch, French, Portuguese, Italian, and Polish.
- **🎨 Theme System Overhaul:** Added a System theme with automatic runtime detection, plus brand-new High Contrast and Light themes.
- **🖌️ Treemap Styling Options:** Added a View option to draw borders around treemap rectangles, new treemap styles for improved visual clarity and contrast, and dedicated fallback coloring for directory leaf blocks.
- **🗂️ "New Scan" Modal:** Added a new scan dialog, redesigned to list detected drives and mount points for quick scanning, and defaulted the scan path input to the current working directory.
- **⏹️ Scan Cancellation:** Added the ability to cancel an in-progress directory scan.
- **🖇️ Same-Filesystem Scan Option:** Added a toggle to restrict traversal to the root filesystem and avoid crossing mount points.
- **📂 File Open Operation:** Added a `FileOpen` table operation to the directory explorer.
- **↕️ Sort Scrolling:** The directory explorer now scrolls to the relevant row after sorting by a column.
- **⌨️ Delete Shortcuts:** Added `Del` and `Shift + Del` keyboard shortcuts for trash and delete operations, along with an option to bypass their confirmation dialogs.
- **🕐 "Time Format" View Option:** Added a configurable timestamp display format for the directory explorer.
- **💾 View Preferences Persistence:** View options are now persisted to disk via a new preferences model and restored on launch.
- **🌳 Refresh State Restoration:** Open/expanded tree states are now restored after refreshing a directory.
- **🧮 Deduplicator Interaction Gating:** Deduplicator row interactions are now disabled until the deduplication run has fully completed.
- **📏 Layout Sizing:** Improved the table/statistics panel split sizing and the default name column width.

#### Web App & Browser Viewer

- **🌐 Browser Snapshot Viewer:** Split the project into three crates (`edirstat-core`, `edirstat`, `edirstat-gui`) and launched `edirstat-web`, a wasm32 browser build of the GUI acting as a pure snapshot viewer.
- **🌐 Wasm Demo Snapshot:** Added a wasm-ready MGS3 demo snapshot to the website.
- **🌐 Graceful Web Degradation:** Non-viable UI elements on the web build are now shown disabled with explanatory tooltips instead of being hidden.
- **🌐 Demo & Welcome Improvements:** Improved the demo and welcome screens across the GUI and website, plus website metadata improvements.
- **🎥 Comparison Videos:** Added WinDirStat and WizTree comparison videos to the website.

#### CLI & Headless Tooling

- **💾 Snapshot Extension Handling:** The `--to` headless snapshot mode now automatically appends the `.edst` extension when not specified, with a clearer help message.

#### Platform & Filesystem

- **🐧 Linux NTFS MFT Scanning:** NTFS drives can now be scanned via the Master File Table on Linux when permissions allow (#14), including information folded in from MFT extension records (#15).

#### Developer Tooling & Testing

- **🧪 Expanded Test Suite:** Added 100+ new unit and integration tests covering the arena, snapshot format, varint codecs, scan engine, coordinator, MFT parser, CLI, and all statistics charts.
- **🚀 itch.io Deploy Job:** Initialized a CI/CD job to deploy multivers binaries and installers to itch.io on release.
- **🛠️ Multi-Target Multivers Script:** Extended the local multivers builder to support multiple compilation targets.

### Changed

#### Performance & Allocations

- **⚡ V3 Snapshot Format:** Introduced a new columnar v3 snapshot persistence format for significant memory and CPU speedups.
- **⚡ Transparent Zstd Layer:** Made the snapshot zstd compression layer transparent to loaders and added an optional uncompressed mode (`--no-compression`).
- **⚡ Frozen String Pool:** Added a frozen variant of the arena `StringPool`, reducing indexing memory.
- **⚡ Compact Timestamps:** Removed access-time support and packed timestamps as `u32` epoch seconds.
- **⚡ BitSet Explorer Cache:** Switched cached explorer matches from `Vec<bool>` to a `BitSet`.
- **⚡ MFT Metadata Records:** Avoided collecting the first 16 (metadata) NTFS records during MFT scans.

#### Platform Compatibility & Hardening

- **🛡️ Snapshot Bounds Checking:** Significantly strengthened bounds checking in the snapshot persistence loader.

#### Project Maintenance & Build Configuration

- **📦 egui v0.36:** Upgraded the UI stack to egui v0.36 and `egui-table-kit` v0.6, vendoring `egui-notify` in-tree (upstream no longer updated).
- **📦 Dependency Updates:** Bumped project dependencies throughout, including `compact_str` v0.10 and the web/npm packages.
- **⚙️ Toolchain Update:** Updated the Rust nightly compiler toolchain to `nightly-2026-07-15`.
- **⚙️ GitHub Actions Updates:** Unified all CI/CD workflow actions to their latest major versions (`checkout@v7`, `upload-artifact@v7`, `download-artifact@v8`).
- **🧹 Engine Cleanup:** Refactored the traversal engine's worker context handle and renamed the deduplicator tab module.
- **🧹 Git Ignore Rules:** `target/` directories are now ignored at any repository depth.
- **📦 crates.io README:** The `edirstat` crate now renders the repository's root `README.md` on crates.io via the `readme` manifest field, retiring the separate crate-local blurb.
- **📄 Documentation:** Linked the project website from the README.

### Fixed

#### Directory Scanner & Deduplicator

- **🏁 Traversal Termination Race:** Fixed a work-stealing termination race in the parallel scanner that could truncate scans early on deep directory trees — an idle worker could declare completion while tasks sat unpicked in local worker queues. Termination is now driven by an in-flight task counter, backed by multithreaded stress regression tests.

#### GUI & Interactive Elements

- **🖱️ Hover Occlusion:** Fixed the table row hover effect being occluded (via `egui-table-kit` bump).
- **🔺 Expand/Collapse Triangle:** Fixed the click hitbox for the expand/collapse triangle in the classic view.
- **🎨 System Theme Detection:** Fixed System theme reading on modern egui.
- **🖼️ Modal Icons:** Migrated modal icons to PNG, avoiding SVG text rendering issues.
- **📐 View Dropdown Icons:** Fixed an icon alignment inconsistency in the View dropdown.
- **🔄 Refresh Timing Cache:** Fixed directory refresh incorrectly re-using cached timing results.
- **♻️ Cache Invalidation:** Made GUI cache invalidation robust across data changes.
- **🌳 Tree Header Render:** Fixed the explorer tree header rendering on error, and a header padding clip issue.
- **🌐 wasm Gating:** Improved feature gates for wasm no-op paths, and fixed feature gating of the `egui-async` image loader call.

#### Cross-Platform & Windows

- **🪟 Windows Cancel Token:** Corrected the cancel token arguments for the Windows traversal path.

#### Localization & Web

- **🌍 Translation Fixes:** Corrected the Dutch `selection-items` string, and resolved German translation conflicts and typos.
- **🌐 Favicon Packaging:** Corrected asset packaging for the website favicon.

#### Project Maintenance

- **📦 crates.io Packaging:** Moved compile-time-embedded assets (licenses, locales, and images) into the `edirstat-gui` crate so every published crate builds standalone on crates.io, backed by a new regression test.
- **🍏 macOS Bundle Versioning:** Fixed stale hardcoded version strings in macOS app bundles; `CFBundleShortVersionString` is now generated from `Cargo.toml` in both CI/CD workflows.
- **🧪 Case-Sensitivity Test Portability:** Fixed the `$MFT` probing tests to detect filesystem case sensitivity at runtime instead of assuming case-sensitive semantics, resolving macOS CI failures.
- **🔢 Version Sync:** Synchronized version numbers across all manifests.

### 💖 Contributors & Thanks

- **[@Lej77](https://github.com/Lej77)** — for the NTFS `$MFT` fixes and improvements, including Master File Table scanning of NTFS drives on Linux (#14) and support for folding in MFT extension records (#15).
- **[@AlexanderSchuetz97](https://github.com/AlexanderSchuetz97)** — for the many feature requests, German translation review, and extensive bug testing that helped shape this release.

---

## [v2.0.1] - 2026-06-29

### Added

#### Documentation & Media

- **📽️ Video Demos:** First frame thumbnail for comparison videos previewing correctly on GitHub

### Changed

#### Project Maintenance

- **📦 Crate Metadata:** Refined the project description in `Cargo.toml` to explicitly highlight the deduplication capabilities.

### Fixed

#### GUI & Interactive Elements

- **📊 Snapshot Status Bar:** Restored total files, directories, and byte counts in the bottom status bar when loading a saved `.edst` snapshot file.

#### Build Configuration & Tooling

- **🛠️ Multi-CPU Target Builder:** Fixed the target-CPU optimized builder script (`build_local_multivers.sh`) to conditionally compile static linking flags on supported targets, cleanly purge conflicting build suffixes, and enforce the default system linker to avoid compilation failures on Linux GNU targets.

---

## [v2.0.0] - 2026-06-21

Version 2.0.0 focuses on performance optimizations, architectural hardening, and broader platform compatibility. Key updates include the integration of a Windows-native NTFS Master File Table (MFT) driver for faster scanning, a classic WinDirStat-style layout option, and headless command-line snapshot capabilities. Additionally, this release refactors several critical paths—such as transitioning snapshot persistence to a safe, Zstd-compressed format and replacing unsafe operations with compiler-optimized safe Rust—to improve reliability and resource efficiency across all supported operating systems.

The project also has a new website at: [edirstat.com](https://edirstat.com)!

### 📦 Distribution Model & Project Support

eDirStat is, and will always remain, entirely open-source and free. However, to support continuous development, engineering, and maintenance costs, **official pre-compiled binaries for Windows, macOS, and Linux are distributed exclusively as a paid download via [Itch.io - xangelix.itch.io/edirstat](https://xangelix.itch.io/edirstat)**.

- **100% Open Source:** The complete codebase is free of charge and publicly available under the permissive **MIT License**. If you prefer to build the tool yourself, you are welcome to compile the source code on Windows, Linux, or macOS at no cost. Instructions are provided in the `README.md`.
- **Package Managers:** Package managers and their repository maintainers are welcome to bundle and distribute eDirStat through their respective channels at no cost, provided that it is distributed un-paid, "unofficial", and under the MIT License.

Purchasing precompiled packages directly funds the engineering efforts required to keep eDirStat fast, secure, and compatible with the latest operating systems.

### Added

#### Windows & NTFS Integration

- **🪟 Windows NTFS MFT Driver:** Integrated a new Windows-native NTFS driver utilizing the Master File Table (MFT) for near-instantaneous drive scanning on Windows.
- **🪟 Administrator Restart Modal:** Added a prompt to restart the application as administrator to allow Master File Table (MFT) access on Windows.
- **🪟 Windows UNC Path Stripping:** Automatically strip UNC volume prefixes (such as `\\?\`) from directory paths in all visual components.

#### GUI Enhancements & Features

- **🗂️ WinDirStat Layout Mode:** Added a brand new WinDirStat-style layout mode for a classic, familiar disk usage visualization.
- **☑️ Multi-Select & Multi-Operations:** Added support for selecting multiple items and performing bulk operations in the GUI.
- **❓ "How it Works" Modal:** Added an informative explanation modal to help users understand the deduplication process.
- **🌳 Default Root Selection:** Automatically selects the root directory node upon loading, improving the initial navigation flow.
- **⏱️ Scan Stats Persistence:** Retained the elapsed scan time and scanning speed in the status bar even after the scan has finished.
- **⏱️ Millisecond Scan Timing:** Switched the GUI elapsed scan time to display millisecond-level precision.
- **📋 Clipboard Tools:** Added "Copy Name" and "Copy Path" tools to easily copy file metadata from the directory tree.
- **🔆 Scan Button Highlight:** Added a subtle glow/highlight effect to the "Scan Directory" button when no scan has been run or directory data is empty.
- **📊 New Table Implementation:** Switched to a robust, feature-rich table view powered by `egui-table-kit`, supporting horizontal scrolling and cleaner row selection/operations traits.
- **📅 Created Time Column:** Added a "Created" column in the directory tree/explorer view (positioned before "Modified") to view file creation dates.
- **🔄 Root Refresh Support:** Restored the ability to refresh/rescan the root node directly in the directory explorer.
- **ℹ️ Update Checker:** Added an update checker to the "About" modal to easily check for new versions of the application.
- **📊 Item and Directory Count Sorting:** Added full support for sorting the directory explorer view by item and subdirectory counts.
- **🛡️ Restricted Permissions Handling:** Added detection and safe handling of folders with restricted access/permissions, marking them as "No Permission" in the UI rather than failing the scan.
- **🔔 Toast Notifications:** Integrated interactive toast notifications (success, warning, error, info) for file manager operations, terminal launching, and deduplication hardlinking/softlinking.
- **🎨 Squared Logo Asset:** Created a new subtext-less squared SVG logo variant for keyart and promotional purposes.
- **⚖️ Dependency Licenses Modal:** Added an open source license viewing modal inside the About dialog to display packaged licenses for dependencies.

#### CLI & Headless Tooling

- **🚀 CLI / Positional Arguments:** Added support for passing a directory path as a positional command-line argument to automatically start scanning on startup.
- **🚀 Headless Snapshot Mode:** Added a headless command-line mode to run directory scans and automatically save results to a `.edst` snapshot file, bypassing the GUI.

#### Project Infrastructure & Packaging

- **🍏 macOS Sandboxing Entitlements:** Packaged the macOS app with proper sandboxing entitlements for improved security and smoother OS integration.
- **📦 Windows Installer (Inno Setup):** Added support for building proper Windows setup/installer binaries (`.exe` via Inno Setup) in the CI/CD pipeline on every commit.
- **⚙️ EditorConfig:** Added an `.editorconfig` file to establish and enforce consistent coding styles across different editors.
- **⚖️ MIT License:** Formally initialized the repository with the MIT License.
- **💖 GitHub Sponsors:** Added sponsor/funding configuration pointing to `xangelix` to support the project.
- **📄 Changelog:** Created a clean, practical, and exciting changelog documenting all previous releases.
- **📊 Benchmark & Demo Media:** Added comparison benchmarks against QDirStat and WinDirStat in the README, along with high-quality demonstration videos (drag race, deduplicator demo, and WinDirStat layout mode).
- **🛡️ Forbid Unsafe Code Directive:** Added `#![forbid(unsafe_code)]` at both binary and library crate entry points to ensure compilation-level code safety.
- **📦 Multi-Target CPU Windows Runner:** Integrated `cargo-multivers` builder to compile distinct, target-CPU optimized Windows binaries and package them inside a single wrapper crate (`runner/`) using `multivers-runner`.
- **⚖️ Packaged License Generation:** Integrated `cargo-about` to generate target-specific open source license lists (`assets/licenses/<target>.md`) and packaged them into the binary using `include_packed`.

#### Web App & Simulator

- **🌐 eDirStat Web V2:** Redesigned and launched the official product website (`/web`) featuring an interactive, live simulator for the cryptographic deduplication pipeline and treemap dashboard.
- **🌐 Responsive Displays & Ratios:** Expanded CSS layout grids and flexbox viewport definitions to support a wide range of mobile and ultra-wide monitor aspect ratios without clipping.
- **🌐 Deduplicator Simulator:** Built a fully client-side animated simulator of the eDirStat deduplication process, showing steps like size partitioning, header hashing, midpoint/suffix matching, and BLAKE3 checking.
- **🌐 Speed Multipliers:** Added scanning speed multipliers comparison to the website simulator charts.
- **🌐 Favicon Integration:** Added a website favicon referenced from `assets/img/`.

#### Developer Tooling & Testing

- **🛠️ Tracy Profiling:** Integrated basic support for Tracy-based profiling to assist in performance diagnostics.
- **🧪 Typos Check CI/CD:** Initialized automated spelling/typos check workflow in the CI/CD pipeline.
- **🧪 Criterion MFT Benchmarks:** Added a benchmarking suite using `criterion` to measure and track Master File Table (MFT) parsing performance.
- **🧪 Comprehensive Test Suite:** Added 55 new unit and integration tests across the codebase, significantly expanding test coverage for charts, model arena, persistence, and directory traversal.

### Changed

#### Performance & Allocations

- **⚡ Memory & Speed Optimizations:** Dramatically reduced allocations across the board by adopting `CompactString` in engine models, precalculating directory counts, and reducing deduplicator allocations.
- **⚡ Parallel MFT Parsing & Sharded Pool:** Parallelized MFT record processing and introduced a sharded `StringPool` to maximize multi-core CPU utilization, yielding a ~49% speedup.
- **⚡ MFT Flat Representation:** Implemented a flat memory representation for hierarchy resolution in the MFT driver, reducing traversal times by ~9.6%.
- **⚡ Sector-Aligned DMA Reads:** Implemented unbuffered, sector-aligned DMA read operations in the MFT driver to bypass OS caching and accelerate disk reading by ~6.9%.
- **⚡ Manual AVX2 UTF-16 Decoder:** Implemented a manual AVX2-optimized UTF-16 decoder for rapid MFT filename parsing, improving speed by ~4.6%.
- **⚡ MFT Allocation Reduction:** Replaced standard vectors with stack-allocated `SmallVec` in parsed MFT models, reducing heap allocations and boosting speed by ~3.7%.
- **⚡ MFT String Interning & Cache Scaling:** Switched to CRC32-based string interning and scaled up the L1 cache size in the MFT engine for faster path/name resolutions.
- **⚡ SIMD UTF-16 Decoder SSE Fallback:** Added SSE fallback support to the SIMD-accelerated UTF-16 filename decoder in the MFT engine.
- **⚡ Bottom-Up Size Propagation:** Optimized size calculations in the engine coordinator by adopting a bottom-up propagation strategy.
- **⚡ Zero-Allocation & Branchless Search:** Implemented allocation-free, branchless case-insensitive search algorithms in the directory explorer for faster filtering.
- **⚡ Fast Traversal & SIMD:** Integrated SIMD loop optimizations and switched to stack-allocated `SmallVec` for tracking ancestors in deep directories.
- **⚡ Alloc-Free Treemap Rendering:** Optimized the interactive treemap with allocation-free file extension mapping.
- **⚡ Treemap Render Optimizations:** Dramatically optimized interactive treemap rendering by switching to zero-allocation draw calls, discarding sub-pixel draws earlier, and adjusting the pixel precision limit to `0.2` for crisper rendering.
- **⚡ Extension List Caching:** Implemented a cached rendering strategy for file extension statistics, reducing draw calls by up to 50%.
- **⚡ Performance Polish:** Switched key hashing tables to `ahash`'s `RandomState` and replaced the extension map string types with `CompactString` to further minimize heap allocations, and reduced load on the current snapshot mutex lock.
- **⚡ Internment Migration:** Switched file name storage in the arena to use `xgx_intern` for faster lookup and reduced heap allocations.
- **⚡ Linux Explorer Performance:** Cached file permissions details and read owner UIDs/GIDs natively through `libc` to boost explorer rendering speed on Linux.
- **⚡ Extension Color Caching:** Cached file extension color calculations in the GUI theme to reduce CPU load during rendering.
- **⚡ Mimalloc Integration:** Configured `mimalloc` v3 as the default global allocator to accelerate memory allocations across multi-core systems.
- **⚡ Deduplicator Optimizations:** Deferred path string allocations in the deduplicator to minimize heap usage during search.
- **⚡ Zero-Copy Node Storage:** Restored true zero-copy node storage in the file arena to reduce latency and memory overhead.
- **⚡ Lowercase Extension Helper:** Switched to a shared, stack-allocated `with_lowercase_ext` helper for file extension mappings to avoid heap allocations.
- **⚡ Zstd Compression for Persisted Snapshots:** Migrated the snapshot persistence format to a compressed Zstd payload, replacing unsafe copy-on-write memory mapping (`memmap2`) with safe heap allocations during decompression to improve file safety and reliability.
- **⚡ Safe UTF-16 Decoder Optimization:** Replaced unsafe SIMD AVX2/SSE implementations with safe Rust iterators and boundary checks that optimize down to SIMD via LLVM.

#### UI, UX & Visual Polish

- **🎨 Rebranded Visuals:** Replaced existing logos and icons across the GUI and documentation with modern, high-quality SVG/raster variants, and added a utility script for icon generation.
- **🎨 UI & Layout Refinements:** Polished the user interface by organizing bottom panel controls, improving center panel padding, adjusting column spacing, and enhancing modal layouts with higher contrast.
- **🧹 Deduplicator Cleanup:** Disabled the file extensions panel while viewing the Deduplicator tab to reduce visual clutter, and cleaned up tab headings.
- **♻️ Recycle Icon:** Swapped the toolbar recycle icon with a larger, more visible version.
- **✏️ Explorer Column Renaming:** Renamed the "Last Modified" column to "Modified" for a cleaner and more compact header layout.
- **🎨 UI Enhancements:** Improved the table operations buttons styling (removing gray backgrounds for a cleaner look) and styled warning/detail modals with stronger, higher-contrast text.
- **🎨 Treemap Coloring:** Switched to gamma multiplication for interactive treemap color scaling, yielding smoother visual gradients.
- **📄 Zero-Copy Documentation:** Updated website templates, README, and GUI about modals to reflect the migration from zero-copy memory mapping to safe Zstd-compressed snapshots.
- **🌐 Web Disk Simulator Polish:** Cleaned up disk names and models in the website simulator.

#### Platform Compatibility & Hardening

- **🛡️ Persistence Hardening:** Improved overflow protection for memory-mapped persistence files.
- **🗂️ Platform-Native Path Slashes:** Improved cross-platform path slash handling to ensure correct directory traversal and representation.
- **🛡️ Treemap Bounds Protection:** Added robust bounds checks and protections when selecting the root node in the interactive treemap.
- **🛡️ NTFS MFT Driver Hardening:** Significantly hardened the Windows-native NTFS MFT driver with extra safety checks and bounds validation.
- **🛡️ MFT Cross-Platform Separation:** Separated Windows-specific MFT APIs from non-Windows target modules to keep the core engine portable and clean.
- **🪟 MFT Ingestion Refactoring:** Consolidated the Master File Table (MFT) ingestion loop into a dedicated helper function for cleaner, more maintainable code.
- **🧹 Walk Context Refactoring:** Refactored the recursive directory scanner context into a unified `WalkCtx` struct for cleaner and safer code.
- **🐧 Unix Root Scanning Improvements:** Enhanced traversal of the system root on Unix/Linux by automatically filtering out virtual/system directories (such as `/proc`, `/sys`, `/dev`, etc.) and allowing local partition crossing.
- **🛡️ Safe User & Group Resolution:** Replaced unsafe `libc` calls for retrieving Unix usernames and group names with safe APIs from the `uzers` crate.
- **🛡️ Windows Subsystem Execution:** Adopted the `cli-or-gui` crate to dynamically check privileges and run commands, replacing custom platform-specific elevation blocks.
- **🛡️ Elevation Helpers Refactoring:** Cleaned up custom Windows elevation and admin restart APIs by adopting a unified implementation from the `cli-or-gui` crate.
- **🛡️ Safe MFT Chunk Ingestion:** Refactored the MFT ingestion Rayon thread boundaries to split mutable slices safely, completely avoiding unsafe raw pointer calls to `from_raw_parts_mut`.
- **🛡️ Safe Windows FS Type Check:** Replaced unsafe Win32 calls to `GetVolumeInformationW` with safe cross-platform drive inspection APIs from the `sysinfo` crate.

#### Project Maintenance & Build Configuration

- **📦 Dependency Updates:** Bumped project dependencies to their latest versions for improved security and stability.
- **💾 Persistence Format V2:** Bumped the snapshot persistence header to `v2` to support new metadata features.
- **📦 Dependency Upgrades:** Upgraded underlying project dependencies, including updating `egui-table-kit` to version `0.2.1` and integrating `egui-notify`.
- **🪟 Console-Free Windows Executable:** Configured the application so that the console command window does not spawn when launching the GUI on Windows.
- **📦 Release Build Optimizations:** Enabled Link-Time Optimization (LTO thin), symbol stripping, and restricted codegen-units to 1 for release binaries to minimize executable size and improve performance.
- **📄 Documentation & Benchmarks:** Updated the README to list speedup results for WinDirStat, include new context menu options, document positional arguments, refresh performance comparison benchmarks, clean up key feature wording, and link the license locally.
- **⚙️ Toolchain Update:** Updated the local Rust compiler toolchain to `nightly-2026-06-13`.
- **⚙️ Safe Exit Flow:** Avoided calls to `std::process::exit()` in the binary to ensure standard library destructors run cleanly on exit.
- **📄 README Visual Updates:** Combined primary logo images, added a treemap screenshot under the logo, switched to a cleaner treemap-b variant logo, and replaced the drag race video with a first-frame thumbnailed version to speed up page load.
- **⚙️ Toolchain Update:** Updated Rust nightly compiler toolchain to `nightly-2026-06-15`.
- **📦 Dependency Cleanup:** Removed the direct dependency on `libc` as it is no longer required.
- **📦 Dependency Upgrades:** Upgraded underlying project dependencies, including bumping `bytes` and `wayland-protocols` to their latest versions.
- **📦 Dependency Upgrades:** Upgraded `arrayvec` to `0.7.7`, `sysinfo` to `0.39.4`, and `log` to `0.4.33`.
- **📄 README Benchmarks Update:** Updated README benchmarks with program versions, a WizTree drag race video comparison, and updated WinDirStat speed multipliers.
- **📄 Benchmark Disclaimers:** Added program versions and benchmark methodology disclaimers to the README and website.
- **📦 Minimum Cargo Package Files:** Add `include` to `Cargo.toml` to include only necessary files in the package.

### Fixed

#### GUI & Interactive Elements

- **🖱️ Selection Behavior:** Restored the ability to de-select nodes in both the directory explorer and the interactive treemap.
- **🔘 Dropdown Interactivity:** Fixed the click hitbox for dropdown buttons in the directory explorer.
- **🖱️ Treemap & Scatter Plot Bugfixes:** Truncated treemap depth past a set limit to prevent rendering overflows, resolved a block selection issue in the treemap, and improved hover text wrapping on plots.
- **♻️ Cache Clearing on Refresh:** Fixed a bug where cached GUI elements were not cleared during a directory refresh or rescan.
- **🌐 Web Layout Clipping:** Fixed layout clipping bugs on thin displays and small viewports by setting appropriate `overflow-x` properties and max-widths.
- **🌐 WizTree Speed Metrics:** Corrected the WizTree benchmark time representation on the website simulator from 4.41s to 4.38s.

#### Cross-Platform & Windows MFT

- **🪟 Windows Ancestor Traversal:** Resolved a bug in the directory traverser that caused incorrect ancestor resolution on Windows.
- **🪟 Windows Drive Resolution:** Fixed a path-resolution issue for Windows root drives in the directory allocator arena.
- **📦 Cross-Platform Compilation:** Fixed build configurations so that the `windows` crate dependency is only compiled on Windows targets and correctly supports MSVC builds.
- **🪟 Windows GUI Launching:** Fixed the entry point executable logic to properly apply the Windows GUI subsystem directive.
- **🪟 UNC Volume Paths:** Resolved an issue where UNC volume paths were not handled correctly in the Windows MFT driver.
- **🪟 UNC Visual Path Cleanups:** Fixed missing UNC path cleanups across several modals, operations, and explorer views in the GUI.
- **🧪 Test Suite Fixes:** Updated path reconstruction unit tests for Windows drive compatibility.
- **📦 Unix-only Dependencies:** Restricted the `uzers` dependency compilation to Unix/Linux targets to avoid MSVC/Windows compile failures.

#### Directory Scanner & Deduplicator

- **🧹 Deduplication Group Validation:** Fixed a bug in the deduplicator where error-prone groups were not disqualified properly.
- **🌀 Directory Cycling Prevention:** Fixed a potential infinite loop or dir cycling bug during recursive `walk_dir` scanning.
- **⏱️ Epoch Formatting Overflow Protection:** Added checks to prevent year overflow in Unix timestamp date/time conversion.

#### Documentation & Build Pipelines

- **🍏 macOS Packaging:** Fixed incorrect icon paths in the macOS CI/CD release configuration.
- **🧪 CI/CD Toolchain Pinning:** Updated CI/CD test and release workflows to compile with `nightly-2026-06-13` to match the local toolchain.
- **📝 Clippy Warnings in Docs:** Fixed documentation formatting and naming to eliminate Clippy lints.
- **🧪 Clippy Lints:** Resolved new miscellaneous Clippy warnings introduced by the latest Rust nightly compiler.
- **🧪 Safe UID Checks in Tests:** Replaced unsafe direct `libc::getuid()` calls in unit tests with a safe command execution of `id -u`.
- **🧪 Clippy Lints:** Resolved clippy warnings around thread-local constant initializers on Windows targets.
- **🌐 Web Deployment fixes:** Switched the automated deployment of the website to native GitHub Pages actions and ensured logo assets are properly retained in the build directories.
- **🧪 CI/CD License Tests:** Removed non-deterministic `cargo-about` license checks from CI/CD pipeline tests.
- **🧪 CI/CD Safe Directory:** Configured Git safe directory settings in CI/CD runner to resolve checkout permission errors.
- **📝 Typos Whitelist:** Added the assets directory to the typos configuration whitelist.

---

## [v1.1.0] - 2026-06-05

### Added

- **⚡ Parallel Deduplication:** Hashing is now fully parallelized using the Rayon library, making duplicate checks dramatically faster on multi-core CPUs.
- **🗑️ Safe Trashing:** Added the option to move files to the system Trash/Recycle Bin instead of permanently deleting them, protecting you from accidental data loss.
- **🔗 Hardlink & Softlink Support:** You can now create and manage hard/soft links directly in the Deduplicator tab to reclaim space without losing file access.
- **📁 Local Directory Refresh:** Right-click a folder to refresh its contents instantly without having to scan your entire drive again.
- **📈 Duplicate Waste Chart:** Added a new visualization showing which file extensions are wasting the most space on duplicates.
- **🎯 Smart Duplicate Selection:** Added one-click helpers to select duplicates based on shortest, longest, oldest, newest, or root-most paths.
- **❌ Explorer Visuals:** Folders and files marked for deletion in the deduplicator are now highlighted directly in the main directory tree.

### Changed

- **⚙️ Layout Improvements:** Reorganized the Deduplicator tools into clean, logical dropdown menus and refined the color palette.
- **📦 Under-the-hood Refactoring:** Reorganized backend code modules for better performance and long-term stability.

---

## [v1.1.0-rc.1] - 2026-05-26

### Added

- **👥 First-Gen Deduplicator:** Introduced a new deduplication engine and UI tab to find and clean up byte-for-byte identical files.
- **🔍 Regex Explorer Search:** Added support for robust regular expression filtering in the directory explorer.
- **🌍 Commit Builds:** Set up automatic builds for macOS, Windows, and Linux on every commit to catch issues early.

### Changed

- **🖥️ Screen Friendly:** Adjusted the default window size to `1200x800` for a better fit on standard displays.
- **📊 Plot Organization:** Cleaned up GUI rendering by splitting up charts and plots into their respective modules.

### Fixed

- **🎨 View Tweaks:** Fixed the text color for "Monospace Paths" and updated the "Collapse All" menu option to use a clearer eject icon.

---

## [v1.0.10] - 2026-05-24

### Fixed

- **🍎 macOS Releases:** Fixed a file path typo in the release pipeline that prevented macOS aarch64 binaries from packaging correctly.

---

## [v1.0.9] - 2026-05-24

### Added

- **🍎 macOS Support:** Added macOS builds and native test coverage to our CI/CD pipelines to ensure macOS users get a first-class experience.

---

## [v1.0.8] - 2026-05-24

### Added

- **🪟 Windows Application Metadata:** Configured Windows resources so the executable displays the official eDirStat icon and details in File Explorer.

---

## [v1.0.7] - 2026-05-24

### Fixed

- **📄 Docs and Media:** Fixed a duplicate screenshot in the README and restored proper Git LFS settings for the screenshots directory.

---

## [v1.0.6] - 2026-05-24

### Fixed

- **🎨 Icon Quality:** Re-rendered the official eDirStat icon variants to scale perfectly across different screen resolutions.

---

## [v1.0.5] - 2026-05-24

### Changed

- **🧼 Repository Cleanup:** Removed heavy LFS (Large File Storage) configs and updated the main application icon to use a lightweight, non-LFS path.

---

## [v1.0.4] - 2026-05-24

### Added

- **🪟 Windows Builds:** Added Windows executable builds to the automated GitHub release matrix.

---

## [v1.0.3] - 2026-05-24

### Changed

- **🏷️ Binary Naming:** Renamed the compiled executable binary from `main` to `edirstat` for clarity.

---

## [v1.0.2] - 2026-05-24

### Changed

- **📄 Documentation:** Cleaned up code fence blocks and formatting in the README.

---

## [v1.0.1] - 2026-05-24

### Added

- **🎉 Initial Stable Release:** The first official release of **eDirStat**!
- **⚡ Lightning-Fast Directory Traverser:** A work-stealing, multithreaded directory walker that scans millions of files in seconds.
- **🗺️ Interactive Treemap:** A visual map of your storage using adaptive HSL gradients. Click blocks to find them in the tree view instantly.
- **💾 Fast Snapshots:** Save and load directory states in milliseconds using memory-mapped `.edst` files.
- **📈 Rich Analytics:** A suite of visual charts, including size distribution, file age vs. size, extension boxplots, and directory composition timelines.
- **🚀 Status & Control:** Live worker thread indicators and smooth, responsive navigation.
