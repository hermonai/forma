# Preparing a FORMA build

The current branch is a source preview. The workspace keeps version 0.69.0 so host and client versions remain comparable to the fork point. No FORMA package, update channel or hosted app is promised.

1. Record the reviewed commit and clean worktree. Review [parity](../migration/UPSTREAM-CAPABILITY-PARITY.md), [regressions](../migration/REGRESSION-REPORT.md), [licence scope](../migration/LICENSING-AUDIT.md) and human icon review.
2. Run the [developer checks](TESTING.md) and the full CI suite. Build and install on clean target hosts. Check opening an old design and a new save, CLI discovery, cancellation and uninstall alongside the original app.
3. Verify the owner of every signing key, registry, app identifier, entitlement, update feed, linked service and support location. Generate and verify fresh FORMA artefacts and checksums. Exclude historical branding and unrelated credentials.
4. Review [release notes](../../CHANGELOG.md) against the tested files. Record missing platforms and regressions before requesting approval.

Distribution workflows check `FORMA_DISTRIBUTION`. Keep it unset during development. A release requires explicit authorization and separate configuration of the intended destinations. The [detailed packaging guide](../releasing.md) retains platform recipes whose production setup has yet to be validated.
