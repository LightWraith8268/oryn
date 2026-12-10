# Known issues

Things that are broken and not yet fixed, with what is actually known about
each. A failure that is only suspected to be pre-existing is written as
suspected; one that has been checked says so and gives the evidence.

## `relative_and_traversal_profile_roots_are_refused` fails on Windows

**Status:** pre-existing upstream failure, verified. Not caused by the fork.

`apps/oryn-deck/src/profile_root.rs` asserts that a profile root containing
`..` is refused with `ProfileError::ParentTraversalInProfileRoot`. On Windows
it is not refused, and the assertion fails.

**Evidence.** The same test was run on the pre-rebrand tree, in a git worktree
at the commit before `oryn-rebrand apply` was run:

```
test profile_root::tests::relative_and_traversal_profile_roots_are_refused ... FAILED
panicked at apps\deckcraft\src\profile_root.rs:222:9
```

It fails identically there, under the original crate and path names. A diff of
`profile_root.rs` across the rebrand shows only name substitutions — display
strings, package ids and install-directory names — and no change to any
control flow.

**Where the bug is.** `validate_and_prepare_root` is not in this repository.
It comes from `craft-nightly` in craft-libs, which the rebrand does not touch
and which is pinned by revision. Fixing it means forking craft-libs, which is
on the list in `docs/upstream.md` but has not been done.

**Severity.** Low. The profile root is supplied by whoever launches the
application, usually through a command-line flag, so this is a sanity check
rather than a boundary between privileges. It is still a check that claims to
hold and does not, which is why it is written down rather than quietly
tolerated.

**Not done:** the test is not skipped, ignored or weakened. It fails, and the
suite is therefore red on Windows until the dependency is fixed.
