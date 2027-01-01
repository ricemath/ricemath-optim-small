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
| ada | lm_robust_work_len | the name is Generic_Lm.Robust_Work_Len |
| ada | nelder_mead_work_len | the name is Generic_Nelder_Mead.Work_Len |
| ada | options_default | the name is Generic_Types.Default_Options |
| ada | powell_work_len | the name is Generic_Powell.Work_Len |
| matlab | odr_fit | The model callback returns a vector and takes two arguments; the MEX gateway adapts only scalar and vector callbacks. Use odr_fit_model for fixed models. |
| matlab | odr_fit_cov | The model callback returns a vector and takes two arguments; the MEX gateway adapts only scalar and vector callbacks. Use odr_fit_model for fixed models. |
| matlab | odr_fit_fd | The model callback returns a vector and takes two arguments; the MEX gateway adapts only scalar and vector callbacks. Use odr_fit_model for fixed models. |
| matlab | odr_fit_implicit | The model callback returns a vector and takes two arguments; the MEX gateway adapts only scalar and vector callbacks. Use odr_fit_model for fixed models. |
| matlab | odr_fixed | The model callback returns a vector and takes two arguments; the MEX gateway adapts only scalar and vector callbacks. Use odr_fit_model for fixed models. |
