# Package fixture cache

The index references two dummy clip payloads for the content in
`fixtures/valid`. The CLI test writes the trimmed text of each payload
into a temporary file with the indexed name. The payloads exercise byte
counts, hashes and copies without storing audio in Git.
