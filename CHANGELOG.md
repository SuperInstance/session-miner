# Changelog

## 0.2.0

- Tool arguments written as objects are read, so command patterns are no longer empty.
- Non-ASCII text is decoded correctly and no longer panics when shortened.
- The timeline counts each event in its own hour.
- An unset HOME no longer inserts `~` between every character.
- The cache now lives in `~/.cache/session-miner/`.
