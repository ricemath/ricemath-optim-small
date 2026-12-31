# Language coverage

Each language folder should offer the same functions as the C header. A function that a language
does not offer, and that is not yet written, is in `tools/language_gaps/LANGUAGE.txt`, one sorted
function name per line. A function that a language cannot offer, or that has another name there,
has a row in the table below with the reason.
The check `tools/check_language_functions.py` compares the header with each language.

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.

| language | function | reason |
| --- | --- | --- |
