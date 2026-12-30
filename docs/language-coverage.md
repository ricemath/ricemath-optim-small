# Language coverage

Each language folder should offer the same functions as the C header. A function that a language
does not offer, and that is not yet written, is in `tools/language_gaps.txt`. A function that a
language cannot offer, or that has another name there, has a row in the table below with the reason.
The check `tools/check_language_functions.py` compares the header with each language.

| language | function | reason |
| --- | --- | --- |
