# Host profiles

Read the host profile alongside its persona JSON when writing a script. These
are layer 5 in the [writer inputs](../style/README.md).

| Station | Profile | Persona JSON |
| --- | --- | --- |
| `es` | [es_h1 · Fogón](es_h1.md) | [es_h1.json](../../content/personas/es_h1.json) |
| `es` | [es_h2 · Zero](es_h2.md) | [es_h2.json](../../content/personas/es_h2.json) |
| `es` | [es_h3 · Bambú](es_h3.md) | [es_h3.json](../../content/personas/es_h3.json) |
| `en` | [en_h1 · Mr. Smooth](en_h1.md) | [en_h1.json](../../content/personas/en_h1.json) |
| `en` | [en_h2 · Astro](en_h2.md) | [en_h2.json](../../content/personas/en_h2.json) |
| `en` | [en_h3 · Cherry](en_h3.md) | [en_h3.json](../../content/personas/en_h3.json) |

Use the profiles for delivery, word choice and examples. Use the persona JSON
for voice settings and hourly catchphrase caps. The profiles record current
writing choices when an older script or JSON example uses a retired phrase.

Keep [vetoed.json](vetoed.json) in sync with the profiles' "Do not use" lists.
`radio validate` uses this table to check draft and approved scripts.

## Veto entries

Each host maps to a list of strings or objects. A string matches anywhere
outside quoted text. An object requires a `phrase` string and accepts the
options below.

| Option | Behavior |
| --- | --- |
| `position` | `any` (default) matches anywhere. `clause_end` requires the end of the line or clause punctuation before the next word. `standalone` requires the whole sentence or turn, so a bare “Lush.” matches even in a longer turn. |
| `accent_sensitive` | Defaults to `false`. Set it to `true` to distinguish `laburo` from `laburó`. Case and equivalent Unicode spellings still fold. |
| `except_preceded_by`, `except_followed_by` | Lists of single words, empty by default. Skip a match if the adjacent word on that side matches one of them without intervening clause punctuation. Exceptions use the entry’s case and accent rules. |

For example, `{"phrase": "viste", "position": "clause_end", "except_preceded_by": ["la"]}`
catches “Llegamos, ¿viste?” and allows “¿La viste?” Clause punctuation
includes commas, semicolons, colons and en or em dashes. A period, question
mark, exclamation mark, ellipsis or line break ends a sentence for this check.

Validation ignores delivery tags and skips matches inside or crossing paired
`«…»`, `“…”` or `"…"` spans. Use those delimiters for titles such as `«B. Fam»`.
The check uses punctuation and neighboring words as cues for literal senses.

The public references are for private script writing. Every host has an
original voice design. The vocabulary and examples come from the
[speech research](../../docs/research/tone-voices.md#verified-speech-interviews)
and [owner preferences](../style/owner-preferences.md).
