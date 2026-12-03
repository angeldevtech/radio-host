# Routine for a station baseline

Inputs are a station ID and an optional chunk size (default 60). Work from
the latest integrated content on `develop`. Follow the repository's
worktree and content rules.

1. Read the station's `content/station/<station>/baseline.json`, the shared
   `content/station/baseline-topics.json`, the [baseline workflow](../../docs/station-baseline.md),
   and the [content schema](../../docs/specs/content-schema.md). Read the
   [writer guide](../style/writer-guide-v3.md), host rules and owner
   preferences. Read the profile and persona JSON for all three configured
   hosts. Browse the station's existing generic material and note openers,
   punchlines and adjacent-track constraints.
2. Run `radio baseline next --station <station> --size 60 --json` (or the
   requested size). Use `cargo run -p radio_cli --` when the binary is not on
   PATH. Take the station, language, slot, kind, host order, fits and tags
   from each assignment. With an empty queue, check status and report
   completion. With seed shortages, report the blocked topic and finish any
   assigned work. Create the task branch `content/baseline-<station>-<chunk>`
   from the same snapshot, using the returned chunk ID.
3. Write one script per assignment. Give each a fresh ID from `radio new-id`
   and use `status: "draft"`, `created_by: "routine:station-baseline"` and the
   actual creation timestamp. Create
   `content/generic/<station>/baseline-<chunk>.json` and put ID assignments
   in `content/generic/<station>/baseline-<chunk>-ids.json` so they can be
   rewritten independently. Leave empty files out. Use the literal
   `{station}` placeholder on IDs. Dialogues use two or three configured
   hosts in ordered turns, with null `persona` and `text`.
4. Let the fact or premise be ammunition and the personality be the delivery.
   Use the assigned flavor, topic seed and angle to pick a concrete situation,
   then write the scene as people talking. Give each voice a reason to jump
   in. Make the payoff follow from the setup, then cut. For a premise with
   earlier variants, read those scripts and find a different source of the
   joke and a new ending. Preserve the three assignment tags verbatim. Keep
   fiction out of the fact list, verify and source factual claims, and date
   out fast-aging topics with `expires_at`. Exclude politics, religion,
   tragedies and defamation. Keep signatures sparse and within persona caps.
5. Check what the music line assumes. A neutral slot must work with any
   adjacent record. Preserve assigned genre and tempo constraints, and add
   energy or mood constraints when the words depend on them. Read each line
   aloud. Check the station's openers, repeated premises, catchphrases and
   sign-offs before committing.
6. Run `radio validate content/` and `radio baseline lint --station <station>`.
   Fix findings introduced by the chunk. You can use `--strict` for a
   station with no outstanding lint findings. Run status again to verify
   which gaps moved and confirm the next chunk offers fresh seed IDs. Commit
   with `content(baseline): add <n> <station> scripts`. Report the chunk ID,
   validation results and any pre-existing findings or seed shortages.
