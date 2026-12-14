# Documentation tools

Three scripts keep the project pages consistent. They need Python 3 and nothing else, and they read and write only files of this repository.

| Script | What it does |
|---|---|
| `generate.py` | Writes the requirements page and the traceability matrix from the records in `requirements_data.py` and the page templates in `templates/`. Rewrites the index of the ADR log and the ADR entries of the book's summary from the ADR files |
| `check.py` | Checks the pages against each other: identifiers, references, the numbers stated in the text, ADR headers, answers to design questions, and the book's summary. It writes nothing |
| `links.py` | Checks every relative link and heading anchor in the Markdown files. It writes nothing |

Run them from the repository root, in this order, before committing a change to the pages:

```sh
python3 docs/tools/generate.py .
python3 docs/tools/check.py .
python3 docs/tools/links.py .
```

Each ends with exit status 1 when it finds a problem.

## Rules

- A requirement is changed in `requirements_data.py`, never in the two generated pages.
- Text around the generated tables is changed in `templates/`.
- An ADR names the design questions it answers and the requirements it designs in its header lines "Answers" and "Requirements". The matrix takes its ADR column from them.
- A new identifier of an existing kind (a decision, a question, a risk) raises the expected count at the top of `check.py`, in the same commit. For a decision or a question, the counts at the top of `generate.py` follow as well.

The scripts are run by hand until continuous integration exists.
