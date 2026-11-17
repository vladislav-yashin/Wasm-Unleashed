# Resume a local asset revision

Use a short handoff when work spans sessions or costly generation, rebuilding
or browser inspection has completed. Store it with ignored task artifacts.
Record enough to resume without replaying the conversation:

- User scope, approved appearance and remaining requests; distinguish observed
  defects from unconfirmed diagnoses.
- Last accepted catalog name/ID, immutable manifest path/hash, resource path/hash
  and baseline/archive paths. An ID alone changes meaning on update.
- Candidate stage: generated, rebuilt, decoded, registered, browser-inspected,
  or archived. Keep these as separate facts.
- Allowed changed entries/regions and invariants already checked.
- Commands/helpers with arguments, assumptions and reusable source locations;
  do not rely exclusively on ignored helpers absent in another checkout.
- Evidence paths, actual browser/backend coverage, unresolved locations and
  task-owned processes still running, if any.
- Next concrete action and any explicit user approval still pending.

Use repository-relative paths where possible. Local installation paths can be
inputs in a private handoff but must not become shared skill defaults. Omit
credentials, image encodings and long transcripts; link reports and previews.

On resume, inspect actual files, hashes, catalog and worktree state. A handoff
reports earlier observations; it is not proof that the current candidate is
identical. Avoid rerunning costly checks when inputs and evidence are unchanged.
Continue at the first incomplete or invalidated stage.

Before delivery, regenerate the ZIP after the last accepted payload change.
Check CRC, config revision, exact game-relative paths and hashes against the
registered manifest; documentation belongs outside the game payload. An old ZIP
and newly registered object can disagree despite sharing a version name. Keep
the previous accepted archive and immutable manifest for rollback.
