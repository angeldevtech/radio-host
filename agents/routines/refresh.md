# Routine: refresh

Goal: keep song facts current (for example, a song that later won a Grammy).

Per run: at most **40 facts**. Pick `volatile` facts with `checked_at` older than
30 days, then any fact older than 180 days.

- Still true: update `checked_at` (and sources if a better one exists). Same segment id.
- Changed or false: set the old segment to `status: superseded`. Write a new
  segment with `supersedes: <old id>` if the new fact is worth saying.
- New notable fact (for example a new award): add a new trivia segment.

Summary: facts checked, superseded, and added.
