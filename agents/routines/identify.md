# Routine: identify

Confirm artist credits and titles for tracks with incomplete tags. Read
`docs/specs/library-manifest.md` and the identity override section of
`docs/specs/content-schema.md`.

1. Run `radio identify-queue --limit 60 --json`. Research at most **60**
   tracks per run. Use the queue order, which prioritizes tracks appearing in
   more playlists. If previous run summaries show unresolved tracks blocking
   the first batch, use the full queue to select the next eligible entries.
2. When a YouTube ID is available, open the video page. Look for the official
   artist or label channel and the artist and song in the video title. Use
   MusicBrainz or Wikipedia to confirm the credited artists, title, and
   version. Without an ID, look up the filename title and use the artist
   hint as a search lead. Verify the recording before using either value.
3. Write `content/identity/<sanitized-key>.json` for each confirmed identity.
   Keep the title and artist order consistent with the confirmed recording
   credits. Optional metadata needs sourcing too. Record the supporting URLs,
   the date checked and `resolved_by: "routine:identify"`. Use `high` only
   when two independent sources agree. Leave ambiguous recordings in the
   queue and report why. Never guess.
4. Run `radio validate content` and check `radio identify-queue --json` to
   verify the new overrides resolve. Follow the routine README for committing
   and reporting. Include the provisional keys attempted and any unresolved
   cases in the PR summary so the next run can move through the backlog.
