# Exploratory testing report: messrust, 2026-12-05

## Result

All three journeys are explored. Five bugs are confirmed and filed. One
observation is unresolved.

| Issue | Bug | Journey |
| --- | --- | --- |
| [#244](https://github.com/quality-gates/messrust/issues/244) | The GitLab report has absolute paths in `location.path`. | 1 |
| [#245](https://github.com/quality-gates/messrust/issues/245) | The GitLab report gives two findings the same fingerprint. | 1 |
| [#246](https://github.com/quality-gates/messrust/issues/246) | The README `--reportfile` example fails without the parent directory. | 1 |
| [#247](https://github.com/quality-gates/messrust/issues/247) | `--ignore-tests` reports unused code in test-only `impl` blocks and methods. | 3 |
| [#248](https://github.com/quality-gates/messrust/issues/248) | `LackOfCohesionOfMethods` ignores fields that a `self` pattern reads. | 3 |

Before filing, we searched open and closed issues and the earlier reports. The
repository has no `CONTEXT.md`, `docs/adr/` or `.out-of-scope/`. We found no
duplicate report and no rejection for these five bugs. #247 is related to the
closed issue [#154](https://github.com/quality-gates/messrust/issues/154). The
fix comment on #154 says that function-level rules also stop on test-only `impl`
methods. Thus #247 can be a regression. We did not find the commit.

## Build and starting state

* Source: `main` at `4f3ff83006a920e9d1083e3b2c3e310f9a60413e`.
* Binary: `messrust 0.1.17`, `cargo build --release --locked`, Cargo 1.85.1.
  See [build log](evidence/build.log).
* Container: image from `dev.Dockerfile`, 2 CPUs, 3 GiB of memory.
* Interface: the public command line.
* Fixtures: new files in a scratch directory for this run.

## Replay

Build the release binary in the development container. Then run:

```bash
docker exec "$name" bash docs/exploratory-testing/2026-12-05-messrust/replay.sh
```

The script copies [fixtures](fixtures/) to a temporary directory. It makes the
fixtures that are not in git. Its output from this run is in
[replay.log](evidence/replay.log). The script merges standard error into
standard output. The other logs come from the first drivers, so their paths
differ.

## Journeys

### 1. Run a CI gate and read the reports

Goal: a CI job gets a correct exit code and a report that its consumer can read.

Exercised: all nine formats; files with a parse error and with invalid UTF-8; a
file name with `&`, space, `<`, `>` and `"`; both `--ignore-*-on-exit` options;
`--reportfile`; bad and missing option values; unknown rule names; path lists;
an extra argument; test paths with `--ignore-tests`.

Observed: exit codes and option errors agreed with the documentation. The JSON
report file parsed. The XML formats and HTML escaped the odd file name. The
`html`, `sarif`, `gitlab` and `checkstyle` formats printed processing errors on
standard error, so the fix for #100 holds. An extra argument is now an error, so
the fix for #239 holds.

Bugs: #244, #245, #246. Evidence: [journey1.log](evidence/journey1.log),
[GitLab replays](evidence/bugs-244-245.log),
[report file replays](evidence/bug-246.log),
[GitLab promise text](evidence/gitlab-docs.txt).

### 2. Apply a team policy and exceptions

Goal: a team ruleset, suppression comments and `--ignore-tests` select the
intended findings.

Exercised: nested relative ruleset references, also from a second working
directory; priority override and priority filters; next-line, same-line, block-comment
and region directives; directive text in a doc comment and in a string; test-only
`cfg` forms; incorrect ruleset input.

Observed: the references, the priority override and the filters worked.
Next-line, block-comment and named region suppressions worked. The same-line form
`messrust-disable-line` had no effect. The documentation does not offer this
form. `cfg(all(test, unix))` code was skipped.
`cfg(any(test, feature = "x"))` code was analyzed, which is correct.

Bugs: none new. Evidence: [journey2.log](evidence/journey2.log).

### 3. Trust the findings on modern Rust

Goal: the rules give correct findings on ordinary modern syntax.

Exercised: `let ... else`, `self` destructure, inline format captures, closures,
`Self::helper` as a value, labelled loops, an async block, test-only items, and
the `design` rules for global state, empty error arms, exits and counts in loops.

Observed: we saw no incorrect unused-code finding on the syntax in `a.rs`.
`a.rs` gave an LCOM4 value of 2 for `Cache`. From `docs/design.md`, we expect 3,
because `describe` uses only `label`. The miss in #248 can explain this. We did
not replay this case separately.

Bugs: #247, #248. Evidence: [journey3.log](evidence/journey3.log),
[minimal replays](evidence/bugs-247-248.log).

## Confirmed bugs

Each issue holds the user impact, the replay steps, the expected result, the
actual result and the likely cause. We did not verify a cause with a code change.

| Issue | Start | Actual | Expected | Replays | User impact |
| --- | --- | --- | --- | --- | --- |
| #244 | One file with a finding | `location.path` is absolute. The fingerprint changes with the checkout directory. | A path relative to the repository | 2 directories, 2 times each, with the two-finding file of #245 | GitLab asks for relative paths. We did not test the effect on a GitLab server. |
| #245 | Two unused locals on one line | 2 findings, 1 fingerprint | 2 fingerprints | 4 | GitLab documentation says that it shows one entry. We did not test this on a server. |
| #246 | A project without `reports/` | Exit `1`, "No such file or directory" | The README command works | 2 | Low. The user must make the directory. |
| #247 | A `#[cfg(test)]` `impl` block or method | Unused-code findings with `--ignore-tests` | Exit `0` | 2 | A production-code gate fails on test code. |
| #248 | A method that destructures `self` | LCOM4 value 2 | LCOM4 value 1 | 2 | A cohesive type fails the gate. |

For #244, the promise is in `docs/usage.md` ("GitLab Code Quality should show
findings on the merge request") and in the GitLab documentation. The README shows
the GitLab CI configuration.

## Unresolved

**A file was absent from the first run of journey 1.** The first output did not
name the file with the odd name
([first run](evidence/journey1-first-run.log)). Three later runs of the same
driver on the same directory, and the rerun, did name it. Fifteen runs that each
made a new directory and ran immediately also named it. These fifteen used three
source files without `binary.rs`, so their start state was not the same as the
first run. Their driver was not kept
([counts](evidence/journey1-odd-name-replays.log)). The cause is not known. The
container read the files through a bind mount, which is a possible cause that we
did not test. Next check: if it occurs again, list the directory in the
container immediately before the run.

## Other observations

These are not filed.

* `messrust-disable-line` gives no suppression and no message. The README and
  `docs/usage.md` do not list this directive.
* `--reportfile --strict` uses `--strict` as the file name. Strict mode is then
  off. Suggestion: reject a report path that starts with `--`.
* `messrust-disable` and `messrust-enable` without rule names do nothing. A test
  (`directive_without_rule_names_does_not_suppress`) shows that this is intended
  for `disable-next-line`. The README line "Region form: `messrust-disable` /
  `messrust-enable`" does not say that names are necessary.
* With `--ignore-tests`, these were still analyzed: `#[test]` and
  `#[tokio::test]` functions outside a test module, a free `#[cfg(test)]`
  function, a `#[cfg(test)]` statement and a `#[cfg(test)]` struct.
  `docs/usage.md` does not list them as skipped. The triage brief of closed issue
  [#172](https://github.com/quality-gates/messrust/issues/172) says not to extend
  `--ignore-tests` to crate-root items that tests then reported.
* With `--ignore-tests`, the explicit file path `tests/it.rs` was analyzed. The
  source applies test directory names relative to the given path. Closed issue
  [#162](https://github.com/quality-gates/messrust/issues/162) asked that an
  explicitly given path is not skipped because of directory names above it.
* A ruleset accepted a non-numeric property value and a misspelled property name
  without a message. Open issue
  [#206](https://github.com/quality-gates/messrust/issues/206) covers property
  validation.
* A ruleset also accepted priority `9` and an `exclude` name that does not exist.
  A missing rule reference gave a warning only with `-v`.
* `GlobalVariable` did not report a `static mut` that changes only through
  `std::mem::swap`. The documentation promises only assignments.
* The SARIF report wrote the odd path into `uri` without percent encoding. We
  did not check this with a SARIF consumer.

## Procedure deviations

* The first drivers for journeys 1 and 2 and for the README replay wrote
  temporary files to `/tmp` in the container, outside the scratch directory:
  `/tmp/o`, `/tmp/e`, `/tmp/r.json` and the directory `/tmp/p`. We removed them.
  Then we ran journeys 1 and 2 and the README replay again with all temporary
  paths in the scratch directory. The logs for journeys 1 and 2 and for #246 in
  `evidence/` are from these reruns. The journey 2 output was the same. The
  journey 1 output differed only in the odd file name (see "Unresolved") and in
  the `ansi` format that we added.
* During the independent review, the reviewer wrote one temporary file,
  `/tmp/x`, on the macOS host, and removed it immediately. We then did the
  comparison of the two journey 1 logs again inside the scratch directory.
  The rerun lost no output line, except that one standard error line moved. Its
  new lines are the odd file and the `ansi` format. We ignored column widths,
  times, temporary paths and fingerprints.
* The container did not use all the settings in `CLAUDE.md`. It had 3 GiB of
  memory with 6 GiB of memory plus swap, no process limit and no `tmpfs` mounts.
  `target/` was in the checkout. The shared Cargo download cache was mounted, as
  the fleet storage policy permits. The final cleanup of the run removes
  `target/`.

## Not explored

* Upload of a report to GitHub, GitLab or a SARIF consumer.
* Color output on a real terminal and the `--color` option.
* The `explicitness` ruleset.
* Installation from a package registry.
* macOS and Windows binaries.
* Large source trees, symbolic links and performance.
