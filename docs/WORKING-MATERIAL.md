# Working material retention

Product/API documentation and active conformance fixtures belong in this repository.
Per-run reports, progress journals and execution plans are working material and
remain locally ignored. They must not be added to implementation commits.

The existing material is preserved in the [private immutable working archive](https://github.com/system-design-foundry/bootstrap-artifacts/releases/tag/working-material-2026-10-13-before-branch-push).
Its ZIP retains original repository/path names, and manifest.json records every
file SHA-256 and original branch head. The archive receipt identifies the ZIP digest.
Technical contracts, generated library outputs and active test/budget/inventory
fixtures remain tracked. Preexisting frozen language-acceptance inputs remain
available to their validation tools.

Existing Git history is retained so pinned commits and bootstrap artifacts stay
valid. Earlier tracking files therefore still exist in history; they are excluded
from the current branch tip rather than removed by rewriting commits.
