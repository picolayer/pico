# Styles for the live test

Each file holds one system prompt block that asks a model to write in a style of controlled or simplified English. The live test adds the block to the plain system prompt, the same way it adds the AES block from [prompt.md](../../../prompt.md). It then scores every output with the same benchmark.

The blocks state each style's own rules as its sources give them. They do not bend a style towards AES. Where a style has nothing to say about a situation, the block leaves the model free. Each block allows names, numbers, ids, code and the technical words that the subject needs, because no style can write about a database migration without them. Basic English and Globish allow this too: Ogden added word lists for science, and Nerrière allows technical words and names.

| File | Style | Role in the test |
|---|---|---|
| [basic-english.md](basic-english.md) | Basic English, C. K. Ogden, 1930 | A small fixed vocabulary |
| [globish.md](globish.md) | Globish, Jean-Paul Nerrière, 2004 | English for readers with English as a second language |
| [plain-language.md](plain-language.md) | Plain language, US federal guidelines | Government plain writing |
| [icao.md](icao.md) | ICAO radiotelephony phraseology | A spoken safety phraseology, used in writing |
| [e-prime.md](e-prime.md) | E-Prime, D. David Bourland Jr., 1965 | English without the verb "to be" |
| [newspeak.md](newspeak.md) | Newspeak, from Orwell's *Nineteen Eighty-Four*, 1949 | A negative control: simple form, lost meaning |
| [ste.md](ste.md) | ASD-STE100 Simplified Technical English, Issue 9 | The aerospace standard AES borrows most from |

[../../../notes/english-variants.md](../../../notes/english-variants.md) reviews each style against the AES spec and gives the results.
